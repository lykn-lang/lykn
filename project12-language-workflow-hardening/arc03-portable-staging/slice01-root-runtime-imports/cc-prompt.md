# CC assignment — Arc03 Slice01 root runtime imports

Issued2026-12-17; preserve this initial prompt unchanged after issuance.
You are selected **OpenAI gpt-6-luna high**, fresh fork-none CC. CDC is
**gpt-6.1-sol high**. Whole Arc03 Autonomous authority and paired Book/public
delivery are already given. This is second executed child, S03→S01→S02→S04.
Do not change models or re-ask Operator for ordinary internal handoffs.

## 1. Homes, immutable pins, first STOP

SOURCE=/private/tmp/lykn-p12-a03-source, codex/p12-a03-source,
8510de1eae6b72c888e7b26dcd583d61675cd5b6.
BOOK=/private/tmp/lykn-p12-a03-book, codex/p12-a03-book,
f745425741aa2d160ca338d4f7a09e910e89f9cd.
PLAN=/Users/oubiwann/lab/lykn/lang/.worktrees/planning.
SLICE=project12-language-workflow-hardening/arc03-portable-staging/
slice01-root-runtime-imports. Deno2.9.6 is
/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime/deno.
Rust Book tools: /private/tmp/lykn-p12-a01-tools/bin; verify actual versions and
Book config. All earlier source/Book ignored artifacts must remain intact.

**PHASE1 INTAKE ONLY.** Inspect both worktrees, branches/status and AGENTS.
Read the complete required manifest, recover truncation, record actual receipts,
source-cited behavioral readback, discriminating command plan and missing inputs
in SLICE/artifacts/cc-evidence.md. Product trees must remain tracked clean at
these pins. No product edit, new helper/test authorship, candidate tests or
render before CDC independently reviews intake and commits a phase2 release in
slice-plan.md. Yield with exact clean pins. Reading existing evidence is allowed.
A checklist alone is insufficient; do not claim later reading preceded edits.

## 2. Full required manifest and source-cited contract

Resolve host skills from the installed catalog. Read FULL SKILL.md for
collaboration-framework, project-management, engineering-methods,
work-verification, agent-coordination, testing, rust-guidelines and
javascript-deno-guidelines. Relevant routed guides:
- PM guides README,01-scales-of-work,02-canonical-planning-worktree,
  03-planning-top-down; iteration filename/preservation and issuing/executing
  sections before any follow-up. Closing04/05 before an authored close record.
- Engineering01 roles/shared invariants26–135 and Autonomous330–554; FULL07
  implementation-prompt-authoring, including pre-edit/readback contract.
- Work-verification01 ledger discipline,02 evidence strength,05 independent
  verification; testing discipline/validation; agent-coordination context packet.
- Rust relevant error-handling/API/anti-pattern sections for typed contextual
  recoverable errors, Result propagation, deterministic metadata and confinement.
  Public fallible APIs need actual #Errors docs. Cite actual installed guide/IDs.
- Conditional code-review and methodology-stewardship before dependent work.

FULL planning: Project12 project-plan.md+ledger, artifacts/assessment-and-design;
Arc03 arc-plan.md+ledger and this complete slice open set; original
backlog/full-stack-2026-12-16 README+handoff and referenced staging repro inputs.
Read accepted S03 closing-report/cdc-verification and preserved02 policy
correction; do not load unrelated whole-project history. Read shared readiness
and root readiness inputs/actual logs identified below, not only summaries.

FULL source: AGENTS, skills/lykn/SKILL.md, docs/philosophy.md,
docs/guides/09-anti-patterns.md. SECTION source (pin8510; query actual lines):
- config.rs PackageConfig/ProjectConfig390–426, read_project_config and every
  ProjectConfig constructor, accepted NpmDependencyError/extract_npm_deps458–565
  and its tests/callers. ProjectConfig currently only workspace/imports.
- dist.rs errors1–150; workspace_packages545ff; staged_jsr_imports875ff;
  live_js_outputs978ff; package_js_outputs1019ff; rewrite_imports1143ff;
  runtime/macro/tooling staging1175–1300; source_module_inventory1302ff,
  resolve_source_module_specifier1358ff; source/build copying and nested-member
  ownership through1710; write_deno_json1926ff, write_package_json1973ff,
  write_dist_project_json2021ff, build_dist2090–2170; inline test fixtures
  2315ff and snapshots2635–2705. Read complete needed definitions/callers.
- FULL CLI tests dist_live_outputs.rs, source_module_imports.rs,
  plugins_package_dist.rs, npm_dependency_metadata.rs and
  publishing_cross_package.rs; relevant build-kind/publishing tests. Query all
  staging/metadata call sites, not only the ordinary happy path.
- docs/guides/10-project-structure.md dependency/staging sections367ff;
  docs/guides/15-lykn-cli.md full distribution/publishing sections1005ff;
  Makefile full check/fresh-artifacts/test-publishing/citation targets;
  publishing_dry_run.rs and publishing_real_packages.rs conditional npm paths;
  main.rs cmd_run+publish and native config/effective-config ownership.
- FULL original retained Mycelium native app README:
  /Users/oubiwann/lab/lykn/mycelium/.worktrees/planning/project07-full-stack/
  artifacts/spikes/01-turso-persistence/app/README.md, actual Lykn program and
  current owning committed inputs. Historical symlink workaround is not current
  Arc02 add advice. Read current Book native recipe/actual source loader facts.

FULL Book AGENTS/book.toml/Makefile and four paired chapters:
src/part6/chapter30/4-lykn-cli.md,5-project-structure.md;
src/part6/chapter31/5-deployment.md; src/part8/chapter38/6-deploy.md.
Read full affected passages, not edit hunks. Inspect owning normal renderer /
link behavior if needed. Actual .html chapter links plus explicit section name
are proven cross-format; .md/#fragment conversion was broken in Arc02.

Readback must cite actual source locations for root settings loss, ordinary vs
plugin preserve-bytes route, legacy JS alias spellings, source/output/nested
ownership, every metadata caller and partial-output ordering, raw vs effective
inputs, root/member exact-key precedence, accepted normalizer error behavior,
nodeModulesDir representation, CLI consumer config choice and transitive npm
test calls. Name all ten rows, four Book paths, scoped runtime/compile counts,
protected populations, actual output/index ownership, exclusions and command
oracles. Explain why native stager work needs no JS/browser compiler mirror.

## 3. Binding result and source-grounded implementation recipe

Allowed source product paths: crates/lykn-cli/src/config.rs and dist.rs;
new crates/lykn-cli/tests/root_runtime_imports.rs; relevant additions to
dist_live_outputs.rs/source_module_imports.rs/plugins_package_dist.rs/
npm_dependency_metadata.rs/publishing_cross_package.rs only if their exact
existing contract needs a strengthening/control; docs/guides/10-project-structure.md
and15-lykn-cli.md. One expected semantic golden candidate is
crates/lykn-cli/src/snapshots/lykn_cli__dist__tests__workspace_project_json.snap:
inspect actual generated value and manually review any change. Never autoaccept
snapshots or rewrite unrelated goldens. Surface necessary extra product paths.
Book allowed exactly four chapters above. No dependencies/Cargo/CI/config
repairs, main flags, generated JS/maps edits, new mode/command, add selector,
lock format, native installation/lifecycle/grant policy or exports/main/files
repair. Do not implement S02 member runtime propagation here.

1. Separate ordinary whole-workspace root runtime metadata from existing
   plugin/JSR root-owned/public-export route. Preserve plugin route byte copying,
   validation, public export translation and macro behavior; do not reuse its
   Some(staged_imports) switch blindly, because it also disables ordinary legacy
   JS rewriting. Prefer small cohesive helpers with typed DistError context.
2. Read raw project.json root imports only. External npm/jsr/HTTP(S) defaults
   retain literal targets at generated workspace root. Known local mappings
   into macro-module members are omitted from runtime defaults, not copied.
   No inferred reachability scan or pruning of arbitrary declared externals.
   Do not ingest effective overlays, local plugin records, tasks/lint, locks,
   permissions or arbitrary root fields. Root settings are allowlisted.
3. Carry only explicit nodeModulesDir policy. Deno2.9.6 accepts auto/manual/none,
   legacy true/false (deprecated), and null/default. Preserve these semantics;
   missing/null must not invent auto. Optional serde_json::Value transport or a
   faithful small model is suitable; retain native validation of unsupported
   values rather than silently coercing them. Update actual inline constructors.
4. Root local targets must identify registered runtime/tooling source or build
   namespaces: packages/ and lib/ member paths, target/lykn/build/<short>/.
   Use existing ownership inventory/live output helpers rather than filesystem
   copy-all or another source parser. Exact files require owned live JS output;
   .lykn/.lyk normalize to .js. Prefixes preserve the corresponding mirrored
   namespace. Confine to the registered owner and exclude nested members' owned
   files from a parent. Missing/stale/unrepresentable/absolute/file/escape/
   symlink destinations and unsupported syntax fail with config/alias/target
   context. Do not create a fictional mod.js target or ship arbitrary root files.
5. Keep existing ordinary rewrite_imports behavior. Prefix aliases rewritten to
   @lykn/<alias>/ need generated root compatibility entries to the same staged
   owner. Diagnose incompatible explicit/generated-key collisions; no silent
   winner. Preserve relative-source and plugin paths. Source input files stay
   byte-identical. No hand-edited generated payload/config as a consumer fix.
6. Ordinary runtime/tooling npm metadata merges root **external npm** defaults
   and existing member declarations by exact alias key, member wins that key,
   then invokes accepted S03 extract_npm_deps once. Identical literals coalesce,
   conflicting surviving versions fail contextually. Root local edges do not
   invent registry dependencies. Existing member legacy ./packages conversion,
   macro and plugin caller policies remain; no duplicate npm parser. S01 does
   not make member runtime alias maps work yet (S02 owns that distinct repair).
7. Preserve existing disclosed failure semantics: validation before/after
   clearing/staging follows actual code; partial output may remain after an
   error. No new rollback/atomicity promise or weakening of typed failures.

## 4. Readiness and discriminating real controls

CDC already reproduced exact8510: /private/tmp/lykn-p12-a03-s01-readiness01
contains original app shape copied from retained baseline readiness, stage8510.log
exit0. Whole unchanged dist at /private/tmp/lykn-p12-a03-s01-relocated01,
actual lykn run --no-prompt --cached-only full-stack-spike/workflow-checks.js
exits1, run8510.log missing @tursodatabase/database. Root input has auto, bare /
prefix pinned Turso0.8.4, target/lykn/build app alias and dev fields. Generated
root currently has workspace alone. Do not edit these original witnesses.
Policy acceptance readiness six configs/logs at
/private/tmp/lykn-p12-a03-policy-readiness01; shared member42/root7 ownership
readiness in SOURCE/target/p12-a03/shared-readiness01 is not staged-fix proof.

After release, author complete source fixtures and genuine CLI integration
tests. Minimum distinguishers (separate compile and runtime populations):
- Whole generated dist copied outside source ancestry, no source links,
  consumer-authored import map or generated edits. Complete dependency-free
  program and root local exact/source-suffix + prefix/build-namespace helpers
  resolve/assert42; inspect actual legacy rewritten alias and root compatibility
  entry. Cover packages/ and lib/, source .lykn/.lyk and live handwritten JS
  ownership where existing source contracts support it. No authored JS helpers.
- Raw-root vs poisoned effective overlay/dev config control. Source bytes
  unchanged; staged root excludes tasks/lint/plugin-dev records/permissions;
  macro-local defaults omitted. Explicit/absent policy forms show no auto/grants
  injection. Native Deno assertions supplement Rust metadata unit tests.
- Generated root/npm metadata: correct pinned root bare+prefix identity once;
  member same-key selection, distinct-alias conflict, non-npm exclusion, member
  legacy registry compatibility and separate macro/plugin protection.
- Missing/stale local target, traversal/absolute/file/symlink, nested-owner and
  compatibility-key collisions produce contextual expected errors, not fallback
  copying. Keep genuine supported local mapping controls positive.
- Original full-stack root-only Turso0.8.4 shape: fresh candidate stage, entire
  dist relocation, actual documented workflow program (35 retained checks) with
  real macOS ARM64 native library. Use raw staged config, no overlay rescue.
  Explicit native prerequisites/cache/platform limits; no remote DB account.
  Prove missing mapping baseline vs corrected dependency preparation and FFI
  denial vs minimal scoped success distinctly. Retain complete commands and
  actual check counts, fresh read-only reopen/absent-DB controls as applicable.
  Loader env names are NAPI_RS_NATIVE_LIBRARY_PATH,
  NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI. Scope FFI to actual library /
  owned native directory, file access to owned DB/output/client artifact, and
  HTTP only127.0.0.1 for the actual original workflow. No -A/broad permission
  injection, lifecycle execution or misleading DB confinement claim for FFI.
  Compilation fences alone do not prove native execution. Preserve every
  existing program assertion/helper call and report existing warnings honestly.

## 5. Mandatory local tool boundary and full gates

Every local Cargo/Make/test/consumer command uses explicit native PATH:
SOURCE/bin:/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:
/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin
(substitute literal SOURCE path, no inherited suffix/Homebrew). Before first
gate record `/usr/bin/which npm node` exit1/empty. Do not execute those tools
to detect them. Git/gh operations may use separate native absolute executables;
do not add their containing Homebrew directory back to local test PATH.

S03 originally breached this rule through test transitive calls; original
noncompliant runs and eleven existing npm logs remain preserved and rejected
as acceptance proof. Current work must not repeat it. Two existing conditional
npm test bodies in publishing_dry_run.rs/publishing_real_packages.rs return
SKIP with npm absent although Cargo says ok. Record both **unrun bodies** apart
from Rust green counts; targeted unchanged --nocapture logs expose the SKIPs.
No fake binaries, filters, source detection edits or npm pack/readiness claim.
Existing automatic GitHub pipeline toolchain effects are separately authorized
and observed; hosted green is not local no-Node proof.

Full actual source gates after focused regressions: `make check` (already docs,
do not duplicate), `make test-publishing`, `make fresh-artifacts`, candidate
`bin/lykn dist`, and committed-HEAD `make check-cited-paths`. Record actual
counts/exits/warnings/unruns. Fresh own candidate bin and five package outputs,
not an old installed binary/version label. Inspect generated configs/exports
for protected populations. No generated JS/maps edits or automatic snapshots.

All authored helper/script/validator/evidence-processing/JSON/command-building/
orchestration logic MUST be Lykn. **No Python execution is permitted**, no
exception. No Ruby/handwritten JS/Node/Elixir substitute. functions.exec literal
tool transport is allowed; dynamic JS loops/templates constructing commands
are authored orchestration and prohibited. Native shell is direct invocations /
simple lifecycle only. Cargo/Deno/Make contributor commands remain supported.

## 6. Paired Book teaching and actual gates

Update all four named chapters meaningfully within their owning lesson:
CLI/project structure teach root raw runtime defaults, explicit native policy,
whole-workspace relocation and honest library/member boundary; deployment
provides a complete runnable root+local example with assertions and actual
staging/relocation commands, native-specific limits linked to existing recipe;
chapter38 adds only bounded runtime-graph vs browser assets distinction and a
functional rendered Chapter31 .html link plus explicit section-name prose.
Existing Chapter38 directory-compile command is Arc04 BDIR-owned; don't edit or
claim it executed. No Chapter39/Mycelium app/browser ownership. Update current
S03 claim that root npm metadata is not inherited where S01 changes it; retain
the real member-runtime limitation until S02. Don't claim npm pack/publish ready
or dependency-free native installation; Deno may prepare cached node_modules.

All new programs complete Surface Lykn, fences lisp. Normal docs fence gate
uses actual SOURCE/bin/lykn with repeated `--docs` for each changed path and
`--fence lisp`; add lykn tag only if actually present. Nonzero selected counts,
compile-only vs runtime controls and all expected failures explicit. No global
native dependency/implicit FFI grant from whole-Book tests; actual scoped native
recipe is separate mandatory proof. Snapshot actual docs outputs before another
test overwrites config-parent target/lykn/test/doctest. --out-dir is not evidence
unless owning implementation proves it applies to docs.

Book tool tests under actual Makefile, then normal HTML+EPUB via `make
build-mdbook PUBLISH_CONTENT=target/p12-a03/s01/cc01/book01`, no renderer/tool
redesign or Calibre/PDF claim. The owning variable is PUBLISH_CONTENT, not a
guessed BUILD_DIR. Literal
first attempt BOOK/target/p12-a03/s01/cc01/book01 and
BOOK/target/p12-a03/s01/cc01/render01.log. Immediately before render ask CDC for
independent separate native `test ! -e` and `test ! -L` on BOTH exact paths;
each exit0 required. No shared directory or old literal path reuse. Any retry
uses new numbered output/log paths and the same immediate independent checks.
Preserve originals even on network failure; narrow tool escalation only as
needed. Independently inspect rendered prose, TOC/navigation and actual href
destinations in BOTH HTML/unpacked EPUB, not only source link text. Known
cross-format references use real rendered chapter.html paths plus section names.
No historical Arc01 preservation exception applies. Human edition acceptance
is separate and remains unwaived.

## 7. Evidence paths, ownership and stable handoff

Use SOURCE/target/p12-a03/s01/cc01 for this author attempt, with clearly separate
fixtures/cache/logs/docs snapshots and relocated /private/tmp/lykn-p12-a03-s01-cc01-*
homes. Book paths above. First verify they are new; preserve earlier S03 and
readiness trees. Logs capture full commands, native PATH, config/raw/effective
state, source/Book/tool hashes and exit/counts. New attempts get fresh names.
Durable contributor record SLICE/artifacts/cc-evidence.md plus useful Lykn
fixtures/evidence only; no gratuitous blanket inventory. Only CDC writes other
shared planning. Do not fetch/rebase/integrate/push on your own.

After CDC phase2 release you own allowed source/Book edits/index/build execution.
No concurrent CDC builds on those trees. Commit explicit product path lists
with contiguous trailers Co-authored-by: Codex <noreply@openai.com> and
Co-authored-by: Billo AI <ai-engineering@billo.systems>. At stable yield supply
clean exact paired commits, full diffs, command/log index, row-by-row attestation,
actual failures/unruns/limits, generated artifact identity and current Book
formats. Transfer source/Book mutation/index/build ownership explicitly to CDC;
don't continue editing while reviewed. Numbered follow-ups preserve all prompts
and output histories; maximum5 refinements, stop for real consequential gate.

CDC independently inspects/reproduces and closes R01–08, then fresh refs and
recovery before necessary rebase/drift verification; FF-only release0.6 and
Bookmain normal pushes; exact-SHA sourceCI/Pages/latest EPUB/public artifact
readback and integrated own fresh bin/packages/actual consumer; normal planning
push/readback and close/retro/bubble-up complete R09–10 before S02 dispatch.
No force/merge/tag/registry release or unrelated branch push. Stop at stable
author handoff, not a self-accepted slice or another arc.
