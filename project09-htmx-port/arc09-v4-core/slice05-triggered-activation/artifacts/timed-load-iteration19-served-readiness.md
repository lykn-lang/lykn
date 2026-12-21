# Iteration19 frozen copy and real served-entry check

CDC verified clean source commit 7f8330a18480c248eec6fdce1b81a1215f0e3c5f,
parent 256e3599672d53e5084a5dfca39818e5f193ebc4, tree
fd3e02c84510e0f33535bc88442a7b10c8837d67. Only the authorized timed host
source changed. Both coauthor trailers are contiguous. Source SHA256 is
d2c23adbe07fb12a1cfabbbe43293d0cb62d944c9c85ff0fdab701dbcf9febf3.
Actual normal TIMED host output SHA256 is
5b82c4b84668aec22d5ffcc0c7b42189a552dbc2475c74a40e50866618c59048.

Frozen root: /private/tmp/lykn-p09-s05-timed-root04.cNfqPUkA.
Run/evidence home: /private/tmp/lykn-p09-s05-timed-run04.5TS15Fur.
The copied predecessor's 32 files first verified against retained root03
manifest 492ddced28437f16d2de3860df3b98c9745aecc44ba31337a58506d240efb752.
Only the actual timed host output was replaced. Native diff of the complete
old/new manifests shows exactly that one hash change. New root-tree.sha256 is
1a831e8db5d30532e3347a216923770117ab812565c5abdc29cd07d11eae6617.
All 32 checked after copy and again after the isolated process stopped.
Prelude, HTML, backend/protocol/reader/entries and c7 package/IIFE inputs retain
their exact byte applicability. No backend protocol was replayed.

## Actual isolated graph check

Port 8201 was unused before launch. The foreground real Deno receiver used
the frozen-root cwd, loopback-only 127.0.0.1:8201 and the same closed 17-file
read set as the predecessor recipe: exact consulted HTML, server/reader/
prelude/host/three entries, both upstream distributions, six candidate modules
and actual root/classic.js. Last positional argument was the actual IIFE.
Owned PID 39228, exec session 71796. Direct launch stdout/stderr and exact
native cwd/argv captures are in served-entry-check/.

The sandbox ps attempt returned 126 (`/bin/ps: Operation not permitted`),
leaving the original empty process-argv.txt. A narrowly approved read of the
same owned PID returned 0 and preserved actual argv in
process-argv-approved.txt, with its direct stderr separately empty. The
successful cwd capture is process-cwd.txt. This was metadata recovery only.

Actual command from the frozen-root cwd:

```text
env DENO_DIR=/private/tmp/lykn-p09-s05-timed-run04.5TS15Fur/served-entry-check/check-cache /private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno check --allow-import=127.0.0.1:8201 --lock=/private/tmp/lykn-p09-s05-timed-run04.5TS15Fur/served-entry-check/entry.lock http://127.0.0.1:8201/assets/trigger-timed-upstream-esm-entry.js http://127.0.0.1:8201/assets/trigger-timed-candidate-esm-entry.js http://127.0.0.1:8201/assets/trigger-timed-classic-entry.js
```

Tool exit 0. check.stdout is empty. check.stderr records the actual twelve
module downloads, including all three entries, upstream ESM, timed host, reader
and six candidate modules. This proves real served module resolution/syntax.
It does not execute the browser, plain prelude/IIFE or fixture predicates.

Only owned session 71796 was stopped through Ctrl-C, tool exit 1. A subsequent
lsof returned empty/exit 1. Post-stop manifest check exited 0 and its complete
output is preserved. No health/page/view/receipts baseline or application
action was requested in this isolated process.

## Independent and native boundaries

The original independent reviewer completed the full current source/output
contract review before freeze, then verified the exact final control-state
delta against saved real cbbf/25d8 snapshots. Earlier three-guard-only wording
was corrected with a fresh complete cbbf/25d8 source/output read. Those reviews
are component evidence pending formal commit/staged-copy binding.

All four timed native modes are still unrun. Native ports 8202–8205 have not
been launched at this receipt. Root alone guards and operates them after the
separate release. No native baseline, browser result or timing pass is claimed.
