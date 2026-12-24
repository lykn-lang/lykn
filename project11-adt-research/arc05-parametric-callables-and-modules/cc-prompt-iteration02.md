# PG-07 correction 02 · Retain frozen owner proof

Follow [correction 01](cc-prompt-iteration01.md) including all mode,
language, worktree and replay constraints. The independent check of
`ec8ddf84` with Book `34fc767` reproduced this regression.

```lykn
(import "./foreign.js" (receive))
(type (Receipt T) (Issued :T value) Pending)
(bind (:Receipt :number) held (Receipt:Issued 42))
(receive held)
(console:log (match held
  ((Receipt:Issued value) "issued")
  (Receipt:Pending "pending")))
```

Native keeps the frozen owner known. Public and browser incorrectly
request a fallback even with both arms. Luna 6 High CC should retain
the owner while invalidating mutable child facts as required, add
regressions for complete, missing and stale payload cases and review
the restricted helper effect assumption. Keep the unproved foreign
and invalidation controls. Check existing typed and nested diagnostics.

The lead will correct formatting of the final native test and work
with CC on code sharing to fit the unchanged 114,688-byte hard cap.
The first correction measured 114,927. Preserve the current measurement
tools, generated outputs, diagnostics and public interfaces. Complete
the full source, Book, package and budget checks before acceptance.
Sol 6.1 High CDC independently reviews and replays on the final pins.
