# Full-stack intake assessment and bounded language audit — 2026-12-16

## Conclusion and scope

The intake merits one finite language/toolchain hardening project. Nine retained
obligations span compiler behavior, config resolution, staging and teaching;
their shared dependency/config/consumer boundaries make coordinated acceptance
useful. The new project owns those bounded deliveries and the three additional
staging defects below. It does not own Mycelium's app, persistence design,
renderer recovery/reactivity, browser acceptance or Chapter39.

Duncan explicitly requested a **super-tight audit for related undetected lang
issues**. The investigation bound is the intake's compiler/config/staging/
provider/Book paths and immediate contract neighbors, with local native minimal
replays and source inspection. Stop after classifying these paths and recording
additional concrete findings; no whole-repository sweep, performance/security
audit, native-platform matrix or open-ended research. That stopping condition
is met. Any extension needs its own agreed scope and resource bound.

This is diagnosis and planning only. No source or Book file was changed, no
remote action occurred and no fix is accepted. All new observations are
planner-attested; later independent repair acceptance must reproduce them.
The audit skill's broad all-language/full-repository report scope is narrowed
by Duncan's explicit boundary. This single scoped report preserves root-cause
locations, severity, scale, controls and route limits without claiming a full
language audit.

## Sources, baseline and audit map

Source home: `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, branch
`release/0.6.x`, commit `c12e0da7373079be16b7f06a6cf45687a486242c`.
Immutable source links in this report resolve against that commit. Read the
source README, repository AGENTS, source-owned Lykn skill, relevant error/CLI
guidance and `docs/philosophy.md`. Philosophy and AGENTS establish the architecture:
source-only authoring, Lykn-only project tooling, compiler-owned output quality,
parallel native/public implementations and distinct planning/source homes.

| Surface | Inspected boundary and evidence | Language/scale and limits |
| --- | --- | --- |
| Compiler | classifier/forms.rs consumed-role walker; emitter/forms.rs typed result wrapping and existing completion adapters; analysis/mod.rs exact atom walk and scope.rs lookup; public mod/classifier boundary; existing throw/try tests | Rust function→module→compiler pipeline→native CLI; JS/Deno maintained equivalents inspected at boundary, not execution-audited; Lykn intake reproducers replayed |
| Dependency setup | add.rs parser/cache boundary, main.rs cmd_add explicit project lookup/write-before-cache, config.rs project/package models; retained parent-config positive/negative controls | Rust CLI/config logical unit; original cached npm/native records inspected, not newly replayed against network/native permissions |
| Staging | config.rs package imports and npm extraction; dist.rs stage_runtime, staged_jsr_imports, metadata writers/build_dist; source-module/live-output/plugin/publishing tests | Rust function→metadata module→CLI→workspace/export contract; new minimal Lykn package staged and executed in and outside ancestry |
| Provider starter | bundled plugin-create config/README/tests and real generated-provider test in crates/lykn-cli/tests/plugin_create.rs | Lykn templates/config plus Rust CLI integration; actual fresh create/build; fresh-cache test blocked before provider tests |
| Book | clean separate Book at28d1e050; SUMMARY and inspected CLI/project/runtime sections; retained chapter37/38 witnesses | Markdown/config/Lykn lessons; path/contract assessment, not fresh Book behavioral/format acceptance |
| Delivery/system | root/member config, Deno/npm metadata, native/library permissions and Mycelium/Book receiving owners | Cross-language/package and system boundaries assessed only for mapped paths; no global workspace review claimed |

Crates `lykn-lang`, `lykn-cli` and umbrella `lykn` are the native workspace.
`packages/lang` supplies the maintained public compiler; source tests exercise
compiled Lykn and JS consumers. Generated `target/`, dependencies, caches and
vendored Mycelium renderer bytes are outside source audit. Reproducers use Lykn;
no research helper in another scripting language was authored or executed.
The original imported renderer is not reviewed or edited by this project.

The native CLI SHA-256 is
`0330f462df5f6cd4a367f386ef3d619158bb2521e019361489291a449571ffe0`, matching
[intake provenance](../../backlog/full-stack-2026-12-16/provenance.md).
Replays used Deno2.9.6 at
`/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime/deno` on macOS ARM64.
PATH exposed the release home's `bin`, that Deno directory and system tools;
no npm or Node executables were exposed. New DENO_DIR was
`/private/tmp/lykn-p12-audit-cache`; provider creation/test also used
`XDG_CACHE_HOME=/private/tmp/lykn-p12-host-cache`.

0.7.x/0.8.x source differs substantially in the affected emitter/classifier/
analysis/stager files. Only add.rs matched the comparison against this 0.6.x
baseline; that is source similarity, not runtime/config applicability proof.
No later-release/public/browser/embedded regression claim is made.

## Intake assessment

The permanent nine-obligation mapping and exact delivery owners are in the
[project plan](../project-plan.md#mandate-and-permanent-mapping).

| Obligation | Assessment and priority | Evidence strength/remaining decision |
| --- | --- | --- |
| DX04 / JSCF tail throw | High, demonstrably invalid generated JS. First usable compiler repair; include already retained value-match fallback | New native replay agrees with intake. Preserve original Error/effects and completion contracts; wider constructor/control cases retain P07 |
| DX03 / TGRD | Medium authoring defect candidate strongly supported by role walker and intended try statement behavior | Native rejection replayed; classifier sends inherited consumed role to every try argument. Settle supported role contract, preserve genuine consumed-if rejection |
| DX01 / ADCF | Medium config mismatch; explicit parent/clean/symlink controls distinguish conditions | Retained original controls plus inspected unconfigured deno info boundary; no new registry/native replay here |
| DX02 / DIST | High portability gap for root-import app shape | Retained successful source35-assertion HTTP workflow and actual relocated resolution failures; choose library/app staging boundary before repair |
| DX05 / UNUS | Medium diagnostic trust failure; output is still correct | New native member replay; exact atom person:name cannot mark binding person via exact-name scope lookup. Wider transformed references remain untraced |
| DX07 / NAPI | Medium onboarding/design gap, not a demonstrated native-runtime defect | Retained scoped denial/success; propose minimum guidance/diagnostic surface, not a general doctor implementation |
| DX08 / PTST | Verification question; no demonstrated testing-version incompatibility | Fresh create/build pass, test dependency fetch fails before tests. Current source already tests four generated cases; resolve actual support before pin change |
| DX10 / BDIR | Medium broken taught directory command | Retained Is-a-directory failure and pinned Book page. Replacement must be actually executable, including browser build semantics |
| DX06 / HDRS | Low teaching trap; keyword normalization is intended | Retained Headers spelling control; chapter38 correct literal recipe and chapter37 literal helper prevent overclaiming a live server bug |

## New audit findings

Three new High findings, all rooted in Rust staging/config code. No new
Blocker/Medium/Low finding is manufactured from the inspected boundaries.

### D-2612-PIMP — ordinary staged packages lose their own import map

- **Severity:** High: a successfully staged package fails under a realistic
  supported alias configuration, even without any external dependency.
- **Location:** [dist.rs:1214–1221](https://github.com/lykn-lang/lykn/blob/c12e0da7373079be16b7f06a6cf45687a486242c/crates/lykn-cli/src/dist.rs#L1214-L1221),
  [dist.rs:1946–1947](https://github.com/lykn-lang/lykn/blob/c12e0da7373079be16b7f06a6cf45687a486242c/crates/lykn-cli/src/dist.rs#L1946-L1947),
  [dist.rs:2079–2086](https://github.com/lykn-lang/lykn/blob/c12e0da7373079be16b7f06a6cf45687a486242c/crates/lykn-cli/src/dist.rs#L2079-L2086);
  package import model [config.rs:403–405](https://github.com/lykn-lang/lykn/blob/c12e0da7373079be16b7f06a6cf45687a486242c/crates/lykn-cli/src/config.rs#L403-L405).
- **Scale/category:** file/module through workspace-package consumer;
  correctness / configuration invariant.
- **What's wrong:** ordinary runtime staging passes only the optional
  plugin-workspace-derived imports to write_deno_json; the package's own imports
  are not emitted. Without a plugin that argument is None, so imports disappears.
- **Failure:** [new fixture](repros/staging/packages/local-map/deno.json)
  declares local-helper→./helper.js. `lykn dist` succeeds and exports/files
  exist; running staged entry.js fails resolving local-helper. The relative
  control prints42. The failure repeats after copying the whole dist outside
  source ancestry. This is independent of DX02 root-only imports and native npm.
- **Fix:** in stage_runtime/build_dist/metadata writing carry the agreed effective
  member import map with correct relative bases and root/member precedence;
  keep plugin handling and source-output normalization intact. Verify actual
  execution, not only presence of an imports object.
- **Owner:** Project12 Arc03 S02 / ledger S02. Add paired Book module/config lesson.

### D-2612-NDEP — npm prefix aliases overwrite the dependency with a slash version

- **Severity:** High: common bare/prefix dependency metadata becomes incorrect
  in the generated artifact that a downstream package consumer receives.
- **Location:** [config.rs:470–476](https://github.com/lykn-lang/lykn/blob/c12e0da7373079be16b7f06a6cf45687a486242c/crates/lykn-cli/src/config.rs#L470-L476),
  [dist.rs:1969–1973](https://github.com/lykn-lang/lykn/blob/c12e0da7373079be16b7f06a6cf45687a486242c/crates/lykn-cli/src/dist.rs#L1969-L1973).
- **Scale/category:** function→configuration translation→package artifact;
  correctness / dependency identity.
- **What's wrong:** extraction treats both npm:astring@1.9.0 and its directory
  prefix npm:astring@1.9.0/ as package versions. In source insertion order,
  write_package_json overwrites the first dependency with version1.9.0/.
- **Failure:** add the same standard bare/prefix pair to the new fixture's
  package imports. Staging still exits0, but generated dependencies is
  `{"astring":"1.9.0/"}`. The input pins1.9.0. No npm install/publication was
  attempted; the reproduced claim is incorrect generated identity/version,
  not a measured registry rejection. Fixing root dependency propagation without
  this correction would expose the same problem for root-created pairs.
- **Fix:** normalize npm root package identities and versions separately from
  import aliases/prefixes/subpaths; coalesce equal pins and handle genuine
  conflicts explicitly. Do not silently strip arbitrary strings into invented
  packages or convert JSR imports to npm without a supported rule.
- **Owner:** Project12 Arc03 S03 / ledger S03, paired Book dependency/alias lesson.

### D-2612-NEXP — npm exports advertise mod.js regardless of declared entrypoints

- **Severity:** High: the advertised default entry can be absent and supported
  subpaths are omitted despite successful staging and correct Deno exports.
- **Location:** [dist.rs:1976–1991](https://github.com/lykn-lang/lykn/blob/c12e0da7373079be16b7f06a6cf45687a486242c/crates/lykn-cli/src/dist.rs#L1976-L1991).
- **Scale/category:** function→package public API→cross-registry consumer;
  correctness / API contract.
- **What's wrong:** write_package_json fixes main and default exports to
  ./mod.js and never translates pkg_config.exports or normalized admitted
  outputs. A valid non-mod entry or declared subpath is not represented.
- **Failure:** fixture declares default ./entry.js and ./helper→./helper.js.
  Deno metadata preserves both and both files are staged; npm metadata advertises
  only ./mod.js, which is absent. This was reproduced by generating/inspecting
  actual metadata and file listing; no npm executable or publication was used.
- **Fix:** derive npm main/exports from the same admitted normalized public
  outputs as Deno, respecting string/object/source suffix/plugin cases. Verify
  every declared target and nested exported files at the actual package boundary.
  Nested npm files admission is an acceptance check, not another proven finding.
- **Owner:** Project12 Arc03 S04 / ledger S04, paired Book public-export lesson.

## Replays and controls

Commands below use the pinned native CLI/PATH/config environment described above.
These are actual captured tool exits and salient output, recorded together to
preserve distinctions without copying generated files into planning. Generated
bytes remain under ignored target/. Historical intake commands/logs stay in the
original packet and [its receipts](../../backlog/full-stack-2026-12-16/receipts.tsv).

| Cwd | Command | Actual result |
| --- | --- | --- |
| Intake repros/compiler | `lykn check minimal-guard-in-try.lykn` | 1; 6:5 error if in expression position requires an else branch |
| Intake repros/compiler | `lykn run minimal-tail-throw.lykn` | 1; SyntaxError Expression expected at const result__gensym0 = throw error |
| Intake repros/compiler | `lykn run member-reference.lykn` | 0; unused binding person warning, then Ada |
| This artifacts/repros/staging | `lykn dist` | 0; @p12/local-map staged; initial fixture has local alias only |
| That target/lykn/dist/local-map | `lykn run entry.js` | 1; local-helper not a dependency and not in import map |
| That target/lykn/dist/local-map | `lykn run control.js` | 0;42 |
| /private/tmp/lykn-p12-staging-relocated | `lykn run local-map/entry.js` | 1; same local-helper error outside source ancestry |
| /private/tmp/lykn-p12-staging-relocated | `lykn run local-map/control.js` | 0;42 |
| This artifacts/repros/staging | `lykn dist` after adding exact bare/prefix npm pair to package config | 0; dependencies now astring1.9.0/; nonexistent mod.js still advertised |
| /private/tmp | `lykn plugin create p12-provider --path /private/tmp` | 0; source plugin created with build/test/dist next steps |
| /private/tmp/p12-provider | `lykn build` | 0; @your-scope/p12-provider built |
| /private/tmp/p12-provider | `lykn test` | 1 during compile/dependency loading; @std/path manifest fetch failed, before generated tests executed |

Relocation copied all initial `target/lykn/dist/` contents with native `cp -R`
to the fresh /private/tmp location. It did not edit generated maps. The later
npm-pair extension is present in the retained fixture; the first alias-only
stage/relocation preceded that extension. Replaying the final fixture covers
all three findings; no Turso, network dependency or native addon is needed to
stage it or run the relative control. Only the intentionally missing import
map prevents entry.js resolution.

Provider failure excerpt:

```text
error compiling test/mod_test.lykn: current-host compiler exited with exit status: 1
error: JSR package manifest for '@std/path' failed to load.
Import 'https://jsr.io/@std/path/meta.json' failed.
```

This is a preserved failed attempt, not four failed provider tests. Do not
count zero selected tests as a compatibility result. The current existing
generator integration test at
[plugin_create.rs:1224–1260](https://github.com/lykn-lang/lykn/blob/c12e0da7373079be16b7f06a6cf45687a486242c/crates/lykn-cli/tests/plugin_create.rs#L1224-L1260)
already creates/builds/tests/stages a real child and asserts all four test names
and4passed/0failed. That source coverage was inspected, not executed here.

### Clean checks and qualifications

1. The relative-import control still prints42 both staged in place and relocated;
   this rules out missing helper bytes or broken named export as the alias failure.
2. Generated Deno exports preserves both declared entry.js and ./helper mappings;
   the observed export loss is in npm metadata, not that Deno export map.
3. Fresh core plugin creation and source build succeed under the pinned host;
   no creation/build defect is inferred from the subsequent test fetch failure.
4. The member receiver example still prints Ada and exits0; this witness is a
   false diagnostic, not a member runtime-value failure.
5. The try guard is rejected with nonzero status and a source diagnostic; it is
   not silently accepted as valid JavaScript in this run. The classification
   contract is the problem to repair.

These checks are deliberately narrow. They do not establish global compiler,
stager, provider, native runtime or Book cleanliness.

## Design direction and decision gates

| Decision | Grounded recommendation | Gate/consumer |
| --- | --- | --- |
| Release target | Choose applicable maintenance release explicitly; keep planned-release null now and assess later branches at actual delivery pins | Operator before source assignment/integration; no automatic propagation |
| Abrupt exits and try roles | Reuse completion/role machinery. Preserve thrown identity/effects before typed result binding and walk try sequences with real statement/tail roles; retain genuine expression-if rejection | Arc01 source-grounded design before CC prompt; no broad return semantics rewrite |
| Receiver uses | Resolve receiver lexical binding rather than blindly treating a colon atom/property as a variable; preserve shadowing/property negatives | Arc01 S03; use existing binding infrastructure and test actual maintained routes |
| Config selection | Pass the already found owning config/path to preparation subprocesses; keep scoped permissions and lock/overlay contracts explicit | Arc02 S01; coordinate P08 dependency lifecycle without inventing a lock format |
| Root/member imports | Root defaults plus explicitly modeled member ownership/precedence and correct relative bases; retain required runtime mappings, not unrelated dev/macro graph | Arc03 S01/S02 agreement before implementation; determine supported target forms and conflict policy |
| Library versus app staging | Keep package staging honest; either satisfy promised relocated app runtime mapping or supply a separately verified supported app recipe | Operator/design resolution in Arc03; DX02 cannot disappear into documentation alone |
| npm metadata | Translate normalized package identity/version and admitted public outputs instead of stringly alias versions or fixed mod.js | Arc03 S03/S04; actual artifacts/consumer behavior plus Book examples |
| Native setup UX | Begin with verified scoped recipe and improve actual config/loader diagnostics only as needed; no general doctor or automatic grants unless separately adopted | Arc02 S02; native library/config path and actual denial/success evidence |
| Provider testing pin | Run intended generated tests and inspect real lock/support policy; retain0.5.2 if compatible, change only if needed with regressions | Arc04 S01; infrastructure must permit actual dependency load |
| Teaching | Every change ships its Book update in the same slice, including diagnostic fixes and unchanged-pin verification outcomes | Binding Duncan follow-up; project/arc/slice Book ledgers and paired independent review |

The recommendations are sufficiently concrete to detail slices; consequential
unsettled choices remain explicit. A roadmap is not an issued implementation
recipe. Detailed source design, current tests and prompt-author readiness are
required before any CC prompt. No further investigation is authorized by an
unchanged missing dependency; proceed with ready planned work or surface the
actual blocker.

## Modernization and handoff

The bounded architectural move is shared dependency/output ownership through
staging and real consumer checks. Each correction lands with its applicable
native/public delivery tests, user guidance and Book lesson; there is no
separate cleanup phase postponing usable output. Potential compatibility costs
are newly correct source admission, corrected false warnings and changed staged
metadata. Record migration/rejection behavior in each affected slice.

Defer unrelated metadata/licensing defaults, whole npm platform support,
installer/doctor products, all compiler control forms, general source-map/cache
pruning and app/browser/runtime work to their existing owners or a separately
authorized mandate. No such deferred possibility is silently counted as a new
finding. Original DX09 SSE cancellation guidance stays application/runtime
guidance; it is not a new lang bug.

The four [arc plans](../project-plan.md#arc-roadmap-and-delivery-order) and their
ledgers now supply concrete owners, acceptance and Book mappings for all twelve
obligations. Return accepted revisions and recipes through Duncan to Mycelium
Project07; preserve its35-assertion HTTP result as historical evidence until
the exact composed workflow is rerun. No browser DOM acceptance is inherited.

## Planning author checks

- Project-only local Markdown destination check: PASS,11documents/25local links,
  using Mycelium Project07's existing unmodified Lykn
  `artifacts/tools/check-document-links.lykn`. It was run through the pinned
  `lykn run` from this project's repro workspace with read access scoped to
  lang planning. It checks path existence, not anchors, remote URLs, prose truth
  or independent acceptance. Its known false-unused warnings remain visible.
- The first invocation from /private/tmp failed because that invocation had no
  project.json. The subsequent valid-workspace run above passed; no config or
  compiler workaround/edit was introduced, and the failed attempt is retained
  here rather than labelled a link failure.
- Direct filesystem check: all20distinct Book files named by the slice map
  exist in the pinned separate Book checkout. This is destination verification,
  not Book edit, fence, command, rendered or edition acceptance.
- Scope reconciliation: nine original intake obligations plus three additional
  audit findings map to twelve planned delivery slices across four arc plans;
  each has a source/guidance deliverable, observable acceptance, named Book
  lesson and arc ledger row. Project composition/Book/delivery rows remain open.
- `git diff --check` passed for the planning edits. No source/Book change was
  made; source `make check` and Book builds were not run or claimed for this
  planning-only candidate. Shared planning changes from other conversations
  were observed and left to their owners; commits use explicit own paths.
