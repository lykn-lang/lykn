# S13 local composition — independent verification

2026-12-19. Reviewer: the assigned Sol CDC context, independent of the Luna
implementation/execution contexts and of the arbiter's composition and gate
orchestration. This is acceptance of the bounded local composition checkpoint,
not closure of S13 or authority to promote it. No new semantic drift or serious
composition defect was found in the checks below.

Paths below identify scratch outputs from this review. They are not durable
inputs. Reproduce the checks from the [pinned composition](release-composition.md),
[original fixtures](bundle-removal-fixtures/README.md) and
[shared shadow case](host-capture-fixtures/README.md). The named
generations and absolute paths vary between fresh builds.

## Source and scope

Planning input: `db9f402b0c85f73b981c976d18e3361ec0825a45`.
Compiler candidate: `e9dc14d7`, replayed on release `746202ca`.
Book candidate: `28589f2`, replayed on `33abd069`.
Independent `git range-diff` reports `=` for every one of the six compiler
commits from `89b1ad72..c5528704` and four Book commits from
`56ccd982..6f62fa6f`. Inspection confirms the newer scoped-let/class-field
emission and explicit macro teaching remain alongside S13's changes.

The reviewed CLI copy is `sol/lykn-candidate`, SHA-256
`076f4959e61f0aab2171de46213f6af9aecf259b8402254e8e0740e8a9203984`.
Release CLI SHA-256:
`9fb491ddf1fce24d1b918733284d8d7154d08668b19591f9789d1923dd8f6f1d`.
Pinned execution tools are Deno 2.9.6, SHA-256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`,
and esbuild 0.27.4, SHA-256
`6d728a9e07e92beca9a042b2a35e76185a0a02ab5b4c494c71bdd5e738c22e95`.
All authored research logic is Lykn. No Python, fake service, identity change,
implementation repair, generated-JavaScript edit or repository promotion was used.

## Native removal and live-support checks

Copied the original ownership/shared/runtime fixtures and host-capture shared
fixture into `sol/`. Built all four with the release CLI and candidate ordinary
CLI, then compared complete ordinary build trees with `diff -ru`: all four
comparisons exited 0, including JavaScript and declarations.

Built candidate stable generations independently. `replay-removal.lykn` runs
the real tools over 11 entries in ordinary and stable modes: 44 readable and
minified esbuild builds and 66 Deno executions. Exact tool arguments, status,
stdout and stderr are preserved in `target/removal-replay/*-build.json`,
`*-direct.json` and `*-run.json`, beside actual bundles and metafiles.

All observed effect traces agree across modes and bundling except the
previously recorded TDZ difference. Dead public/private alias entries each
reduce to 71 bytes, containing their producer effect and completion effect.
Dead public/private shadow entries each reduce to 118 bytes, retaining the
lexical values and producer/completion effects. The fixed data helper is an
input to the dead-shadow graph but contributes no output bytes and leaves no
external import edge. Dead owner tokens, namespaces, cases, public projections
and exclusive captures are absent from these complete minified outputs.

The shared-shadow readable bundle retains one `Array.isArray` capture used by
both the live factory and independent named guard. The dead Exclusive family
and `Number.isNaN` are absent. Its direct/readable/minified executions all keep
the dependency and producer effects, good argument, `live 7 true true`, bad
argument and caught TypeError in order. The ordinary graph retains the dead
family and numeric capture. The unshadowed shared controls also retain their
live checks and effects.

The original getter fixture preserves `initializer,field,body`,
`initializer,field`, and the exact caught sentinel with
`initializer,throwing`. The invalid constructor argument executes before its
TypeError. TDZ remains `ReferenceError` unbundled and `TypeError` after esbuild
in both ordinary and stable modes, with argument count zero before failure.
This is the existing separate gate, not a new regression or a workaround.

## Public, browser and serialization checks

An independent archive of candidate `e9dc14d7` was built by the real native
workspace builder. Four existing focused test files then passed 22/22 with
the pinned Deno and repository configuration: qualified ADT patterns, qualified
guards, public ADT exports and browser host-reference compile-to-ESM. The log
is `target/s13-public-tests.log`.

The original `compile-other-routes.lykn` driver, copied as `other-routes.lykn`,
compiled the Book producer through maintained Public Source, the actual
`package-check/dist/lykn-browser.js` IIFE API, and the maintained writer
consuming real native kernel JSON. Each generated module executed with
`module-effect` followed by `argument-effect`; none gained an initializer hint.

`forge-json.lykn` attaches plausible purity, native-initializer and comment
fields to real native portable JSON and to a structured clone of real Public
expansion output. Maintained writer outputs remain byte-identical to their
unforged JSON/Public controls, contain no purity hint, and preserve both
effects when executed. These are real API negative controls. They do not
claim optimized Public delivery. Cold embedded and the full remaining
source/macro/fragment negative inventory retain their specific prior or Luna
evidence pending final route reconciliation.

## Package and release checks

Independently copied and executed the arbiter's actual direct and installed
package consumers. Both strict Deno TypeScript checks passed, including the
installed root and audit subpath. Direct JavaScript printed `3 Rejected`;
installed JavaScript printed `Accepted 3 Rejected Recorded saved`.

Inspected the actual complete arbiter gate logs: `make-check.log` ends in
success with 1,818 JavaScript/Lykn tests, 121 steps and 491 documentation tests.
`size.log` records the unchanged official gate at 86,799 gzip bytes, within
90 KiB, with its existing astring export-condition warnings. These broad
gates and build/dist orchestration were run by the arbiter; this reviewer
inspected their original outputs and independently reproduced the focused
runtime, Public and package boundaries above. They are not represented as a
second full make-check run.

## Default Book lesson

The exact producer/consumer source copied from the composed Book compiles in
a real project and `lykn run consumer.js` prints the documented three lines.
Producer JavaScript matches the arbiter's independently generated file.
Pinned esbuild retains `UniqueUnusedCase` and the same three effects, as the
lesson states for ordinary compilation. This remains a default-route lesson;
the optimized lesson is held.

Inspected actual HTML and extracted EPUB chapter content. Both contain the
complete example, explanatory distinction and retained macro introduction.
The rendered Chapter 16 link targets the Chapter 33 page and the newer macro
section remains. Arbiter logs show 7/7 changed-page fences, 15/15 renderer
protocol tests and configured HTML/EPUB generation. These rendered artifacts
and logs support this checkpoint; no new optimized-route claim was added.

## Ledger disposition

| Row | Independent checkpoint result | Remaining gate |
| --- | --- | --- |
| TI-01 | Native provenance code/delta inspected; portable JSON and cloned Public negatives reproduced | Full original route inventory and Public optimization obligations remain visible |
| TI-02 | Native whole-graph dead/live and fixed-helper composition reproduced | Public opt-in and wider approved contract are not implemented by this checkpoint |
| TI-03 | Native effects and focused Public/browser runtime controls reproduced | Existing TDZ deployment decision and final route reconciliation remain open |
| TI-04 | Range composition, ordinary-byte parity and package consumers reproduced; broad canonical logs inspected | Final Arc04/Arc06 handoff and promotion authority remain separate |
| TI-05 | Composed default lesson, exact runtime and bundled behavior reproduced; both rendered editions inspected | Final optimized-route lesson remains held |

No TI row is declared fully done by this receipt. Native local checkpoint
acceptance does not silently narrow the opening ledger.

## Review execution limits and retries

The first independent replay correctly stopped at the known TDZ class change;
its oracle was then made explicit for only the original TDZ-containing entries.
The fresh source archive initially lacked workspace build outputs; running the
real workspace build resolved the failed module loads. A first browser copy
used the wrong output directory; the real bundle was then copied from
`package-check/dist`. A minimal Book project copy initially omitted its member
and printed a warning; restoring the original member removed the warning.
These were verification setup failures, not product results.

A few initial direct no-config Deno invocations omitted explicit `DENO_DIR`
and may have used the host cache; subsequent commands use the copied isolated
cache. No repository input was modified. Native/compiler fixture warnings
remain recorded in tool outputs, including unused bindings in the replay
driver. Neither warnings nor these setup failures were called passing product
behavior.

## Final Luna return reconciliation


Read the actual complete return at `compose-cc/return/cc-results.md` and
inspected its runtime output population. Its independent 44 real bundle
builds, 18 default host-observer executions and 43 existing Public tests
corroborate the bounded native graph and conservative route claims. These
remain Luna-attested here; the independent executions above are identified
separately. The standalone runtime file population has 12 compiles and
11 explicit run logs; candidate checked TDZ is already covered by the actual
ordinary workspace direct run and this reviewer's replay. The report's
initial combined '11 compilations/runs' wording should not obscure that
accounting distinction.

The empty-DENO_DIR compile of a macro-free alias producer establishes cold
ordinary native compilation. It does not by itself exercise the embedded
Deno Source compiler, which is materialized on the macro subprocess path.
Keep the actual cold embedded route gap visible unless separately exercised.
This qualification and the remaining full forgery inventory do not block
the bounded local checkpoint; they prevent an unwarranted TI-row closure.

**Arbiter follow-up.** The [execution record](composition-execution.md#cold-macro-follow-up)
separately exercises an empty embedded cache and fills the twelfth direct
run. These extra observations are outside the CDC's independent runs.
