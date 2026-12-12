# CC assignment — Arc06 S01 local plugin onboarding

Initial implementation, 2026-12-12. Exact assignment:
`arc06-uat/slice01-local-plugin-onboarding/cc-prompt.md` under Project08.
No predecessor prompt; corrections used0/5. Execute this implementation and
return it to CDC `/root/cdc_arc06`, whose independent judgment gates acceptance.

## Authority, source and ownership

Duncan explicitly authorized the initial four-slice Arc06 implementation batch:
“AMAZING! Okay, let's do it! (implementation) Same Autonomous Mode :-D”.
Unchanged explicit assignments are OpenAI gpt-6-luna/high CC and OpenAI
gpt-6.1-sol/high CDC/independent review, no fallback. Confirm the requested
configuration can be honored; do not substitute a different model/effort.
Two contributors apply. This CC has exclusive source/index/build mutation lease
for S01 in:

`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`

Branch `codex/cli-plugin-onboarding`, clean baseline
`08a20a1aa6da782d01c17244377a4d8a60f3e698`. Recheck branch/status/HEAD before edits.
Do not author the old release checkout, source main, book or any other branch.
Planning authority is CDC in `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`
on `planning`; read its current governed documents, but do not edit canonical
plans/ledgers/prompts. Return findings/evidence to CDC. Root performs blocked
native Git transport if needed; report exact denied command rather than changing
checkouts or metadata. Release08 and divergent maintenance99a09c7f remain intact.

Deliver a reviewable locally committed native CLI capability: a separate
ordinary consumer runs `lykn plugin add ../greeter`, then `lykn greeter
test-command Ada` after author build, without hand registration. Source guide
and maintained examples ship with the capability. S02 adds JSR later; S03 owns
source metadata/descriptor v2; S04 owns the book. No merge/rebase/cherry-pick,
push, PR, publication, release, remote CI or arbitrary new scope. Existing CI
allowances do not transfer. Finish available local work before returning any
external-platform gate. Initial batch completion is not rolling UAT or project
acceptance.

**Tooling policy:** all helper/script/orchestration/validator/evidence-processing/
JSON/command-construction logic authored for Lykn must be Lykn. No Python
execution is permitted; no parity exception exists. Do not substitute Node,
handwritten JavaScript, Ruby, Fennel or shell-as-logic. Native direct commands
and simple filesystem lifecycle are allowed. Product Rust and native Rust
tests are appropriate; authored fixture programs must be surface Lykn. Keep
compiled/generated outputs under ignored `target/` paths. No broad Deno grants,
`--force`, `--unsafe`, skip-checks or unrelated dependency changes.

## Required reading and intake

Skill root for this environment:
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`.
Resolve named installed skills there; source-relative paths below are in the
assigned task checkout at08. Planning-relative paths are under
`/Users/oubiwann/lab/lykn/lang/.worktrees/planning/project08-cli-plugins`.
Use bounded contiguous reads and recover all truncation. File existence,
grep headings, hashes or another context's receipt are not complete reading.

| Order | Input | Scope and purpose before dependent work |
|---|---|---|
| 1 | Source `AGENTS.md`; planning repository `AGENTS.md`; project `AGENTS.md`; this prompt; `arc06-uat/slice01-local-plugin-onboarding/{slice-plan.md,ledger.md}` | Required-full; local policy, current assignment, all nine acceptance rows. |
| 2 | Project `project-plan.md` current Arc06 authorization paragraph, Requirements and proposed definition of done, Design agenda, Arc roadmap; `arc06-uat/arc-plan.md` | Required-section for named project sections, required-full arc. Historical checkpoints remain provenance; current authority governs. |
| 3 | `collaboration-framework/SKILL.md` and its required posture/role/Autonomous/PM routes | Required-full entrypoint, follow its applicable required routes. Load methodology roles/shared invariants, Two-Contributor, Autonomous Mode, workflow transitions; PM README, canonical layout, planning top-down iteration/intake; ledger discipline and independent verification. This changes neither scope nor evidence floor. |
| 4 | `collaboration-framework/knowledge/engineering-methods/guides/07-implementation-prompt-authoring.md` | Required-section: Required reading and CC intake, review readiness, corrective iterations; execute complete intake/readback before edits. |
| 5 | `rust-guidelines/SKILL.md`, `guides/11-anti-patterns.md` | Required-full, anti-patterns before Rust design/edits. Current skill prose has stale pattern cross-references: cite actual chapter text/IDs. |
| 6 | Rust `03-error-handling.md` EH-01–04, EH-12, EH-28; `05-type-design.md` TD-02–06; `14-cli-tools/README.md` and `02-argument-parsing.md` CLI-05/06/09/10/11 | Required-section complete named patterns plus definitions; required-full CLI README. Typed selection/result/commit state, Clap integration and actual process proof. |
| 7 | Source `skills/lykn/SKILL.md`, `docs/guides/09-anti-patterns.md`, `docs/philosophy.md` | Required-full wayfinder/anti-patterns/philosophy. Conditional required-full `docs/guides/01-core-idioms.md` before any new fixture program; `16-testing.md` before new Lykn DSL tests; `03-error-handling.md` before a custom-error Lykn fixture. Record each trigger. No generated-JS authoring. |
| 8 | Source `docs/guides/15-lykn-cli.md` ID-00 plugin-create, ID-04f–j; `examples/plugins/README.md`; `testing/SKILL.md` and guides01/03 | Required-section CLI sections, required-full other three. Preserve manual adapters and public CLI user surface; actual native gates. |
| 9 | Source symbols in reconnaissance/recipe below and relevant existing tests | Required-section: complete named functions/types and necessary callers, not every historical test. Inspect selected existing integration harnesses before reuse. |

No structured dataset inspection is assigned. Source query coverage must be
separate from prose-read receipts: enumerate actual core parser names/aliases
with existing `core_command_names`; enumerate provider workspace members and
all advertised plugin packages/entrypoints, not a first-match sample. Record
commands, population, exclusions and errors. Root observed Deno2.9.6 macOS ARM,
Rust1.97; verify consequential runtime/build facts. Current full gate is native
`make check`; supported Linux evidence remains a separate real witness.

Before edits, create the concise intake/readback in this slice's
`artifacts/cc-execution.md` (only serial ownership of this one supporting record
is delegated to CC). Its need is reproducible assignment/intake/check evidence.
Record exact loaded extents/revisions and recovered gaps, conditional guide
triggers, queries separately, then connect consequential source-cited obligations
to your implementation and observable checks. Surface contradictions before
affected edits; otherwise proceed under existing authority. A coherent receipt
does not itself establish acceptance. Preserve failures and actual denominators.
CDC alone edits canonical planning/close/verification records.

## Source reconnaissance and binding decisions

At08, `main.rs::PluginCommands`307–349 has create/list/prepare/link/unlink;
`dispatch` receives the actual reserved-name set. `plugins.rs::CommandName::parse`
18–31 validates `[a-z][a-z0-9-]*`; discovery165–304 isolates malformed entries,
disables duplicate claims and actual core names. `parse_entry`306–491 validates
registration/provider fields; `normalized_runtime_args`537–547 uses Clap and
the existing `RunRuntime`101–146 serializer. Reuse these owners, not copied
name/flag policy or hardcoded reserved names.

`config.rs::PluginMetadata`74–85 is strict v1 `{version,entrypoints,assets}`.
`dist.rs::workspace_packages`500–547 validates identity/output collisions;
`validate_plugin`354–477 validates source exports/assets; public
`plugin_source_entrypoint`553–610 validates live source selection without build.
`build_project`1452–1490 compiles/copies declared assets but has no source
freshness manifest. Extend this admission owner with narrow typed static
inspection/output-validation APIs; do not copy weaker validators into onboarding.

`add.rs::upsert_imports` mutates imports first and `splice_imports` selects the
first textual key; neither is safe for this transaction. `plugins/local.rs`
493–513 reads regular files; its716–806 atomic replacement and committed-sync
tests are useful patterns. Current `plugins.rs::launch_lykn_project`672–806
ALWAYS executes host `build`, so directly generating its legacy form violates
this slice's author-build/unbuilt-failure oracle. CDC/root resolved that gap
before issue as follows.

**Binding public contract**

1. `lykn plugin add SOURCE [--package PACKAGE] [--entrypoint EXPORT] [--as NAME]
   [--dry-run] [--runtime-arg=ARG ...]`. SOURCE is native `PathBuf`, resolved
   from original invocation cwd; consumer root uses normal discovery. Require
   existing separate provider project root; no self-reference. `jsr:`/`npm:`
   report unsupported route without edits in S01. Select one eligible descriptor
   package by exact scoped identity; infer only when sole. Select one advertised
   entrypoint; infer only when sole. Ambiguity errors list sorted available
   choices. Default NAME is the validated package basename, never checkout dir.
   Explicit invalid/core/alias/occupied NAME fails unchanged, no suffix/overwrite.
   Static summary fallback is `Run NAME plugin` (single-line validated).
2. Generate `kind:"lykn-project"`, root-relative provider path when representable,
   exact package/export and `buildPolicy:"existing"`. Optional buildPolicy
   accepts exactly `"existing"`; omission preserves existing auto-build. Reject
   wrong types/unknown values. Catalogue remains version1; this is a documented
   provider grammar extension. Old hosts reject unknown provider field for this
   entry rather than silently auto-build; unrelated entries remain usable as
   their existing isolation permits. Source package metadata/descriptor v1 and
   context/lock versions stay unchanged.
3. Add/preview never builds, imports/evaluates or runs provider code. It may add
   unbuilt admitted source, explicitly reporting author `lykn build` requirement.
   For existing policy invocation, statically re-admit source descriptor/export,
   require selected built program and all declared built assets as regular files
   canonically confined within expected `target/lykn/build/SHORT` (also inside
   canonical provider root). Reject missing/retargeted source, escaped output or
   asset and changed built-versus-source asset bytes before spawn. Do not spawn
   host build in this mode. Preserve legacy build-on-invoke, stale-build failure,
   package overrides and manual registrations. Current output has no source
   freshness proof: document author responsibility to rebuild after source edits;
   do not invent freshness hashing or imply unseen JS source agreement.
4. Default runtime args are deterministic: `--no-prompt`,
   `--allow-env=LYKN,LYKN_PLUGIN_CONTEXT`, then exact built asset file read grants
   in declared order (deduplicate identical resources). No ambient net/write/run/
   all-env/read-directory grant. Persist consumer-root-relative grants where
   representable. Reject unrepresentable UTF-8/comma-containing generated paths
   with actionable known-limitation error, never widen them. No asset grant when
   assets empty. All derived capabilities appear in preview.
5. Repeated runtime-arg explicitly EXTENDS minimal policy (unlike link replacement).
   Normalize through existing validator, then accept only nonempty scoped
   `--allow-read=PATH`, `--allow-write=PATH`, `--allow-env=NAME`,
   `--allow-net=HOST[:PORT]`. Reject wildcard/all/bare scopes, unsupported runtime
   options, run/FFI/sys/import/config/script flags; no `--allow-all`. Keep
   consumer ownership and display each choice. Do not infer extras from source.
   Environment names and network resources must be explicit; reject empty list
   elements and wildcard resources. Paths remain explicit consumer paths;
   do not silently expand to parents. No terminal prompt or yes/force grant.
6. Validate complete consumer JSON including recursive duplicate keys before
   planning any edit. Root/lykn/plugins/imports/commands shape errors fail unchanged;
   existing invalid registration diagnostics must be surfaced rather than silently
   repaired. Preserve unrelated values and existing registrations/imports. No
   local tool lock/pin/override state changes. Identical desired entry is a
   byte-preserving no-op; different entry/policy under same claimed name is a
   conflict even when current catalogue disables that entry. Dry-run prints
   selected provider/package/export/name, derived/explicit grants, affected file
   and before/after manifest change, and performs zero filesystem/cache writes.
7. Snapshot original regular manifest bytes once; reject symlink/nonregular/
   readonly destination, absent consumer and unsupported namespace rather than
   following or replacing them. Build full validated proposed JSON in memory.
   Preserve order/indentation where practical; explicitly disclose formatting
   changes in preview. Compare snapshot immediately before rename, including
   post-temp-write recheck; detected changed snapshot aborts unchanged from the
   competing writer's current bytes. Same-directory create_new temporary regular
   file, write+sync, atomic rename, parent sync, owned-temp cleanup. Pre-rename
   errors preserve original; post-rename durability error reports COMMITTED
   accurately. Do not promise exclusion of an adversarial write in the final
   compare-to-rename window or cross-file crash atomicity. All file handles/guards
   drop before dispatch's process exit.

## Concrete implementation recipe (recommended private shape)

These sketches specify shape and sequencing; they are not compiled drop-in code.
Private helper names and splitting within the permitted modules are local
discretion; observable policy above is binding. Explain alternatives on return;
changing public policy/acceptance needs prior CDC disposition.

1. Add `PluginCommands::Add` in `main.rs` and delegate from dispatch to
   `plugins::onboarding` (new private module wired in plugins.rs), passing
   discovery/cwd/reserved and typed options. Keep parsing/diagnostics in current
   CLI conventions (usage/config rejection2, operational I/O1, success/no-op0).
   Carry native paths until explicit JSON boundary; never lossy-convert them.
2. Add narrow public dist admission API(s) using existing workspace_packages,
   validate_plugin/live_js_outputs to return typed candidate identity, short
   name, advertised keys, selected output and declared asset relative paths.
   Read source only, no compile or stage; validate the whole workspace identity.
   Reuse the selected admission record for derived policy and existing-build
   validation. New public library APIs use DistError/typed errors and rustdoc.
   Keep output assets checks stricter than verify_plugin_outputs's is_file-only
   behavior: canonical confinement and source asset byte agreement are required.
3. Add `BuildPolicy` enum/default to local provider parsing; route existing
   policy to static dist output validation and skip build branch. Omitted policy
   follows the unchanged legacy path. Distinct SourceAdmission concerns remain
   separate from build policy (overrides still use their established semantics).
   Do not force a policy change onto existing hand registrations/overrides.
4. Keep `ManifestSnapshot { path, original_bytes, parsed }`,
   `LocalSelection { provider_root, package, entrypoint, ... }`,
   `InstallPlan { snapshot, proposed_bytes, registration, ... }`, and
   `CommitOutcome`/typed precommit-versus-committed error state. Inspect→select→
   plan→preview/noop or commit. The editor must be reusable by S02 but performs
   only the S01 transaction now. No generic new package-manager framework.
   A recursive Serde visitor can reject duplicate map keys before conversion;
   use existing serde/indexmap/tempfile dependencies. To preserve insertion order
   with serde_json::Value, enabling its existing `preserve_order` feature is an
   allowed dependency-feature change (not a new library); validate Cargo.lock
   impact. Alternatively use an ordered JSON node with correct serialization.
   Do not textual-search for root imports/plugins. Prove nested/string decoys.
5. For writer failure tests, inject narrow private fs/parent-sync boundaries as
   the existing local atomic tests do, or test the actual private commit routine
   inline with a precommit callback. Do not add public test-only API or environment
   backdoor. Test owned temp collision/symlink/rename failure and postcommit sync.
   RAII cleans only owned temporary paths; unknown existing paths stay untouched.
6. Add a focused `crates/lykn-cli/tests/plugins_add.rs` public-process harness.
   Reuse the copied-actual-binary/outside-checkout structure from plugin_create.rs;
   generated child happy path uses only public create/test/build/dist, consumer
   new/add/list/root invoke. Existing fixture code may support malicious/denial
   cases; author any new programs in surface Lykn. Extend inline discovery/parser
   tests for schema/build-policy and core collision controls.
7. Update source `docs/guides/15-lykn-cli.md` with plugin-add local happy path,
   selectors/preview/explicit policy, generated entry and old-host behavior;
   preserve the manual JSON adapter reference and historical auto-build explanation.
   Update `examples/plugins/README.md` with an actual generated local provider/
   separate consumer recipe; legacy local-provider lacks plugin metadata, so
   do not claim it can be discovered without a deliberate metadata update.
   Scope permits a minimal such example metadata addition if needed; explain it.
   Do not add S03 defaults, JSR support or book prose in S01.

## Applied engineering guidance

| Read guidance | Applied decision and proof |
|---|---|
| Rust AP-09/AP-25 AVOID; EH-01 MUST; EH-04 MUST; EH-12 SHOULD | Filesystem/config failure is Result with path and phase context; typed library errors, no user-input panic. Tests distinguish precommit failure from COMMITTED durability failure. |
| Rust TD-02/03 SHOULD, TD-05 MUST, TD-06 SHOULD; AP-29 AVOID | PathBuf and validated CommandName; private snapshot/plan/build-policy state. No stringly bool policy or shared mutable config. Invalid policy tests reject unsupported values. |
| Rust EH-28 CONSIDER; AP-32 MUST/AP-33 AVOID | Owned temp RAII and explicit committed outcome; cleanup cannot erase another owner's collision. Native injected failure tests cover lifecycle. |
| Rust CLI-05/06 MUST, CLI-09/10/11 SHOULD | Extend Clap enum with native source path and repeated equals runtime option, reuse current validator/reserved command enumeration. Parser collision/argv tests use actual CLI. |
| Lykn philosophy principles1–3; guide09 ID-38/39/47 and wayfinder | Public user operations remain lykn; generated output stays ignored; new fixture code is typed surface syntax, compiler-validated, no JS helper substitute. |
| Testing guides01/03, PM/prompt intake | Real generated provider/consumer execution plus negative controls, full native gate and actual population receipts; no parser-only acceptance or old Linux claim. |

## Test oracles and gates

All nine ledger rows stay proposed-done until CDC review; map exact test names
and process receipts to them in the return.

| Rows | Setup/action and expected observation; rejected implementation |
|---|---|
| 01/02/07/08 | Actual copied binary creates `greeter`, runs generated tests/build/dist in its cwd, new consumer/add/list/help/invoke. Expect distinctive `greeter:` greeting, built asset access, inspect five-field context consumer root/original nested cwd/actual binary, exact argv incl spaces/Unicode, child17 control. No hand registration on happy path; no first-match private-cache substitution. |
| 02/07 | Add before provider build succeeds with truthful build-first notice. Invocation fails without executing top-level marker or building. Author build then invocation succeeds. Delete authored export/declared asset or built output/asset, retarget path/symlink outside root, change built asset bytes: invocation rejects before spawn. Source text edits are explicitly outside freshness proof; docs tell author to rebuild. |
| 02/03 | Zero/two eligible packages, zero/two advertised exports; explicit exact selectors succeed, omissions list choices. Wrong/no descriptor, unsupported v1 metadata version, duplicate entrypoint, wrong path/self-reference fail unchanged. Provider top-level harmless marker absent after add/dry-run. Enumerate actual core names+aliases and occupied valid/disabled claims; no silent rename. Preserve manual executable/project/package discovery/dispatch. |
| 04/05 | Byte assertions for dry-run/repeat/conflict, missing namespace/commands/imports, nested `imports`/`plugins` and strings containing key decoys, recursive duplicate keys, malformed root/schema and preexisting registrations. Unrelated semantic values/order/indent survive as promised. Before commit callback changes manifest: do not overwrite competing bytes. Readonly/symlink/nonregular destination, temp collision/symlink, failed write/rename leave original; injected parent sync after rename reports COMMITTED and new valid config remains. |
| 06/07 | Default flags grant only exact declared asset files and two context env names. Actual undeclared read/env/write/net denied without prompt; one explicit bounded env/path grant succeeds and appears in preview. Broad/bare/wildcard/run/config injection rejected unchanged. Space/Unicode paths succeed; comma generated path diagnosed without broad grant. Broken consumer build never invoked by add or plugin. |
| 03/07/08 | buildPolicy missing retains existing auto-build success/failure/stale-output behavior. New existing policy parses, bad values fail. Older baseline parser rejects new field and keeps unrelated valid entries available (baseline source contract/unit control or actual baseline binary if available; do not label new-host tests as old-host execution). Link/unlink regression tests remain passing. |
| 08/09 | Focused native unit/process tests, applicable existing plugins tests and unchanged `make check` at candidate, citations at committed HEAD. Retain exact pass/fail/skip/exclusion counts and warnings. Current Mac receipt is actual; required Linux receipt stays blocked until current external authority. CDC independently repeats public workflow and reviews all rows/close/retro. |

From task source run `make help`, focused `cargo test -p lykn-cli --test
plugins_add` and affected existing plugin/native tests; then full `make check`
once candidate is stable. Do not double-run docs separately after make check.
Current Make check already includes build-release, lint, Rust, JS/Lykn and docs;
keep its gate unchanged. `make check-cited-paths` resolves committed HEAD; run
after named-path source commit if affected source links need current receipt.
No native test command or zero-selected population substitutes for real CLI
installation. Platform gates may be retained open without fabricating parity.

## Commit and return

Permitted files: relevant `crates/lykn-cli/src/{main.rs,plugins.rs,dist.rs}`,
new private onboarding/editor module(s) under `src/plugins/`, relevant existing
local/package integration points only as strictly needed, `Cargo.toml`/Cargo.lock
only for justified existing serde feature, focused existing/new tests and Lykn
fixtures under `crates/lykn-cli/tests/`, `docs/guides/15-lykn-cli.md`, maintained
local `examples/plugins/` guidance/metadata, and the one delegated evidence file.
Record exact changed paths; preserve unknown local edits. No broad format churn,
compiler redesign, generic SDK, registry feature, book change or new dependency.
If shape needs broader changes or the source assumptions fail, report concrete
finding to CDC before affected coding. No investigation renewal is assigned.

Commit source with exact named file lists and `git commit --only`; never blanket
stage. Include contiguous trailers:

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

For planning evidence transport, tell CDC when `artifacts/cc-execution.md` is
stable; CDC commits it serially. Return exact prompt, source commit/status,
changed paths, per-row proposed disposition/evidence, intake/readback/extents,
commands/exits/denominators/warnings/failed and blocked checks, self-review,
deviations, bubble-up findings and explicit lease return. Do not sign independent
acceptance or silently mark a missing platform witness done.

## CDC author readiness

CDC loaded complete required governing project/arc/all four child plans/ledgers,
framework entrypoint/posture/methodology/PM/readiness guide, full Rust anti-patterns
1–2188, relevant actual EH/TD/CLI patterns, source Lykn wayfinder1–868/full09
1–1117/philosophy/local CLI guidance and actual source seams named above.
Initial large tool outputs were truncated; omitted ranges were recovered before
this prompt. Exact read coverage/contract implications are recorded in the S01
plan. Source/task status was clean08. No structured dataset read is claimed.

Six readiness checks pass: actual parser/admission/transaction seams inspected;
consequential public/source-build/grant/commit policies resolved; applied guide
decisions above; file-level ordered recipe and ownership viable; process/byte/
failure/old-behavior controls discriminate rejected shortcuts; self-contained
current scope with bounded shared readings and recovery/intake contract. S02–S04
remain future work. This is author self-review, not implementation acceptance.
