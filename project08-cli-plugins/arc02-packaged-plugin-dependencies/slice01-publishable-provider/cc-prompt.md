# CC initial implementation — Project08 Arc02 S01

Execute `slice01-publishable-provider`, not an investigation-only return.
Current assignment is this `cc-prompt.md`; no predecessor, correction0/5.
Operator explicitly authorized whole Arc02 Autonomous Mode with same requested
CDC OpenAI gpt-6.1-sol/high and CC gpt-6-luna/high. You are existing
`/root/cdc_arc01/cc_arc01`; return to CDC `/root/cdc_arc01`. No substitution.
Plans/first slice were prepared before this dispatch. Do not start S02/Arc03.

## Source, ownership and protected scope

Source `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, dedicated
**codex/cli-plugins-packages**, exact accepted baseline
**dacb3a7968c367995a6ed15f0cfff75694019cb8**. Planning is sibling
`.worktrees/planning`, currently contains this issued open set. Revalidate
branch/HEAD/status/worktree list before writing; preserve unexpected changes.
Arc01 branch remains dacb; release/0.6.x stays82f1b65b. No new worktree or
source propagation. During this assignment you are sole source/index writer;
CDC is sole planning writer until an explicit serial evidence handoff.

All authored helper/research/orchestration/validator/evidence/JSON/command-
construction logic MUST be Lykn. Native Rust product and integration harness
remain Rust; process programs .lykn. No Python execution exception, authored
handwritten JS/Node/Ruby/shell helper logic, HOME repurposing, arbitrary cleanup,
implicit -A, broader permission, force/skip/noverify or dirty-tree bypass.
Native direct CLI/simple lifecycle is allowed. Generated output belongs in owned
ignored target paths, never tracked source/planning. Preserve raw failures.

No push/CI, package creation/publication, PR, merge, release, VM, other branch
mutation or subsequent slice. @lykn/plugin-fixture@0.1.0/Apache-2.0 is explicitly
selected for LOCAL preparation only; actual public upload requires separate
exact payload approval. No credentials or package rights inferred.

## Required reading — before dependent edits

Load complete extents, recover truncated output in bounded ranges, and record
actual coverage/source state plus a concise source-cited contract readback in
owned ignored `target/lykn/arc02-s01/intake.md`, later included in the normal
execution notes. File lists/hashes/another context's reads are not your intake.
After coherent intake proceed autonomously; it is not a new approval gate.

Required-full:

1. Repository AGENTS.md in this source; planning project08-cli-plugins/AGENTS.md;
   this prompt, sibling slice-plan.md and ledger.md.
2. Source skills/lykn/SKILL.md wayfinder, then **full docs/guides/09-anti-patterns.md
   FIRST among Lykn domain guides**; source docs/philosophy.md. Arc01's late
   remedial read does not count as your upfront Arc02 read.
3. Installed rust-guidelines entrypoint and routed anti-patterns (always first),
   applicable core/error handling; installed testing entrypoint + validation
   gates. Resolve installed paths through session catalog; no personal path is
   part of this portable assignment. Retain required unchanged prior reads only
   if actual content remains available; disclose missing extents.

Required-section:

- Planning current project-plan “Authorization and current status” current
  Arc02 block only; project ledger current lead/P08-A02; arc-plan full authority,
  roadmap, verification and external identity sections; shared package-contract
  “Publisher descriptor and staged payload — S01 binding” in full. Later
  contract sections constrain future compatibility, not work to implement now.
- Source guides:00 Bindings/Functions/Modules/Control Flow/Expressions;
  01 IDs01,05,07–09,19–20,28;02 IDs06–10;10 IDs03–10,14–17,22–26;
  15 IDs04d/e; full12-deno/12-01-runtime-basics.md and14-no-node-boundary.md.
  These cover new pure helper/CLI module authoring, exports/layout/permissions
  and publishing. For a new guideline dependency load it before affected work.
- Actual config.rs types/readers/LyknMetadata serialization tests; dist.rs
  complete production functions and relevant setup/positive/negative tests;
  main.rs publish target selection/clean-tree gate/export validation/cmd_publish;
  accepted plugins_project.rs Harness lifecycle/preservation pattern. Inspect
  source before changing it; do not copy its unrelated old system-env patterns.
- Installed engineering-methods implementation-prompt-authoring “Required
  reading and CC intake”; repository Makefile check/check-deps/citation routes.

Conditional: if authoring Lykn test DSL files, load full guide16 + relevant
03-error-handling before doing so; none is currently planned (Rust harness/
executable probes are distinct). If producing handwritten JS harness/code,
stop: not authorized. If a new source/dependency/API choice is needed outside
the allowlist, return the concrete issue before edits. Historical Arc01 prompts
and old failed gates are reference-only; new source does not consume their
unintegrated work or repeat their known environment failure deliberately.

Readback must connect publisher schema, real public-key versus file mapping,
assets/source-only output, identities/import ownership, named failures, local-
only publication boundary, exact gates and at least one plausible wrong
implementation rejected by each main test. Don't merely recite headings.

## Binding outcome and implementation recipe

Implement all S01-01–09 per slice-plan and shared publisher contract. Add typed
optional `lykn.plugin` version1/entrypoints/assets to config; only runtime/tooling
providers, strict metadata, no permission/build hooks. Generate staged reserved
lykn-plugin.json from the single package identity/version/normalized export map.
Keep public keys unchanged while .lykn/.lyk targets become real .js. Copy declared
safe regular assets to both build and dist. Select live source/output inventory;
deleted source/stale builds cannot supply a falsely successful export.

Recommended order:

1. Extend config.rs serde types/defaults/serialization and path-scoped dist
   validation. Existing readers/kinds/macroEntry/emitDts remain compatible;
   update explicit metadata test constructors. Use named Result failures for
   recoverable malformed/missing inputs, no new panic/process exit in helpers.
2. Build an actual workspace package identity/version/public-export table in
   dist.rs; reject ambiguous duplicate identities/short output names and unsafe
   path components. Resolve generic workspace aliases using actual identities,
   including named export key unlike filename. Generate JSR-resolvable staged
   import metadata from RAW owning configs, package precedence; never local
   overlay/source/build paths. Preserve external jsr/npm and @lykn regressions.
3. Share export/descriptor/asset validation between build/stage. Preserve own
   relative module graph and asset bytes; no generated .lykn in runtime/tooling
   payload. Preserve lykn metadata in deno.json. Macro behavior/npm core output
   remains regression-tested; no npm plugin parity claim or opportunistic rewrite.
4. Deliver the tracked provider example and native process harness. Actual
   `.` library and `./cli` program differ; CLI imports a named pure helper and
   reads a distinctive template via `new URL(..., import:meta:url)`. CDC verified
   that module URL expression compiles/runs on baseline using an ignored one-line
   author-readiness probe; no drop-in implementation is supplied. Normal user
   docs use Lykn wrappers only. Contributor internal staged-JS verification may
   invoke Deno with scoped grants, no implicit -A. Inspect emitted graph too.
5. Exercise exact schema/asset/export/identity/config failure controls, source
   deletion/no-stale control and real wrapper dry-run; update docs/examples.
   Keep normal @lykn/macro/npm/local-plugin examples useful. Candidate commit
   precedes citation/full gate when new linked source files require committedHEAD.

Local discretion: private helper names and organization preserving this public
contract. Do not invent another schema, permission policy, atomicity promise or
scope. Whole-workspace dist rollback is not newly promised; an error is not
publishable success, and only complete package payloads get completion stamps.
No consumer package adapter, prepare command or override implementation yet.

## Required observable checks

See slice-plan “Meaningful checks and contrary behaviors” and ledger for exact
mapping. Require real CLI build/source-run/dist plus scoped staged CLI asset
execution and distinctive helper marker, exact descriptor/map/asset bytes,
non-@lykn/misleading-alias/named-key public graph, overlay poison exclusion,
default library distinct, live/deleted source controls, same-predicate valid/
invalid metadata/kind/asset/export cases and existing @lykn/npm/macro controls.
Do not count a substring/name/presence check as actual execution/asset proof.

Run actual wrapper `lykn publish --jsr --dry-run` in a clean owned fixture,
without allow-dirty/no-build/new bypass. Preserve exact output/status. It proves
validation, not publication/rights/registry consumption. If a real prerequisite
blocks it, report the exact gap; don't synthesize a public success.

Focused: cargo test --locked --offline -p lykn-cli --lib; cargo test --locked
--offline -p lykn-cli --test plugins_package_dist. Then unchanged make check
once with original log at target/lykn/arc02-s01/make-check.log, narrow approved
network route from outset for existing isolated astring cache. Ordinary
NO_COLOR=1 may control output. No duplicate docs/full gate solely for capture.
After scoped candidate commit run make check-cited-paths, retain actual
documents/census counts. Record every meaningful failed attempt/exit/warning,
unrun population and exact successful counts; docs15nonselected blocks and
conditional absent Mycelium body remain distinct from selected native passes.

## Allowed writes, commits and return

Source allowlist: config.rs and dist.rs under crates/lykn-cli/src;
crates/lykn-cli/tests/plugins_package_dist.rs; examples/plugins/package-provider/
{project.json,.gitignore,LICENSE,README.md,packages/plugin-fixture/deno.json,
packages/plugin-fixture/mod.lykn,packages/plugin-fixture/cli.lykn,
packages/plugin-fixture/helper.lykn,packages/plugin-fixture/templates/greeting.txt};
root README.md, examples/plugins/README.md, docs/guides/15-lykn-cli.md and
skills/lykn/SKILL.md. No Cargo/lock dependency edits, tracked generated files or
source AGENTS changes. Use real full Apache-2.0 license for the selected fixture.

Before commit inspect source diff/status and explicitly enumerate actual changed
paths. `git commit --only` with those paths; static message file with REAL LF
newlines and contiguous trailers:

Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>

Verify actual message/trailers and clean task status. Do not blanket stage or
rewrite history. Request serial planning ownership before writing return files;
CDC may plan S02 while you test, so do not mutate planning independently.
Permitted handoff files only: sibling artifacts/execution-notes.md,
closing-report.md, ledger.md and slice-plan.md. Use existing artifacts home;
no extra reporting tree. Record intake/readback, actual source/API decisions,
files, commands/counts/exits/warnings/failures/log paths, assigned-row walk,
source/plan commit IDs and current prompt. All rows remain open/proposed-done
until CDC independently reproduces; no self-acceptance. Return both source/index
and handed-off planning ownership. Continue authorized implementation through
candidate/evidence, not only preflight. Escalate concrete reserved issues.
