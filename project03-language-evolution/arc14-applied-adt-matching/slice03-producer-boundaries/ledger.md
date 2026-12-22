# Slice 03 ledger

| Claim | Evidence | State |
| --- | --- | --- |
| Entry | Promoted Slice 02 compiler and Book, exact private branches, Operator scope | Recorded |
| Producer boundaries | [Promoted checkpoint](artifacts/producer-boundary-checkpoint.md), [corrected replay](artifacts/restart-boundary-replay.log) and [native repair](artifacts/native-wrapper/README.md) | CDC accepted the frozen-wrapper repair at `ade5f1bc`. The [original child](artifacts/native-frozen-wrapper.md) rejects on every route. |
| Writable wrapper aliases | [Finding](artifacts/native-wrapper/ordinary-late-alias.md), [repair](artifacts/ordinary-alias/README.md) and [independent review](artifacts/ordinary-alias/independent/verification.md) | CDC accepted `11a59fa8` for native, Public and browser. Both profiles reject the stale typed argument. Dynamic reads and fresh aliases remain usable. Full checks and pinned bundle passed. |
| Validation and reconstruction | [Original preflight](artifacts/witnesses/preflight-restore-number.lykn), [iteration 03 replay](artifacts/restart-reconstruction/verify.lykn) and [iteration 05](artifacts/typeof/README.md) | CDC accepted the built-in type test in captured-number reconstruction under both profiles at `725bccc4`. Standalone generic macro calls retain their L2 restriction. |
| Book | [Paired Book replay](artifacts/book-restart.md) at `c4db3d1` and [corrected runtime matrix](artifacts/typeof/cdc/book/book-candidate-final-observations.json) | 48/48 executions after repair, including the eight formerly blocked examples. Scoped fences, HTML, EPUB and both link targets verified. Live in-app navigation pending. |
| Composition | Existing control replay, erased output, real JS/declaration consumers, build/dist, full checks and pinned size | [Restart record](work-log.md#cross-machine-restart) tracks individual gates. Combined acceptance pending. |
