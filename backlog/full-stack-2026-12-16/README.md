# Lykn full-stack intake: repros and evidence

2026-12-16. Imported from Mycelium Project07; [GPT handoff](handoff.md),
[provenance](provenance.md), [command receipts](receipts.tsv).
Run commands with a native Lykn CLI and Deno on PATH. Replays here use the exact
native baseline recorded in provenance; release applicability must be checked
before choosing a repair. All generated output stays under ignored `target/`.

## DX01 → D-2612-ADCF: add can select a different Deno config

Source: `crates/lykn-cli/src/add.rs:152-153` at the pinned source commit calls
`run_deno(&["info", specifier])`, without selecting the `project.json` it edits.

From `repros/add/config-control/project/`:

```sh
lykn add npm:@tursodatabase/database@0.8.4
```

Expected: the owning project's `nodeModulesDir: auto` applies to resolution.
Actual: exact pins are written, then the command exits 1 because discovery
selects the explicit parent `deno.json` (`manual`). The parent is a deliberately
constructed control, not an assertion about the original app's ancestry.
See [failure](evidence/add-conflicting-discovery.log).

```sh
ln -s project.json deno.json
lykn add npm:@tursodatabase/database@0.8.4
```

The [symlink control](evidence/add-discovery-symlink-control.log) exits 0.
Remove just that newly created symlink before repeating the negative control.
The sibling clean case `repros/add/` also exits 0 with no symlink; retained in
[clean control](evidence/add-with-project-config.log). Thus a symlink is not a
universal prerequisite. Investigate explicit project-config ownership and avoid
silently changing native/lifecycle permissions as part of cache population.

## DX02 → D-2612-DIST: root imports disappear from staged runtime metadata

Root `project.json` pins Turso, while the package's `deno.json` contains its
name/version/exports/kind and no imports. This is a normal `lykn add` root
dependency shape. The source app has already passed the retained 35-check
[HTTP workflow](evidence/workflow-validated.log).

From `repros/staging/`:

```sh
lykn dist
```

It exits 0 ([original](evidence/dist.log), [recheck](evidence/dist-recheck.log)).
Copy the entire generated `target/lykn/dist/` contents into a fresh directory
outside any app/import-map ancestry. From that directory:

```sh
lykn run full-stack-spike/workflow-checks.js
```

It exits 1 before database/native binding loading: `@tursodatabase/database` is
neither a dependency nor in the import map. See [original failure](evidence/relocated-dist.log)
and [rerun](evidence/relocated-dist-recheck.log). Actual generated metadata is
retained under [staged-metadata](evidence/staged-metadata/project.json): root
workspace only, package Deno config without Turso imports, npm dependencies `{}`.
Native-addon installation is an additional deployment concern, not this failure.

Source locations: `dist.rs:1969` derives npm deps from package imports;
`:2079-2086` only computes root staged mappings for plugin workspaces.
These are relevant ownership paths, not proof that every dist configuration
fails. Decide whether staging should propagate required root imports, add should
support package selection, or app deployment needs a separate contract. Keep
package and application staging semantics explicit; never repair generated maps
by hand or imply dist is already a complete application deployment feature.

## DX03 → D-2612-TGRD: non-tail guard inside try is treated as an expression

From `repros/compiler/`:

```sh
lykn check minimal-guard-in-try.lykn
```

It exits 1 at the no-else guard, despite a following `true` expression in the
try body. [Source](repros/compiler/minimal-guard-in-try.lykn),
[original log](evidence/minimal-guard-in-try.log), [recheck](evidence/guard-recheck.log).
Expected statement behavior: a true input returns true; a false input throws
inside try and is caught, returning false. Confirm the supported source contract
before repair. The existing D-2608-W2HF concerns a genuinely expression-position
no-else form; do not equate a correct expression rejection with this guard case.
The app works around this using a separate validation helper.

## DX04 → existing D-2609-JSCF: typed tail throw emits invalid JS

From `repros/compiler/`:

```sh
lykn run minimal-tail-throw.lykn
```

It exits 1 with a parser error before the intended runtime exception. The typed
`:object` function emits `const result__gensym0 = throw error;`.
[Source](repros/compiler/minimal-tail-throw.lykn),
[unaltered generated witness](evidence/minimal-tail-throw.generated.js.txt),
[original log](evidence/minimal-tail-throw.log), [recheck](evidence/tail-throw-recheck.log).
Expected: valid abrupt-completion code preserving the original Error, or an
honest source rejection if unsupported. No lying return type or hand-repaired
generated JS. Extend the existing control-flow finding and test actual execution.

## DX05 → existing D-2609-UNUS: used member receiver is warned unused

From `repros/compiler/`:

```sh
lykn run member-reference.lykn
```

[Two-line source](repros/compiler/member-reference.lykn) binds `person` and
prints `person:name`. It exits 0 and prints Ada while warning that person is
unused. [Minimal log](evidence/member-reference.log). The original
[preservation log](evidence/preservation-check.log) records similar warnings
and successful execution of its referenced inputs. Root cause is not traced;
do not expand this one receiver example into a claim about every transformed
form. Keep ordinary genuinely unused warnings working during correction.

## DX07 → D-2612-NAPI: native setup needs useful diagnostics

Design gap, medium onboarding friction. The retained
[failed workflow attempt](evidence/workflow-attempt02.log) shows the actual
`NotCapable` FFI denial among Turso loader fallback errors. The final
[workflow](evidence/workflow-validated.log) succeeds using correctly scoped
grants. The loader's suggestion to run npm is third-party error text, not an
action performed or a recommended Lykn workflow.

The original smoke app used `target/lykn/node_modules`; the later app used
root `node_modules`. Diagnose the resolved config/library location, platform,
the loader's three named environment reads and missing scoped grants. Do not
infer binary causation from the version label/path difference. A proposed
doctor/setup feature should explain these before a stack of misleading loader
fallback errors. No automatic `-A`, native/lifecycle permission grant or package
installation policy is adopted here. Full original runnable native setup recipe
remains in Mycelium Project07's `spikes/01-turso-persistence/app/README.md`.

## DX08 → D-2612-PTST: plugin generator's testing dependency needs verification

The unchanged [generated project config](repros/plugin/project.json) pins
`jsr:@lykn/testing@0.5.2`; native host version is 0.6.0. Pinned generator source:
`crates/lykn-cli/bundled/plugin-create/packages/plugin-create/templates/project.json:6-7`.
[Creation](evidence/plugin-create.log), [build](evidence/plugin-build.log) and
[dispatch](evidence/plugin-dispatch.log) succeeded. Provider tests were **not
run**. This is a compatibility question, not a demonstrated failing test.

For follow-up, use `lykn plugin create` in a fresh workspace and run its own
documented build/test path through Lykn; inspect intended package support before
choosing a pin. The original complete generated provider is preserved in
Mycelium Project07. No publication is needed to verify this.

**Follow-up2026-12-17:** [Project12 Arc04S01](../../project12-language-workflow-hardening/arc04-verified-adopter-recipes/slice01-provider-testing-contract/closing-report.md)
closed the bounded verification question at delivered source6564824f/Bookc34ff52:
retained0.5.2, actual four named tests4/4 and frozen warm runtime4/4/lock0,
primary consumed-source identity and independently verified provider/Book/delivery
proof. Original no-test/fetch-failure intake above remains historical; no
incompatibility/version bump or all-phase offline claim follows.

## DX10 → D-2612-BDIR: book deployment command passes directory to compile

Book `src/part8/chapter38/6-deploy.md:4` teaches directory input; the
[copied page](evidence/book-ch38-deploy.md) is pinned in provenance. From
`repros/book/`, the same input shape (output redirected under ignored target):

```sh
lykn compile --strip-assertions packages/shortn-ui/ -o target/dist/
```

It exits 1, `Is a directory` ([log](evidence/book-directory-compile.log)).
Teach a verified workspace build or explicit entrypoint/browser-build recipe;
do not replace it with an untested deployment promise. Coordinate with the
existing Project02 Arc16 and separate book repo. No old chapter-wide validation
is claimed and no book change was made in this intake.

**Follow-up2026-12-17:** [Project12 Arc04S03](../../project12-language-workflow-hardening/arc04-verified-adopter-recipes/slice03-supported-deployment-recipe/closing-report.md)
closed10/10 at delivered sourcee407/Book16d with actual planning0d0b8a64:
supported explicit FILE/strip commands, unchanged whole static layout/native
helper/four served-resource proof and three accepted Book lessons. Exact
CI/publication/integrated proof passes. Original directory failure above is
retained; no full previous UI assembly/DOM/cloud/human acceptance inferred.

## DX06 → D-2612-HDRS: keyword keys are a documentation trap for HTTP headers

From `repros/book/`:

```sh
lykn run headers.lykn
```

It exits 0. [Source](repros/book/headers.lykn), [output](evidence/header-spelling.log):
`:content-type` becomes `contentType`, so Headers has `contenttype`, with
`content-type` absent. String pairs in `new Headers` preserve the required name.
This is intended keyword naming behavior, not a compiler spelling defect.
The book's [chapter37 routes](evidence/book-ch37-routes.md), lines 8-11, constructs
an analogous keyword CORS object; that declaration alone does not prove a live
HTTP failure because the shown helper sets literal headers separately.
Chapter38's API page already uses literal Headers pairs correctly. Teach the
working recipe consistently; do not claim all existing server examples are broken.

**Follow-up2026-12-17:** [Project12 Arc04S02](../../project12-language-workflow-hardening/arc04-verified-adopter-recipes/slice02-literal-http-headers/closing-report.md)
closed the documentation trap at delivered22c/a1. Exact Book helper15 and
keyword16 controls, paired Book6/2existing exclusions/formats, hosted/public/
integrated and actual planning58cb9450 receipts pass. Original intake remains
historical; intentional keyword semantics and correct Chapter38 are unchanged.

## Intake disposition

All seven new rows are open pending concrete owning-plan assignment; two
existing rows receive supplementary evidence. Mycelium renderer/reactivity
issues stay with Project06. DX09's Deno SSE cancellation warning and the passing
stream-cleanup recipe are application/runtime guidance, not a new lang bug.

The register's historical Trending census remains historical. This intake adds
six dogfooding-origin discoveries and one probe-origin discovery, plus two
probe supplements; no whole-register recount or independent acceptance is claimed.

## Receiving plan — 2026-12-16

Duncan subsequently requested a complete language hardening project, a tightly
related audit and Lykn Book updates for every change. The concrete receiving
home is [Project12 language workflow hardening](../../project12-language-workflow-hardening/project-plan.md),
with four mapped arcs, twelve planned delivery slices and per-scale ledgers.
The [assessment](../../project12-language-workflow-hardening/artifacts/assessment-and-design.md)
adds three reduced staging findings: D-2612-PIMP, D-2612-NDEP and D-2612-NEXP.
The original seven IDs and two supplements remain intact and are explicitly
mapped there. This later Operator instruction permits the finite lang project;
the original warning against duplicating Mycelium's app/renderer/Chapter39 is
still respected. Planning receipt is not source repair or independent acceptance.
