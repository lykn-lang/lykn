# HF-02 iteration02 candidate02 source/build record

Candidate source home:
`/private/tmp/lykn-p09-v4-s02-cc.iteration02.20261216/source-workspace-candidate02`.

Pinned compiler:
`/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn`
(SHA-256 `0691ccafa38fbfdd188d7b1f70c8a7f76f9d0ec5ff3a379d06d2542b317d3dbc`,
version `lykn 0.6.0`). Deno:
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` (SHA-256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`,
version `2.9.6`).

## Final candidate checks

All commands below ran from the candidate source home. The exact compiler
commands were direct invocations of the pinned binary.

- `lykn fmt --write fixture/native-interop.lykn fixture/server.lykn` — exit 0;
  both files reported `formatted`.
- `lykn check fixture/native-interop.lykn` — exit 0; 38 top-level expressions.
- `lykn check fixture/server.lykn` — exit 0; 15 top-level expressions.
- `lykn lint fixture/native-interop.lykn fixture/server.lykn` — exit 0; no
  findings across 2 files.
- `lykn build` — exit 0; both `@fixture/htmx-feasibility` and
  `@fixture/htmx-fixture` built under `target/lykn/build/`.
- `lykn dist` — exit 0; both workspace members staged under
  `target/lykn/dist/`.
- `DENO_DIR=/private/tmp/lykn-p09-v4-s02-cc.iteration02.20261216/candidate02-deno-dir`
  `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno check --config ./project.json
  target/lykn/build/htmx-fixture/server.js
  target/lykn/build/htmx-fixture/native-interop.js` — exit 0, no diagnostics.

Earlier failed format/check attempts and the earlier successful but superseded
candidate build/dist outputs remain in the scratch-root command records. The
candidate02 source was subsequently revised after manual emitted-JavaScript
inspection: listener registration and readiness output are bound and last;
the stream route returns its actual `Response`; async-generator consumption is
outside the `try` body whose emitted catch/finally handles cleanup; the final
generated source passed Deno check. No generated JavaScript was edited.

## Frozen inputs and generated outputs

`native-candidate02-manifest.sha256` identifies and verifies candidate source,
configs, both workspace build outputs, both staged package trees, and the
pinned compiler and Deno executables. It was verified with `shasum -c` from the
candidate source home (all entries `OK`). No further source, build, dist, or
generated-output changes are authorized within this frozen candidate.

An initial Deno check was also run before isolating its cache directory; it
returned exit 0 with no diagnostics. The final Deno check above used the
candidate-owned cache directory. This cache directory is separate from the
frozen source/build tree and is the exact environment intended for a future
server invocation.

## Process disclosure

After the candidate manifest was frozen, one shell `for` loop was used only to
read existing stderr records in this owned scratch root. It did not modify any
files or contribute acceptance evidence. That invocation violated the
no-shell-loops instruction and is retained here for provenance. All subsequent
commands use direct invocations.
