# Release checkpoint for reusable typed functions

[Arc01](../arc-plan.md) · [S01](s01-integration.md) ·
[S02a](s02a-installation.md) · [S02b first increment](s02b-native-lexical.md)

Duncan authorized this checkpoint and its CI run before resuming exact
local signatures. GitHub and lang/.worktrees/0.6.x on release/0.6.x
both started at 9c69bcb9. The clean worktree advanced by fast-forward
to `4d6dcb27cd58d5c72781bbd1d221b54d56f67768` from the dedicated task
branch codex/p21-a01-callbacks in lang/.worktrees/p21-a01-callbacks.
All three commits are linear. The 15 affected files cover object-led
arrow returns (27b34b68), stored function checks and the size refactor
(6f6a68bb), and native pattern shadowing (4d6dcb27). Planning and Book
remain separate. No registry or Book publication was requested or run.

## Release validation

* Independent CDC ancestry and scope review confirmed both the native
  and expander hashes and the embedded tree. The lead verified all
  eleven pinned hashes, the full mirror tree and committed citations
  across 66 documents with 601 historical entries. The fresh optimized
  CLI matched the task binary byte for byte, SHA-256
  `14b964ff081e251a298ab3abd28b30d49ccf33600de959b9ecb395c6d0dcd280`.
* Release make check passed 2,459 Rust tests across 70 groups with
  zero ignored or filtered, 1,973 suite tests with 121 steps and 501
  documentation tests. The dependency report lists available updates.
  The separate make test-publishing target passed 836 tests in 54
  summaries. Its initial dist selector filtered 91 tests. The populations
  overlap. No dependency or budget change.
* DD-37 on Deno 2.7.7 gave 842,370 raw bytes, 388,728 minified and
  114,686 compressed, two bytes below 112 KiB. A fresh XDG cache macro
  expansion matched the staged and source expander. Two stripped callback
  tests passed. Running the stripped collection example with --no-config
  first failed to resolve @lykn/consl. The same emitted file with the
  repository project.json import map returned the expected range [-2,9],
  singleton [7,7], null empty result and date 240207.
* CDC independently ran 66 checked and stripped observations with the
  release binary. All passed, including both additional shipped fixtures.
  The stored-functions lesson was wrapped for observation and returned
  `[42,42,"42 g"]`. The earlier negative and scope controls still hold.

## GitHub

The lead fetched again before a normal push of the exact commit to
release/0.6.x. The remote ref matched after push. The first run listing
was empty. [Run 51529414370](https://github.com/lykn-lang/lykn/actions/runs/51529414370)
completed successfully on exactly 4d6dcb27. All six jobs passed,
including DD-37, lint, documentation, Rust integration, publishing
pipeline tests and the combined Rust, JS and Lykn suite. The lead
checked the run head and each conclusion before reopening LS-04.

## Evidence

[Release replay](release-4d6dcb27.tar.gz) SHA-256
`7ee50c6fa1eb0a745a486739532ace538df0c901bcc46afe05b25328475f5e8c`. From a new extraction, create target/p21-cdc/s02b for
the generated mutable inputs. The independent Lykn runner reads the
two release fixtures at the recorded checkout and requires the matching
binary at target/p21-release-4d6dcb27/lykn in that checkout. Keep the
same source pin. The lead replayed the extracted runner and compared
its log and JSON receipts byte for byte.

```text
deno run --no-config --cached-only --allow-read=/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x --allow-write=target/p21-cdc --allow-run=/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/target/p21-release-4d6dcb27/lykn,deno target/p21-cdc/release-4d6dcb27/verify.js
```
