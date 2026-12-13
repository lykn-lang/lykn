# #11 reproduction and verification

## Baseline reproduced by CDC, 2026-12-13

Native CLI built from `641618012a3fe7b9f3d097431be9963ff621d2e6` with
`cargo build --offline --locked -p lykn-cli --bin lykn`. Rust 1.97.0 and
Deno 2.9.6. Commands ran in fresh workspaces with
`{"workspace":["./packages/witness"],"imports":{}}`, and one runtime member
named `@fixture/witness`. Its `b.lykn` provides the following export.

```lykn
(export (func greet :returns :string :body "hi"))
```

The entrypoint `a.lykn` reproduces the issue.

```lykn
(import "./b.lykn" (greet))
(console:log (greet))
```

| Actual command | Reported `./b.lykn` | Control changing only `a.lykn` to `./b.js` |
| --- | --- | --- |
| `lykn build` | Exit 0; built `a.js` imports `./b.lykn` | Exit 0; imports `./b.js` |
| `lykn dist` | Exit 0; staged `a.js` imports `./b.lykn` | Exit 0; imports `./b.js` |
| `lykn run packages/witness/a.lykn` | Exit 1; module `target/lykn/build/witness/b.lykn` not found | Exit 0; stdout `hi` |
| `deno check --no-remote witness/a.js` in fresh consumer | Exit 1; staged `b.lykn` not found | Exit 0 |
| `deno run --no-remote witness/a.js` in fresh consumer | Exit 1; staged `b.lykn` not found | Exit 0; stdout `hi` |

Each fresh consumer copied the actual staged package `witness/` into a
directory outside the Lykn workspace with an independent Deno config
`{"workspace":["./witness"]}`. No JSR access was required. The exact entrypoint
SHA-256 is `24c29443e38346e8a6a091d22b4f0645a6021c7df033566586de21ece79356e1`.
The dependency SHA-256 is
`bb8567acc92754b776e6001ccfd7592ad8d76f61e5a0056bad717a282dc3b406`.

## Operand context controls

CDC established three successful baseline controls with real `lykn run`.
These contain import-like names and source suffixes in data positions.

```lykn
(console:log (JSON:stringify
  (obj :import "./missing.lykn" :export "./missing.lyk" :dynamic-import "./also-missing.lykn")))
```

The workspace surface fixture prints all three paths unchanged. In the
standalone fallback inside `{"workspace":[],"imports":{}}`, the kernel
`(console:log (JSON:stringify (object (dynamic-import "./missing.lykn"))))`
prints `{"dynamicImport":"./missing.lykn"}`. The kernel switch fixture below
prints `matched`.

```lykn
(const dynamic-import "case-label")
(switch "case-label"
  (dynamic-import "./missing.lykn" (console:log "matched") (break))
  (default (console:log "wrong case")))
```

The empty workspace config matters. At the pinned baseline, running an otherwise
valid single source file outside all project configs fails because Deno is given
a missing `project.json`. That baseline behavior belongs to run configuration.

## Review observations before the final candidate

The reviewer built `d3d6eaee4993acc009558608e083bdad312c677c` independently
from an exact source snapshot. CDC used the resulting CLI, SHA-256
`c06383a045156b88bd1011b23f2ec0f5f2c794d683d237efe916ccb28fb06e6a`,
to verify the original source without any edits. Run, build, dist,
the deprecated alias, and a new Deno consumer all succeeded. In a copy
of the actual baseline workspace preserving output mtimes, the current
CLI changed the old `./b.lykn` spelling to `./b.js`. Removing the
referenced `b.lykn` then failed both build and dist and removed the invalid
generated member output. All three operand-data controls and a pre-existing
handwritten JavaScript symlink control preserved the baseline runtime values.

Independent review identified an actual nested-member bypass. With both
`./packages/parent` and `./packages/parent/child` declared, a parent import
of `./child/b.lykn` produced `./child/b.js` and a duplicate child artifact
under the parent's build directory. A separate baseline control used
`(console:log "child" import:meta:url)` to confirm that a child run used the
parent's duplicate output if the parent appeared first. This finding
kept SI-01 and SI-03 open for [iteration 01](../cc-prompt-iteration01.md).

Clippy flagged three style issues in the first candidate. The next source
commit `20a2dabf1e30f4a7da2b99c9bba72409b6979268` corrected those issues.
The full gate progressed through build and lints before five real plugin
provider tests failed on a fixture whose `exit-17.lykn` and `exit-17.lyk`
both emit `exit-17.js`. The correction assignment preserves the fixture's
two dialect paths with distinct stems.

## Independently reproduced maintenance finding

An unreferenced `unused.lykn` added, built and then removed can leave its
`unused.js` and `unused.d.ts` in the warm legacy build and subsequent
dist. Both the reviewer on d3d6eaee and CDC on 64161801 reproduced this
with the real CLI. That case concerns general orphan pruning. A
referenced missing source target is covered by #11, with an explicit
failure, and a fresh stage remains part of Project 09's package gate.

## Nested-member correction and full gate recovery

Independent review built
`dce44d8bafcf68b5094cca93ca627723dc4d5674` from its exact tree and ran
the nine source-module cases and eight real plugin provider tests. The
binary SHA-256 is
`6dd78acf3552d72aeabc09cde30577f795d4a0f728463c74863fb8ad29b70d25`.
CDC replayed the original source, explicit alias, warm refresh, missing
source, and unchanged operand data. The fresh Deno consumer was a sibling
of the workspace, configured only with the copy of the actual staged
package. Deno check and run passed with `--no-remote`.

CDC used a genuine baseline build of independently valid nested members.
The new build removed `target/lykn/build/parent/child/b.js` and ran the
child from `target/lykn/build/child/b.js`, as observed in
`import.meta.url`. Dist contained only the child's own copy. The
parent's import of `./child/b.lykn` then failed with the nested member
name in its diagnostic. The integration fixture now has distinct stems
for its surface and kernel entrypoints. Its original assertions still
exercise the real provider.

The full candidate gate first stopped at the scaffold runway test inside
the desktop worktree. The scaffold's local package link contained spaces,
and macro resolution tried to read its `%20` encoding as literal path
characters. CC reran the normal `make check` at the same source SHA in a
space-free local Git checkout and it passed all phases, including the
482 documentation examples.

Independent review then reproduced the remaining macro-only warm dist
duplicate. A build containing `parent-macros/child/b.js` from the older
CLI was reused by `lykn dist` and copied that child module and its
declaration under parent. The generated paths were compared to the
nested members' canonical source roots. This kept SI-03 and SI-04
open for [iteration 02](../cc-prompt-iteration02.md).

## Final candidate, 2026-12-13

Source `4e9cefec985ce54ab1a50a21c48d7bba9641bfba`, tree
`692c4e6ae2dfe4cd9263a2cac1a8e4fb72c5af14`. The independent reviewer
froze an executable from the exact source snapshot with SHA-256
`dd5e6eb021998df4f03c41ce0e84fefc262aed2d7493ea8b482c7d56e92f1e83`.

CDC checked the frozen executable's hash before and after replay. The
original unchanged pair prints `hi` in workspace run. Build, dist and
`build --dist` emit `./b.js`. Actual staged artifacts copied to a different
workspace pass `deno check --no-remote` and `deno run --no-remote`, which
prints `hi`. On the original pinned baseline build with a newer output
mtime, the candidate refreshes `./b.lykn` to `./b.js`. After removing the
referenced source in the disposable workspace, both build and dist fail
with an importer/specifier diagnostic and clear the invalid member output.

Independent review reproduced the macro warm-stage transition on the final
candidate. A real parent-only build emitted `child/b.js` and a declaration
under the macro parent. After declaring the child in the workspace, direct
dist kept `mod.lykn`, `mod.js`, `own.lykn` and `own.js` at the parent
and staged its child's compiled file under the child member only. The
reviewer also observed that a computed module specifier still emits
`import(modulePath)` and successfully selected a runtime `.js` path.

Both CC and CDC ran the normal `make check` with exit status 0 at the
exact final commit in a clean, detached local Git checkout with a
space-free path. The pinned Rust version was 1.97.0 and Deno was 2.9.6.
The gate includes dependency and citation checks, release build, clippy,
format, source checks, full Rust workspace tests, full Deno suite and
482 documentation examples. The source-module tests passed 10/10, real
plugin project tests passed 8/8, package kinds passed 6/6, and the scaffold
runway passed.

The CDC terminal transcript is
`/private/tmp/lykn-issue11.f0pKl7cX/final-make-check.log`, SHA-256
`4bde422762bd0045c03537f1357feec6c3440715b420ef5a52e5908603f92d60`.
It ends with `482 passed | 0 failed` and
`All checks passed (build + lint + test)`. The full command is `make check`
from the exact checkout with the pinned Deno on PATH. `DENO_DIR`
was `/private/tmp/lykn-11-deno` and `CARGO_TARGET_DIR` was
`/private/tmp/lykn11-gate/target`.

## Release integration, 2026-12-13

GitHub `release/0.6.x` advanced from `641618012a3fe7b9f3d097431be9963ff621d2e6`
to [merge `f0504067`](https://github.com/lykn-lang/lykn/commit/f0504067475ba9772b7a861082e1bab8774624e3).
The merge includes candidate `4e9cefec985ce54ab1a50a21c48d7bba9641bfba`
and retains the verified tree `692c4e6ae2dfe4cd9263a2cac1a8e4fb72c5af14`.

The full `make check` ran on that exact clean merge in the space-free
verification checkout with Rust 1.97.0 and Deno 2.9.6. It passed the build,
lint, full Rust and Deno suites, and all 482 documentation examples.
The merged run's transcript SHA-256 is
`026aca6ef2eae221ffe8430ca5159b7a7f1e5cfa40bf1b2de6fb9621fab30295`.
GitHub's branch ref read back the same merge commit after the push.
