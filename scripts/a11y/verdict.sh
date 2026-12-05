#!/bin/bash
# CI verdict for the real-VoiceOver suite (vo-audit.yml, issue #323).
#
# automation-run.sh always exits 0: its verdict lives in the run log's
# per-leg `exit=` lines, which the Terminal context writes but nothing
# aggregates. This script is that aggregation, for the self-hosted
# runner job that starts the suite and then must decide pass or fail.
#
#   bash scripts/a11y/verdict.sh [LOG]
#
# LOG defaults to /tmp/epher-a11y-latest.log. Exit 0 only when the log
# carries a DONE line (the run finished, not just started) and every
# leg passed: trunk, site-audit, audit, native-terminals,
# native-desktop-vo always; voiceover-audit through its one documented
# retry when the first attempt hit the walk-timing flake; no process
# survived the cleanup.

set -u
LOG="${1:-/tmp/epher-a11y-latest.log}"

if [ ! -f "$LOG" ]; then
  echo "FAIL  no log at $LOG - the suite never started"
  exit 1
fi
if ! grep -q '^DONE ' "$LOG"; then
  echo "FAIL  the log has no DONE line - the run did not finish"
  tail -5 "$LOG"
  exit 1
fi

fail=0
want() { # want LABEL PATTERN: the matched exit= must be 0
  local label="$1" line
  line=$(grep -E "^${2} exit=" "$LOG" | tail -1 | sed -E 's/.* exit=([0-9]+).*/\1/')
  if [ -z "$line" ]; then
    echo "FAIL  $label never reported an exit code"
    fail=1
  elif [ "$line" -ne 0 ]; then
    echo "FAIL  $label exit=$line"
    fail=1
  else
    echo "PASS  $label"
  fi
}

want trunk          'leg 0.*trunk|trunk'
want site-audit     'site-audit'
want audit          'audit'
want native-terminals 'native-terminals'

# voiceover-audit: the walk-timing flake allows one retry; the retry's
# exit decides when present.
vo=$(grep -E '^voiceover-audit exit=' "$LOG" | tail -1 | sed -E 's/.* exit=([0-9]+).*/\1/')
vo_retry=$(grep -E '^voiceover-audit retry exit=' "$LOG" | sed -E 's/.* exit=([0-9]+).*/\1/')
if [ -n "$vo" ] && [ "$vo" -eq 0 ]; then
  echo "PASS  voiceover-audit"
elif [ -n "$vo_retry" ] && [ "$vo_retry" -eq 0 ]; then
  echo "PASS  voiceover-audit (retry)"
else
  echo "FAIL  voiceover-audit exit=${vo:-none}${vo_retry:+, retry exit=$vo_retry}"
  fail=1
fi

# native-desktop-vo: the log spells a missing bundle out in words too.
if grep -q 'native-desktop-vo exit=1 (no bundle)' "$LOG"; then
  echo "FAIL  native-desktop-vo (no .app bundle)"
  fail=1
else
  want native-desktop-vo 'native-desktop-vo'
fi

# A surviving epher, VoiceOver or automation browser would corrupt the next
# run's screen; the borrowed Terminal window must be gone too.
for w in 'an epher process survived' 'VoiceOver survived' 'Chrome for Testing survived'; do
  if grep -q "WARN  $w" "$LOG"; then
    echo "FAIL  cleanup: $w the cleanup"
    fail=1
  fi
done
tear=$(tail -1 /tmp/epher-a11y-teardown.log 2>/dev/null)
case "$tear" in
  *closed*|*"gone with it") echo "PASS  run window teardown ($tear)" ;;
  "") echo "FAIL  no teardown record - the run window's fate is unknown" ; fail=1 ;;
  *) echo "FAIL  $tear" ; fail=1 ;;
esac

grep -h 'failures of\|failure(s)' "$LOG" | sed 's/^/  /'
if [ "$fail" -ne 0 ]; then
  echo "verdict: FAIL"
  exit 1
fi
echo "verdict: PASS"
