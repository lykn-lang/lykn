# Callback rebase and compiler size checkpoint

[Arc](../arc-plan.md) · [Prior input](s02-functional.md) ·
[Compiler freshness](../slice02c-compiler-freshness/closing-report.md) ·
[Rebase replay](s02a-rebase.tar.gz)

SHA-256 `0e4287b148fca0fcb1af1e87c5835d89f3fd789d2aea6295193a68c0ca56fec9`.

After the release fast-forward to 9c69bcb9, the lead rebased
codex/p21-a01-callbacks in lang/.worktrees/p21-a01-callbacks with
automatic save and restoration of the tracked diff. S01 f388e149 is
now 27b34b68e484bf77f234d63f5a9dd6c7d335e2ef. Range-diff reported
equality. The restored patch matched frozen-bundle.patch byte for byte.
The separately retained untracked example also matched. Source, mirror
and stage checks agree. Seven changed files remain work in progress.
No callback source entered the release branch.

Before and after rebase the official Deno 2.7.7 DD-37 measurement was
845,530 raw, 390,074 minified and 115,023 gzip. This is 74 bytes smaller
than the functional input, still **335 bytes over** 112 KiB. An earlier
115,009 report is superseded. The 51-entry manifest records the JS,
measurement script and config. On the rebased export, a diagnostic copy
of the unchanged measurement script followed by a generated Lykn fragment
wrote all three artifacts at the identical lengths. In the raw bundle,
the inspector definitions occur at lines 7040, 7045 and 7070. Producer
record fields occur at 7805–7806. A different ownerTokenExport reference
at 8067 belongs to another path. Judge the serialization code independently
of other occurrences of the same field name.

The lead's full make check passed 2,450 Rust tests in 70 groups with
zero ignored or filtered, 1,972 suite tests (121 steps) and 501 docs.
Fresh focused tests passed 25/25. Comparing by program and route to the
earlier isolated functional input gave zero differences across 144
inventory, 156 supplemental and 80 lexical observations. This includes
the 20 unresolved local-case differences from the desired outcomes.
Exact preservation here proves refactor parity only.

To replay, extract the packet beside a fresh export of 27b34b68. Apply
frozen-bundle.patch at the root with patch -p1, copy stored-functions.lykn
to examples/surface/ and check refactor.sha256 and frozen-bundle.sha256.
Run make check with a fresh XDG_CACHE_HOME and the normal DENO_DIR,
then the pinned make bundle-size-check. Use refactor/target as the probe
input per the prior replay instructions. Use fresh input and output
directories for each checkout. The original absolute roots in captured
stack traces are retained. Compare fresh roots with compare-refactor.js.
