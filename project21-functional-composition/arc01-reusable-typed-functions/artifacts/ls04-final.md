# Last S02d trial under the 112 KiB budget

[Input](ls04-functional.md) · [S02d review](../slice02d-local-signature-size/cdc-verification.md) · [Trial packet](ls04-final.tar.gz)

The original size criterion **failed**. On Deno 2.7.7 the lead measured
840,202 raw bytes, 387,755 minified and 114,734 gzip, exit 2. The reference
was 27,906 bytes. The change from the functional candidate saved 207 bytes
but missed the 114,688-byte budget by 46. The rounded display of 112.0 KB
does not decide the result. The script compares integer byte counts.
Duncan declined a separate inspector split and approved a temporary
120 KiB cap. This record preserves the old result before applying that decision.

## Input and verification

The lead checked all 13 file digests in the callback worktree and a patched
clean export of 4d6dcb27. No pending source commit is required to reproduce it.
Use the ls-final.patch from the packet against that base. The name ls-final
denotes the final trial under the old cap. It retains the provisional classifier
edit that was scheduled for removal once a build fit the budget.

| Record | SHA-256 |
| --- | --- |
| 1,065-entry packet | ffa3eafd95766636c7d470703af2e8abdaba21b300c6f57f89abb5c2dbb3ab8b |
| Patch | f074f1e94e0e6453dcbd568e1d705164bdf37ca554ef1b97d564fc171540dce7 |
| Release-mode CLI | 1360f13c25c36564c57254ac506de4f92a07968d744ff0a86825e9cbf1c53599 |

* Full make check passed 2,465 Rust tests in 70 groups, no ignored or
  filtered tests, 1,976 suite tests with 121 steps and 501 doc tests.
  DD-37 runs separately. Embedded mirrors and release binary matched.
* A fresh staged build with that CLI met all 464 local conditions and the
  expected 548-record delta from release. All 1,060 records compared equal
  to the functional input, including 48 additional callable cases. The
  comparison includes the JavaScript, compilation and execution outcomes,
  and diagnostics with only the absolute capture roots normalized.
  Eager guard failures, stripped controls, invalid discard alias and
  default effects are expected in the callable comparison.
* Matched the two native modes for the 16 mutation and wrapper controls.
  The 48 catch and 30 label projections match in full. Another 375 nested
  label orders match for label and labeled occurrence records. The latter
  include preferred suffixes, collisions, escapes and foreign uses. They
  check compiler observations, including invalid source shapes, without
  claiming all these inputs are executable.
* The fixture generators triggered unused-binding warnings for names read
  in for-of. The generated scripts and row counts confirm those reads.

## Replay

Extract the [iteration packet](ls04-iterations.tar.gz), [functional packet](ls04-functional.tar.gz)
and this trial packet into the same fresh directory. Use the D value in
the [functional receipt](ls04-functional.md). The lead reproduced the score,
both delta logs and the snapshot comparisons after extraction.

```sh
deno run --no-config --allow-read=ls-final local-full.js ls-final
deno run --no-config --allow-read=lexical,ls-final compare-full.js lexical ls-final "$D/lexical" "$D/ls-final" baseline
deno run --no-config --allow-read=ls-functional,ls-final compare-size.js ls-functional ls-final "$D/ls-functional" "$D/ls-final" exact
cmp ls-functional-projection.log ls-final-projection.log
cmp ls-functional-labels.log ls-final-labels.log
cmp ls-functional-order.log ls-final-order.log
```
