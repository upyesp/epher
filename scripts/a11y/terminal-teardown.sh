#!/bin/bash
# Close the Terminal window the a11y run borrowed, and Terminal itself when
# that run is the one that started the app. Detached on purpose: it must
# outlive the window's own process, which is what makes the close clean
# instead of a "processes are running" prompt.
#
# Launched by scripts/a11y/terminal-runner.command.
set -u
window_id="${1:-}"
was_running=$(cat /tmp/epher-a11y-term-was-running 2>/dev/null || echo 1)

# Give the window's shell a moment to be gone before asking to close it.
sleep 3

case "$window_id" in
  ""|"missing value") ;;
  *)
    /usr/bin/osascript -e \
      "tell application \"Terminal\" to close (first window whose id is $window_id)" \
      >/dev/null 2>&1
    ;;
esac

sleep 1

# Record whether the close actually worked: the a11y verdict reads the last
# teardown line, so a silently failed close would otherwise look like a pass.
# Only ask Terminal while it is running - AppleScript would relaunch it just
# to count windows, recreating the very session this script exists to end.
if [ -n "$window_id" ] && [ "$window_id" != "missing value" ]; then
  if ! pgrep -xq Terminal; then
    echo "teardown $(date '+%H:%M:%S'): Terminal quit; window $window_id gone with it" >> /tmp/epher-a11y-teardown.log
  else
    still=$(/usr/bin/osascript -e \
      "tell application \"Terminal\" to count (windows whose id is $window_id)" \
      2>/dev/null)
    if [ "$still" = "0" ]; then
      echo "teardown $(date '+%H:%M:%S'): window $window_id closed" >> /tmp/epher-a11y-teardown.log
    else
      echo "teardown $(date '+%H:%M:%S'): window $window_id still present (count=${still:-unknown})" >> /tmp/epher-a11y-teardown.log
    fi
  fi
fi

if [ "$was_running" = "0" ]; then
  /usr/bin/osascript -e \
    'tell application "Terminal" to if (count windows) is 0 then quit' \
    >/dev/null 2>&1
fi
