# S02 · CDC verification

Sol 6.1 High CDC independently reviewed Luna 6 High CC under the authorised
Autonomous Mode arrangement. CDC authored research witnesses only; CC authored
implementation/product tests. Lead owns Git, ledger disposition and integrated
gates. Reviewed 2026-12-26.

**Accept local S02** at `2400fa8b30ce7d982b92d8d1e2cc87526c248128`, source
`lang/.worktrees/p03-a22-constructors`, branch `codex/p03-a22-constructors`.
Baseline was clean `494b1cba`. CDC independently matched the final patch digest
`20ddc23013610917dcd081f018d65d4999123ee6e8f1b0a790d79a3bbdbe9276`,
read back commit/tree `d2b0b30968b85e8643cc88b4cc252f541a1f5aca` and confirmed
clean source status. No unresolved S02 blocker remains. S03/S04 are explicitly
held for Duncan's discussion, including read-only preparation; no arc closure,
promotion, push or publication is implied.

Evidence is retained in [modules.tar.gz](artifacts/modules.tar.gz). Original
paths below are under the assigned source worktree; CDC evidence is archived
under `target/a22-s02-cdc`. CC observations are doer-attested unless reproduced
below.

## Row walk and source review

| Row | Independent disposition |
| --- | --- |
| MG-01 | Reproduced native resolved-module and v1 interface tests, 7+5 passed. Independently built fresh Maybe/Badge/Envelope providers, a barrel with aliases and a distinct second installation, then compiled and executed a consumer checked and stripped. Nested applied fields, ordinary Badge construction and matching produce the expected values; wrong payload, installation and slots reject for their intended reasons. |
| MG-02 | Reproduced source-backed provider/consumer, interface and entry-selection tests. Independently used both Public and browser opt-in module entry points to rebuild actual products and run emitted local ESM modules without remote/npm access. Ordinary entries refuse module options. Reviewed fresh metadata: original owner identities, scoped parameter binders, nested owner references and selected frozen/mutable ABIs remain represented. Generated consumer imports point to local modules; no new runtime dependency is introduced. |
| MG-03 | Reproduced the native generated-declaration regression and the focused JS macro test plus existing quasiquote/macro tests. Independent literal, unquoted and spliced declaration templates construct/match real values on native checked/stripped, Public and browser. Literal object keyword and unquoted-key controls also execute. Three malformed generated declarations reject on all four routes; quoted positional payload remains data and explicit type references retain their role. |
| MG-04 | Reviewed the actual 10-file diff and shared/embedded source equality, reproduced focused tests and distinct witnesses, reviewed correction 01's naming-only test delta, and preserved failures and limitations. Source is frozen/committed by the lead. Local S02 acceptance is independent of the remaining arc gates. |

The causal production repair is 17 lines in `packages/lang/expander-core.js`
and its refreshed embedded copy. Compiled quasiquote previously emitted a
keyword as a primitive string, losing the AST keyword tag before declaration
validation. `compileStrategy.keywordLiteral` now constructs the same typed
keyword object used by the existing macro protocol; `expandStrategy` preserves
the original form. Both root and element walkers use that strategy. Unquote
and splice retain their existing syntax paths. No constructor-specific text
matching, source compatibility mode or module-profile relaxation was added.
Native `env.rs` already transports keyword S-expressions correctly.

Other changes are reviewed module-specific literals/tests and the declaration
in `examples/surface/imported-receipts/receipt.lykn`. Its explicit type export
is unchanged. Runtime v1 ABI controls remain supported ABI tests, not acceptance
of positional source declarations. Broad first-party refresh remains S03.

## Independent execution

- `deno test --config project.json --import-map target/a22-s02-cdc/import-map.json
  -A test/forms/producer-build.test.js test/forms/producer-closure.test.js
  test/forms/modules-consumers.test.js test/forms/imported-type-interfaces.test.js
  test/forms/module-entry-selection.test.js test/expander/quasiquote.test.js
  test/expander/macro-basic.test.js`: exit 0, **62 passed, 0 failed**;
  `target/a22-s02-cdc/final-deno.log`. The map redirects `lang/` to current
  source; browser wrappers therefore use the reviewed compiler. Lead separately
  checks built/release copies.
- Independently invoked the task's freshly compiled test executables
  `target/a22-cc/debug/deps/resolved_modules-0b705378dc4645bd` and
  `target/a22-cc/debug/deps/type_interfaces-4f96d9fd3a8a3aa9`, with
  `XDG_CACHE_HOME=$PWD/target/a22-s02-cdc/cache` and the existing Deno cache.
  Both exited 0: **7 passed** and **5 passed**, no filtered/ignored tests.
  Logs: `final-native-modules.log`, `final-native-interfaces.log`.
  CC built these under `CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0
  CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR=target/a22-cc`; CDC reran the
  actual test bodies without a concurrent heavy build.
- `cargo fmt --all -- --check`, `git diff --cached --check` and unstaged
  `git diff --exit-code`: exit 0.
- Lykn-authored `module-controls.lykn`, compiled by the task CLI then run
  with the same Deno config/map, passes four runtime routes and **12 typed
  rejection controls**, plus ordinary-entry refusals. All runtime routes print
  `9 true true approved`. Generated JS runs with `--no-config --cached-only
  --no-remote --no-npm`. Inputs, provider products, declarations and metadata
  remain in `target/a22-s02-cdc/{public,browser,native}`;
  `final-module-controls.log` records final outcomes.
- Lykn-authored `macro-controls.lykn` passes literal, argument-supplied and
  spliced declaration construction/matching, numeric object-key controls and
  **12 malformed macro controls** across four routes. Each runtime prints
  `literal 17 spliced 1 2`; direct keyword expansion has AST type `keyword`.
  `target/a22-s02-cdc/final-macro-controls.log` records outcomes. Macro state
  is reset between Public/browser calls; native invocations use fresh processes.

Correction 01 changes only descriptive macro names in one JS test. CDC
reviewed that delta and reran the complete final 62-test set. Production/native
inputs are unchanged by that correction; the independently executed native
and custom runtime evidence applies to the final tree. No test was skipped
or weakened to accept the source break.

## Preserved failures and boundaries

CC baseline focused module tests produced **9/35 passed, 26 failed**;
native resolved-module baseline produced **0/6 passed**. These mostly exposed
stale source literals. Final denominators include a new macro regression plus
existing macro/quasiquote and v1 interface tests, so they are not a constant-size
before/after benchmark. Logs are `target/a22-s02-cc/baseline-{deno,native}.log`,
updated/final logs and `correction01-{focused,full}.log`.

The generated-declaration probe reached a real missing-clause error before
the keyword repair, after initial cache-permission/empty-subprocess attempts.
The failing macro source and logs remain in CC scratch. CDC initially used
too broad a native diagnostic fragment and assumed direct scalar-string macro
results were supported; those exploratory failures are preserved in CDC logs.
They did not weaken final runtime or diagnostic assertions.

Two exact baseline comparisons prevent unrelated repairs from entering S02:

- Native imported ordinary Badge payload inside generic `Envelope<T>.Stamped`
  rejects before and after the clause change, checked and stripped. The baseline
  CLI SHA-256 is `dee54ec7d1e0b1cf067fc2f9f9e672bd385ef9e21e28f93362b3588c70795269`
  at `ac262de0`. All four provider builds succeed; consumers reject with
  `does not satisfy its declared field type`. Minimized source, manifest,
  output and stderr are in `proper-import-{old,new}-{checked,stripped}`;
  `proper-import-baseline.log` records the comparison. The lead owns follow-up.
- A direct compiled macro returning a quoted scalar string fails with
  `expandExpr: unexpected node type 'undefined'` both in exact baseline Public
  source and current Public. A direct keyword failed previously and now retains
  its type. `scalar-baseline.{lykn,mjs,log}` records both distinctions. The
  keyword repair does not claim to fix string-valued macro templates.

The lead separately replays the historical D-2612-QKEY object/function-header
controls and real imported-receipts example. Those observations are not
represented as CDC execution here. Whole-tree fixtures/tooling, teaching,
Book execution, reader-shorthand discussion and full arc acceptance remain
later obligations. S03/S04 have no implementation edits and are held.
