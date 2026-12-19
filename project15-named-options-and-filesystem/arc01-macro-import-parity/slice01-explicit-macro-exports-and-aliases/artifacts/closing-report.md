# S01 CC candidate handoff

Source worktree `lang/.worktrees/named-options-fs`, branch
`codex/named-options-fs`, base
`44630d6c93f9e0a162894435f075a72b386a495e`. Root owns Git and planning
disposition. This is proposed-done evidence for independent CDC review.
The tracked patch includes the new untracked example. Individual source
hashes are in [source-sha256.txt](source-sha256.txt). The compact
[receipts](cc-receipts.tar.gz) archive has SHA-256
`cbe50eaaa694b0030d4d9495dce4c75b143f2a02954bd59ec65869db9b10e066`.
It contains complete gate logs, initial failures, source patch and
replay inputs and emitted output. Scratch paths in the probes refer to
the CC machine and must be relocated for replay.

## Source inventory

- `crates/lykn-lang/src/expander/pass0.rs` parses original and local names
  with source locations, checks duplicates and lookup on both cache paths,
  unwraps explicit macro exports and filters module exports.
- `crates/lykn-lang/src/expander/pass2.rs` dispatches a surface alias by
  the original registered name.
- `crates/lykn-lang/tests/macro_expansion.rs` adds native integration controls.
- `packages/lang/macro-imports-deno.js` and
  `crates/lykn-lang/embedded/packages/lang/macro-imports-deno.js` accept
  exact three-element alias and as forms and reject malformed bindings.
- `test/integration/macro-module.test.js` checks the two spellings.
- `docs/guides/00-lykn-surface-forms.md` teaches explicit exports and aliases.
- `examples/surface/macro-alias.lykn` runs against the existing exported
  `test/fixtures/macros/basic-control.lykn` fixture and names it in its comment.

## Readback and compatibility

The public loader clears and restores its module environment, exports
explicit definitions and surface registrations, retains compiled function
objects under local aliases, and caches by resolved path and mtime. Native
previously accepted bare local definitions, ignored export wrappers and
looked up the alias instead of the original. Native now preserves
compiled bodies and the original surface name. Native cache lifetime is
one expansion and public duplicate-path policy remains stricter.

The live bare-only native compatibility witness is
`expand_local_macro_from_encoded_file_url_path`, which writes a bare
answer macro to an encoded file-URL path. The existing authored
`basic-control`, `advanced-control` and circular fixtures explicitly
export their macros. The `unexported` fixture deliberately mixes a private
and exported macro, and existing public negative tests reject the private
name. Bare local definitions in normal source/tests are generally local
calls, and this census does not justify removing the native compatibility
lane. Surface modules retain their registered public names. Imported
helpers are never implicitly reexported. The existing surface testing
package provides actual runtime imports.

Read the relevant pass 0/1/2, cache, environment and Deno protocol code,
public loader and registration/expansion code, testing package entry and
fixture callers. The guide change follows the surface reference's
macro/import sections. The repository skill already teaches alias for
ordinary imports and requires explicit macro binding lists, so its rules
remain applicable. The initial reference reads included the repository
AGENTS and Lykn skill, Rust ownership/error guidance and JS/Deno
guidance, with the anti-pattern guide consulted before the surface guide.

## Validation receipts

- Initial `cargo fmt --all -- --check` exited 1 before formatting.
- Initial `cargo test -p lykn-lang --lib expander::pass0 --offline` exited
  101 with 25 passed and 13 failed because sandbox Deno spawning returned
  Operation not permitted. The authorized subprocess retry passed 38/38.
- First `cargo test -p lykn-lang --test macro_expansion --offline` exited
  101 with 8/10 passing. Two prospective fixtures called `(helper)` in a
  macro body, producing `macro expansion error: helper is not defined`.
  The compiler treats that body as JS, so the corrected controls test
  visibility independently of unsupported helper calls. The retry passed
  10/10. The final full gate ran 11 macro integration tests after adding the
  ordinary-member control.
- First `make check` exited 2 at generated_name_hygiene, 17/18 passed.
  Source was edited during the release build, and the stale-compiler guard
  correctly rejected the binary. After freezing edits and formatting,
  `make check` exited 0. Rust suites and their individual denominators are
  in the full log. JS/Lykn passed 1806 tests and 117 steps, docs passed 491.
  Example execution also printed `The guard passed.`
- `deno test --cached-only --config project.json -A
  test/integration/macro-module.test.js` exited 0, 3/3.
- `make check-cited-paths` exited 0, 64 documents and 601 historical
  citations. This is a working-tree candidate, so committed-HEAD citation
  checks do not independently prove the uncommitted diff.
- `make bundle-size-check` exited 0. Historical baseline 27630 bytes,
  current gzip 84960 bytes, delta +57330, budget 92160. The bundler
  reported existing astring export-condition warnings.
- `make build-dist` exited 0, five packages staged. The canonical,
  embedded and staged loader SHA-256 all equal
  `7d27d02680b3335322f746040627a6a1b554f83ac7d6c6fccaca2b210e00be65`.
  Staged testing entry matches source. A real file-URL import of staged
  testing with an alias compiled and ran in both compilers, each printing
  `staged testing passed`.
- With a new owned XDG cache, native compiled and ran the explicit alias
  tiny probe, printing 41. Checked and stripped native filesystem probes,
  legacy checked filesystem, and public explicit filesystem all printed
  three identical text values and byte length 8. Native/public compile
  and execution exits were 0. The cold extracted loader matched source.
  Runtime used Deno cached-only with a read grant for the input file.
- Browser driver exited 1 with the expected
  `import-macros not available in browser` for the relative file import.
  Browser filesystem loading remains unsupported.

## Proposed row disposition

- EX-01 — Native/public actual explicit alias and fs probes passed.
  Native integration covers distinct same-spelled ordinary macros and
  exact qualified alias plus ordinary member call. Public alias tests and
  actual generated execution passed.
- EX-02 — Native tests cover private/imported names, missing originals,
  malformed forms, duplicate local names and cached lookups. Public
  existing private and duplicate tests pass in the canonical suite.
  Native cache-hit repeated module imports are supported; public rejects
  duplicate module paths by design.
- EX-03 — Legacy encoded file URL and existing testing surface alias pass.
  A distinct same-name surface instance collision remains. Copies of the
  existing bundled-impl fixture register greet with Hello versus Other.
  Native compilation exits 1 with `macro 'greet' not exported by
  ./surface-b/mod.lykn at 2:40`; public compiles and runs both, printing
  `Hello, A` and `Other, B`. The native evaluator tracks one global
  registration by name and reports only newly added keys. Route this exact
  witness to S02 for bounded assessment. No global evaluator redesign
  was made in S01.
- EX-04 — Full check, cited paths, DD-37, staging, cold extraction and
  actual staged consumer passed. Guide and runnable example updated.
  Independent CDC replay and root disposition remain outstanding.

No filesystem library, await validation, release integration or publishing
was attempted. The baseline macro-body helper-call limitation remains and
should be distinguished from private-name visibility. The original
feasibility evidence remains intact.
