; The first node of the epher document marks the runnable; the tag binds
; to the run task in tasks.json. Capture the first node rather than the
; root `(source)` node: Zed 1.33 rendered no gutter indicator for a bare
; root capture in the macOS dev-extension smoke test.
((source . (_) @run)
  (#set! tag epher-run))
