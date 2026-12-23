# Slice 03 ledger

**Complete · December 22, 2026.** All ten rows are done under the
[independent disposition](artifacts/closure/independent/final-review.md).
See the [close](closing-report.md) and [verification](cdc-verification.md)
for each row's acceptance basis and the limits of historical recovery.

| Claim | Evidence | State |
| --- | --- | --- |
| Entry | Promoted Slice 02 compiler and Book, exact private branches, Operator scope | Recorded |
| Producer boundaries | [Promoted checkpoint](artifacts/producer-boundary-checkpoint.md), [corrected replay](artifacts/restart-boundary-replay.log) and [native repair](artifacts/native-wrapper/README.md) | CDC accepted the frozen-wrapper repair at `ade5f1bc`. The [original child](artifacts/native-frozen-wrapper.md) rejects on every route. |
| Writable wrapper aliases | [Finding](artifacts/native-wrapper/ordinary-late-alias.md), [repair](artifacts/ordinary-alias/README.md) and [independent review](artifacts/ordinary-alias/independent/verification.md) | CDC accepted `11a59fa8` for native, Public and browser. Both profiles reject the stale typed argument. Dynamic reads and fresh aliases remain usable. Full checks and pinned bundle passed. |
| Validation and reconstruction | [Original preflight](artifacts/witnesses/preflight-restore-number.lykn), [iteration 03 replay](artifacts/restart-reconstruction/verify.lykn) and [iteration 05](artifacts/typeof/README.md) | CDC accepted the built-in type test in captured-number reconstruction under both profiles at `725bccc4`. Standalone generic macro calls retain their L2 restriction. |
| Book | [Earlier teaching](artifacts/composition/book/README.md), [final examples](artifacts/teaching-close/README.md) and [independent replay](artifacts/closure/independent/initial-review.md) | Book `9c769baf` passes 38 enabled fences with four explicit skips, 24 native checks and 80 independent observations per stage. HTML, EPUB and both live destinations verified. |
| Retention | [Original hold](artifacts/composition/retention/README.md), [native repair](artifacts/cross-arm/README.md), [replay](artifacts/retention-close/README.md) and [coverage map](artifacts/closure/README.md) | Behavioral replacement verified against both releases. The original 31 inputs remain unavailable. Only contextual applied results changed in the comparative matrix. |
| Erasure and packages | [Consumer receipts](artifacts/composition/abi/README.md) and [final size](artifacts/typed-match/size.log) | Verified supported local applications, real monomorphic JS and declaration consumers and pinned bundle at 104,049 gzip bytes. |
| Applied results | [Typed match results](artifacts/typed-match/README.md) and [independent CDC](artifacts/typed-match/REVIEW.md) | Accepted at `5b895dcd`. Both compilers establish contextual applications across normal arms, preserve stale rejections and report invalid payloads at the use. All 360 independent observations passed. |
| Composition | [Initial hold](artifacts/composition/README.md), [native alternatives](artifacts/cross-arm/README.md) and [final replay](artifacts/typed-match/README.md) | Both compiler blockers resolved. Combined checks, paired examples and pinned size passed. The [close evidence](artifacts/closure/README.md) reconciles retained behavior and live teaching. |
| Compiler integration | [Release receipt](artifacts/compiler-integration/README.md) and [CI 51205750379](https://github.com/lykn-lang/lykn/actions/runs/51205750379) | Local and GitHub `release/0.6.x` fast-forwarded to `5b895dcd`. Independent review, local gates and all six hosted jobs passed. |
