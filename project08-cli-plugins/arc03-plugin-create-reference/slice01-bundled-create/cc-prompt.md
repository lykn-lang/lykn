# CC implementation assignment — Arc03 S01 bundled create

Issued2026-12-10 Chicago (prepared December9); initial pass, correction count0/5. Read this exact
file from disk and match slice-plan Assignment history before acting. Requested
OpenAI CC gpt-6-luna/high, no substitution; CDC/reviewer gpt-6.1-sol/high.
Operator authorized whole Arc03 in continuing Autonomous Mode; this assignment
implements only S01. Return to CDC `/root/cdc_arc01`, not to Operator for routine
permission. Challenge source-grounded contradictions before dependent edits.

## Identity and lease

Source `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, dedicated
`codex/cli-plugins-scaffolder`, clean expected HEAD
6884d0a65aa9f72877a3fb3047ac13cad48f7542. It consumes accepted Arc02 and the
newly authorized local release integration; release ref6884 is preserved.
Planning `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, project
project08-cli-plugins; authority/setup1b2ca78b. Revalidate actual branch/HEAD/status
and current assignment. At explicit dispatch CC owns source/index exclusively;
CDC owns planning/index. Do not edit planning until a serial bounded evidence
lease is separately granted. No runtime/source writers in parallel. No remote
push/job/publication/PR/merge/release or Arc04; prior CI allowances expired.

## Mandatory authored-tooling policy

All authored research, helper, probe, orchestration, validator, evidence,
JSON-processing and command-construction programs MUST be Lykn. Native Rust
product and integration harness stay Rust; process fixtures are `.lykn`.
NO Python execution, including help/version queries. No authored handwritten
JavaScript/Node/Ruby/shell helper logic or jq processing programs. Direct native
CLI and simple process lifecycle commands are allowed. Generated JS/output
belongs to owned ignored target paths; the shipped native adapter may create
its explicitly owned ephemeral runtime resource directory as specified in the
arc. Do not repurpose HOME/system variables, mask executables, run unrelated
environment/version probes, overwrite unknown outputs, add -A/force/noverify/
skip/allow-dirty or weaken gates. Existing normal wrapper implementation flags
remain as owning source; do not broaden permissions. Repeat this policy in
every future iteration. This is not an allegation of present prohibited use.

## Required reading, in order, before dependent edits

Use installed skill discovery/catalog for component paths; do not assume a
personal-machine path in this packet. Recover all truncated text in bounded
contiguous reads; filenames/headings/hash/summary are not loaded content.

1. **Required-full:** source AGENTS.md; source skills/lykn/SKILL.md wayfinder
   first (read routing1–180), then **full docs/guides/09-anti-patterns.md FIRST
   before other routed Lykn guides**, then remaining SKILL181–868 and full
   docs/philosophy.md. No prior-arc read receipt discharges new executing-context
   intake when content is unavailable. Source state6884.
2. **Required-full:** this prompt, this slice's slice-plan.md and ledger.md,
   parent arc-plan.md/ledger.md, project AGENTS.md, shared
   artifacts/plugin-contract.md and research/canonical-examples.md. Their
   historical checkpoints remain history; current Arc03 bindings govern.
   **Required-section:** project-plan Authorization/current status current
   Arc03 entry and arc roadmap; project ledger P08-12/13/A03.
3. **Required-section, source6884 actual guide text:**00 Syntax Fundamentals,
   Bindings & Mutation, Functions through typed parameters1–340, Modules and
   Control Flow811–1055;01 ID01–05/12–14/25–29;02 ID01–03/06–10;
   03 ID01–04/08–15/23–24;06 ID01–02a1–160;07 ID10–12/18;
   10 ID01–04/08–17;14 intro/ID01–14;15 ID00/01/04h–j/04b–d.
   **Required-full:**12-deno/12-01-runtime-basics.md and16-testing.md.
   Conditional async/error route is triggered NOW for generator/CLI/assets,
   so03/07 above load before edits. No late-receipt substitution. No custom
   structured type/class/generator/i18n engine is planned; if implementation
   introduces one, load its actual applicable wayfinder route first and record.
4. **Required-full installed:** collaboration-framework SKILL, project-management
   SKILL plus guides/README FIRST. **Required-section:** methodology roles and
   Autonomous Mode, PM01/02/03 current slice/handoff obligations; engineering-
   methods guide07 implementation-prompt-authoring; agent-coordination contributor
   packets/integration; work-verification ledger/independent review; testing01/03.
   Apply applicable component/domain skill entrypoints. Installed Rust SKILL and
   relevant actual guides: anti-patterns AP09/25/33/34 first, core idioms naming/
   ownership/resource/error sections, error-handling EH01–04, CLI README then
   argument parsing CLI05/06/10/11 and error/exit CLI16–20/55. Load full named
   sections rather than trusting the SKILL's sometimes-drifting pattern summary.
5. **Required source inspection:** crates/lykn-cli/src/{main.rs,plugins.rs,
   compile.rs}, plugins/registry.rs embedded fetch bootstrap, dist.rs
   plugin validators/assets/build/stage/write_dist_project_json; Cargo.toml/lock;
   tests/scaffold_runway.rs and existing plugin process tests. Read actual
   symbols named in slice recipe and enough callers/error/wait context. Existing
   run test patterns that repurpose HOME or author JS are not approved patterns.
   **Reference-only:** completed Arc01/Arc02 close/gate history beyond concrete
   accepted input/limits in current arc; no broad historical re-audit.

Record actual loaded extents/conditional applicability plus concise source-cited
contract readback in owned target/lykn/arc03-s01/execution-notes.md before edits.
At serial evidence return preserve this concise intake in slice artifacts/
execution-notes.md. Include the easily missed distinctions: create cold vs DSL
dependency acquisition, root imports vs per-package metadata, shared process
boundary, no destination ownership on failed mkdir, and staged witness S02.
State unavailable/truncated items and repair them before affected work. A
complete coherent intake permits implementation under existing authority.

## Implementation spine (binding recipe in slice-plan)

Deliver the whole S01 usable increment: `lykn plugin create NAME [--path DIR]`
works from a copied installed binary in empty cwd/fresh cache, creating only a
source project with ordinary library/CLI/asset/DSL tests and wrapper guidance.

1. Extend main PluginCommands/Create and delegate to private plugins/scaffold.rs.
   Prepare the actual caller-relative parent as absolute, and preserve original
   cwd/context. Existing help/list remains metadata-only; reserve plugin.
2. Author one ordinary provider in crates/lykn-cli/bundled/plugin-create with
   project.json, packages/plugin-create/{deno.json,mod.lykn,cli.lykn,templates},
   README/LICENSE. Pure typed render/validate API, guarded async CLI with
   terminal try/catch, fixed manifest/one literal marker replacement. No macro
   imports in runtime modules. Embed these same modules/templates in Rust and
   compile with strict native compile_source into fresh owned tempfile resources.
   Promote already-locked tempfile3 to production; no self-install/source lookup/
   user-writable helper cache/build-script cycle. Keep TempDir live through
   shared launch wait, return before main process::exit. Rust owns resource and
   adapter mechanics; Lykn owns generation behavior.
3. Reuse plugins::launch/PluginContext/current_exe/env/wait by preparing private
   executable provider data or an equally small shared-boundary refactor. Fixed
   context.command=plugin, projectRoot discoveredroot-or-cwd, invocationCwd
   originalcwd; execute from projectRoot. Deno receives actual argv and inherited
   streams, explicit no-config/no-lock/no-prompt, read freshresources, write
   exactdestination, env LYKN/LYKN_PLUGIN_CONTEXT only. No net/run/broadgrant.
   Double literal commas in derived permission paths for Deno2's permission-list
   grammar and test comma/space/Unicode parents. Fresh empty-cache creation
   requires no registry objects/fetch; Deno local code/analysis cache writes are
   permitted and recorded honestly, not suppressed to force byte immutability.
4. Render/validate all fixed outputs before destination acquisition. Nonrecursive
   mkdir refuses any existing path. createNew writes never truncate. Name/parent/
   collision failures preserve existing bytes; after successful acquisition an
   I/O failure retains partial new destination with clear diagnostic/nonzero.
   No automatic deletion/rollback, Git init, CLI copy, overlay, fetch or test.
5. Generate arc's exact child shape, @your-scope/NAME0.1.0 authorable placeholder,
   public . and ./cli, tooling descriptor+greeting asset. Pure greet library;
   test-command/inspect/help CLI, exact outputs/status, native args preserved.
   Root self aliases and pinned testing0.5.2 imports; real DSL tests. Native
   emitter and owned Deno graph are real prerequisites, not a dependency-free
   testing promise. Generated README marks placeholder/no publication, explicit
   asset/env capabilities and partial-output behavior.
6. Meaningful real process tests, minimum guide15/reference docs and packaging
   inclusion check. Follow slice verification oracles for full details. Preserve
   `lykn new` and all accepted host/package contracts. Do not implement S02's
   permanent relocated-consumer integration yet or publish generated packages.

Private names/test grouping/fixed manifest layout are local discretion. A change
to public syntax/grants/bootstrap/failure or acceptance is not local discretion.
No new SDK, ABI, VM, npm parity, generic dist repair or unrelated async-guide debt.

## Allowed source paths

- crates/lykn-cli/src/main.rs
- crates/lykn-cli/src/plugins.rs
- crates/lykn-cli/src/plugins/scaffold.rs (new private module)
- crates/lykn-cli/bundled/plugin-create/ (new canonical ordinary reference)
- crates/lykn-cli/tests/plugin_create.rs (new native process harness)
- crates/lykn-cli/Cargo.toml and Cargo.lock (only tempfile dependency edge)
- docs/guides/15-lykn-cli.md

No other tracked mutation without CDC disposition. Use ignored
target/lykn/arc03-s01/ for generated outputs/logs. Unknown-owned output survives.
No planning/source index concurrency. If source signatures reveal needed small
additional owning file, report exact reason; keep unrelated work progressing.

## Validation and return

Run focused cargo test -p lykn-cli --test plugin_create with original log,
affected existing native plugin/scaffold/permission populations, and unchanged
canonical `NO_COLOR=1 make check` from source. Use necessary narrow approved
network tool route for known isolated astring prerequisite; don't rediscover
the same sandbox failure or bypass normal policy. No blanket external-graph
warming merely to get green. Generated cold create and normal fresh-cache DSL
test sequence must run on actual binary/source and actual published pins.
`cargo package --list -p lykn-cli` on clean candidate proves bundled inputs;
no package upload or publish dry-run. Commit linked new docs before canonical
check-cited-paths checks HEAD. Keep original first logs; no duplicate gates for
capture. Report exact denominators, failed attempts, warnings and selected/
excluded/unrun population. CC green is proposed-done, never CDC acceptance.

Commit only explicit allowed changed paths with `git commit --only`, static LF
body files and contiguous trailers:

    Co-authored-by: Codex <noreply@openai.com>
    Co-authored-by: Billo AI <ai-engineering@billo.systems>

Return candidate SHA, actual clean/dirty status, explicit path diff, intake/
readback pointer, original focused/full/package logs, actual populations and
nine-row proposed disposition with limitations. Do not prewrite CDC verdict or
retrospective. Request serial slice-evidence lease after source candidate/gates
are stable; evidence return may author closing-report.md and row attestation,
not independent acceptance. Then CDC reviews actual diff/reproduces checks,
returns numbered corrections (max5) or accepts. Remain available for correction
and later S02; whole Arc03 endpoint is already authorized.
