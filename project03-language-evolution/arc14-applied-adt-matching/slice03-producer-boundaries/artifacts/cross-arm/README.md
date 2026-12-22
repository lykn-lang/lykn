# Native match alternatives · iteration 09

Accepted at `643f8b682423b7e30d3d5a85301d959cb62964ef`. The committed
diff is byte-identical to the reviewed patch. The [combined gate](make-check.log.gz)
passed with 1,422 Rust library tests, the workspace suites, 1,879 Deno
tests and 495 documentation tests. The [committed citation check](cited.log)
passed for 66 documents.

The incoming invalidated paths describe what can reach the next
alternative. A failed guard can reach it, including a wildcard guard.
An earlier body cannot. At match exit the checker combines path
invalidations and restores the enclosing binding maps before applying
the conservative call rule. Effects remain visible to later typed
uses. This changes native analysis alone.

The [independent review](review.md) covers the exact candidate over
`11a59fa8` on `codex/p03-a14-s03-producer-boundaries` in
`lang/.worktrees/p03-a14-s03`. Its [detached packet](iteration09-review.tar.gz)
has 19 sources and both producer profiles. Baseline rejected 21 valid
cases and admitted 18 stale uses after wildcard guards. The candidate
met all 114 compiler dispositions and 28 execution expectations. The
reviewer independently reproduced the candidate CLI digest and 41
focused Rust tests. CC recorded the named-tail failure before repair.

## Coordinator checks

The [capture](replay.tar.gz) contains the patch, initial failures,
helper logs and raw observations. Use Deno 2.9.6 and the release CLI
with fresh build and dist. Each replay uses a separate scratch directory.

- [Nested matching](../composition/retention/README.md) went from 271
  to 280 of 280, including both recursive witnesses printing 2.
  Keep the same 28-source comparison distinct from the historical 31.
- [Ordinary aliases](../ordinary-alias/controls/README.md) passed 160/160.
  [Reconstruction](../restart-reconstruction/README.md) passed 108/108.
  The [S01 replay](../restart-s01/replay.lykn) matched 380/380 with
  the same 28 historical diagnostic differences. The last two drivers
  used fresh copies of the release executable at the paths they expect.
- [Composition](../composition/matrix/README.md) matched 276/276 per
  stage with one shared classic run. This includes the recorded rejection
  of typed results. The build and dist comparison matched 52 generated
  JS files. An initial classic launch lacked the cases manifest. Run the
  build replay first as shown in the corrected instructions.
- [ABI](../composition/abi/README.md) reproduced all 11 compile and
  nine audit checks, eight runtime assertions, stripped identity,
  writable/frozen generic controls, positive declarations and TS2540
  and TS2322 negatives. The [paired Book](../composition/book/README.md)
  at `c4db3d1` reproduced 48 runtime observations byte for byte.
  All 24 enabled fences passed. Rendering and live links retain their
  iteration 08 evidence.
- Pinned Deno 2.7.7 with `bin/lykn build --browser` and
  `make bundle-size-check` reproduced [103,381 gzip bytes](size.log)
  and the existing astring condition warning. Bundle SHA-256
  `6473712fa639fc573f1b978ac846069accf22d66f28c1610bfb1d260eae2d05a`.
- The initial sandboxed combined check failed when the plugin test
  tried to listen on loopback. The original log is in the capture.
  Rerun the entire `RUST_TEST_THREADS=1 make check` with loopback
  available. No tests were excluded.
