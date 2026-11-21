# S11 correction 02 independent evidence

The source pin is `83050bafd9b350fdd938d98c39d504d3ad2c8dd6`,
tree `c3f2c4db4363576444b001f93b178442d3f0c3da`. The source checkout,
canonical and embedded pairs, final scope and trailers agree with the
pinned receipts. Separate Sol 6.2 High reviewed the candidate first through
Git-archived source, then ran fresh gates on the clean worktree.

The reviewer's focused comparison reproduced the whole-Source failures on
`8898b5ee` and passed the corresponding outputs on `83050baf`. Default,
computed-key and both alias cases execute as `true`, `8`, `true` and `13`.
Fragment, deferred fallback, raw underscore, Source discard and early dispatch
controls keep their expected behavior. The six public JSON cases and
same-process recovery pass. Source equality, explicit Source writes and raw
kernel policy give the expected distinct compile results. Compile-only
negative fixtures remained compile-only.

The app safety check interrupted the reviewer's turn after its focused report.
The [independent receipts](independent-receipts.tar.gz) show that the following
commands had already completed successfully at the pin.

| Independent evidence | Result |
| --- | --- |
| `make check` | Recorded status 0. The 1,592-case corpus with 73 steps, 482 docs, workspace Rust including M6, and other make checks passed. |
| Source, fragment, raw and JSON replay | 13, 12, 9 and 6 candidate observations respectively. The matrix records negative and positive dispositions by input. |
| Actual browser IIFE | A fresh archive snapshot build and 19 candidate Source runtime observations passed. A second build used the pinned standalone CLI. |
| Cited paths and gzip | Exit 0 on both. 64 current documents and 601 historical citations. 50,851 gzip bytes under 81,920. |
| Cold standalone compile | Exit 0 on a copied pinned CLI with its own XDG cache. The CLI SHA-256 matches the fresh source worktree binary. |

Root verified the successful recorded statuses and finished the remaining
artifact checks as a non-author. The [completion receipts](root-completion-receipts.tar.gz)
include 13 actual runtime cases on the independently built pinned IIFE,
7 Source cases on the cold materialized package and the six kernel JSON
controls on that package. Every result matched its canonical comparison
byte-for-byte. A fresh isolated M6 passes, with 84 tests and six steps in
the child and 15 file comparisons. All sessions are terminal. No source
edits or release integration followed from the interruption.

CG-01–04 have the required candidate evidence. CG-05 and BS-11 require
separate review of the closing record and handoff.
