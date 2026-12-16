# Provenance and limits

Intake date: 2026-12-16. Original evidence was committed in Mycelium planning
commit `c578864`, under `project07-full-stack/artifacts/`. The sibling checkout
is `/Users/oubiwann/lab/lykn/mycelium/.worktrees/planning`. Mycelium source is
`e47f09e12cfde87594ed41c98645cc7bd3d8248a`.

The observed native compiler is built from lang `release/0.6.x`,
`c12e0da7373079be16b7f06a6cf45687a486242c`, source home
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`. New replay used
`/Users/oubiwann/lab/lykn/mycelium/bin/lykn`. Both that binary and the current
release-home `bin/lykn` hash to:

```text
0330f462df5f6cd4a367f386ef3d619158bb2521e019361489291a449571ffe0
```

This is a present comparison. Earlier notes distinguish an original binary's
effective native-module path; no earlier binary hash establishes a distinct
compiler build. Treat that path difference as observed setup history, not proof
that binary identity caused it.

Deno: 2.9.6, macOS ARM64; reused executable
`/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime/deno`, SHA-256:

```text
b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71
```

Replay PATH exposed Mycelium's `bin`, that Deno runtime, and system utilities;
neither npm nor Node executables were exposed. DENO_DIR reused the populated
`/Users/oubiwann/lab/lykn/mycelium/workbench/turso-smoke-cache`. This was not
a cold-cache/network/platform matrix. Turso is exactly 0.8.4.

## Copied records

- `repros/compiler/minimal-*.lykn` and `evidence/minimal-*` copy original
  `spikes/02-full-stack/evidence/failures/` witnesses. The generated JS witness
  has a `.txt` suffix here for archival inspection; its contents are unmodified.
- `repros/staging/` copies the full-stack app's project config, lock and complete
  package sources, including unchanged Mycelium renderer and its MIT license.
  The relative `deno.json -> project.json` link is recreated identically.
  Ignored generated outputs, dependencies, compiler binary and databases are
  omitted. Optional plugin registration still references its original sibling
  provider; this provider is not required or invoked by the staging repro.
- `evidence/staged-metadata/`, `dist.log`, `relocated-dist.log`,
  `workflow-attempt02.log`, `workflow-validated.log`, `plugin-*.log` are original
  records from `spikes/02-full-stack/evidence/`. `preservation-check.log` is the
  original helper's 22-file check and false-warning witness.
- `repros/plugin/project.json` is the generated provider's original root config.
  A complete runnable provider remains in Mycelium's committed
  `spikes/02-full-stack/pipeline-tools/`; this small copy witnesses the test pin.
- `evidence/book-ch38-deploy.md` and `book-ch37-routes.md` copy
  `src/part8/chapter38/6-deploy.md` and `chapter37/5-routes.md` from the separate
  book checkout `/Users/oubiwann/lab/cnbb/lykn`, clean HEAD
  `28d1e050a36a82c6ee5f4fc3f08737a522fae30d`.

The other repro sources and logs are new intake controls. Replays were made in
`/private/tmp/lykn-full-stack-intake-2026-12-16`, with relocation outside the
source project to `/private/tmp/lykn-full-stack-dist-relocation-2026-12-16`.
Historical log paths are intentionally retained. [Command receipts](receipts.tsv)
record exits; logs alone need not contain an exit annotation.

## Evidence strength

These are preserved author observations and same-author reruns. Neither an
independent review nor a source fix is claimed. The positive add control in a
clean directory succeeds without a discovery symlink; the explicit conflicting
config control fails and then succeeds with one. The original add failure was
described in notes, but its original failing stderr was not retained. Do not
present that original anecdote as the new controlled run.

## Intake checks

Ten bounded command replays have captured exits: five success controls and five
expected failure witnesses, itemized in the receipts. Native recursive byte
comparisons report no differences for the copied app package and original
staged-metadata directory. A checksum comparison of the delivered packet against
the assembled packet reports no changes (ignored target/dependency/bin trees
excluded). `git diff --check` passes for the discovery addition.

The existing Project07 Lykn-only document checker verifies this packet's local
Markdown destinations; [raw output](evidence/intake-links.log). It does not
validate anchors, external URLs or the truth of prose, and preserves its own
false-unused warnings. No compiler source changed, so no full source test-suite
or repository-wide acceptance is asserted.
