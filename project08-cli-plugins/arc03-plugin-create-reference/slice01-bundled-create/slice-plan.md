# Arc03 S01 — bundled create

Status:9/9 restored at08 after S02 correction02/fresh02,2026-12-10 Chicago.
Historical edc acceptance and subsequent01/09 reopening preserved. Current read
barrier/pre-acquisition failure independently verified; original S01 count1/5 unchanged.
Prepared December9, initially issued December10. [Verification](cdc-verification.md),
[close](closing-report.md), [retrospective](cdc-retrospective.md). Plan: [arc](../arc-plan.md).
Source: clean6884d0a65aa9f72877a3fb3047ac13cad48f7542 on dedicated
codex/cli-plugins-scaffolder in existing lang/.worktrees/0.6.x. No CC source
assignment preceded this open set. CC receives exclusive source/index lease
at dispatch; CDC owns planning. Same approved models/Autonomous scope in arc.

## Outcome and scope

An installed compiled binary, run from empty cwd with fresh DENO_DIR, can
`lykn plugin create test-plugin`; generated ordinary source builds/tests/stages
using Lykn wrappers. This closes cold bootstrap and useful child creation.
S02 owns permanent relocated-stage/separate-consumer witness and final arc
composition; no child-publication claim or source propagation in this slice.
Implement the arc's **Binding creation contract** and **Binding reference and
generated shape** completely. Preserve existing new/run/plugin behavior.

## Source-grounded recipe

1. main.rs PluginCommands adds Create { name, path: Option<PathBuf> }, mirroring
   new's CLI shape but delegating implementation to plugins. Help is static.
   Name validation must be non-strippable at the Lykn generator boundary;
   Clap may additionally reject malformed names early. Parser errors2.
2. Add private plugins/scaffold.rs plus bundled/plugin-create ordinary project.
   The latter is the one authored implementation: pure mod.lykn validation/
   rendering and guarded cli.lykn filesystem/terminal behavior; no macro imports
   in these two runtime modules. Its templates and fixed manifest are declared
   ordinary provider assets. Rust embeds those exact bytes with include_str/
   include_bytes, compiles mod/cli via compile_source and writes the compiled
   modules and unmodified assets into a fresh tempfile directory. No runtime
   source path or persistent helper/cache. Cargo.toml promotes tempfile3 from
   dev dependency; update only actual lock dependency edge if required.
3. Refactor the existing shared launch boundary only enough to reuse
   PluginContext serialization/current_exe/env/current-dir/wait. Recommended:
   create a private PluginCommand named plugin with prepared Executable deno
   program/args, then call launch while owning runtime TempDir stays live. No
   fake registration/catalogue entry or new public SDK. Existing discovery's
   consumer root or cwd fallback controls context; absolute --path resolution
   uses ORIGINAL caller cwd before shared launch. Validate UTF-8 context paths
   through existing context_path, no lossy conversion. Preserve existing host
   classification: invalid name/parent/config/context2; infrastructure/compiler/
   spawn/wait1; actual child numeric exits preserved. This replaces the original
   overbroad author sentence “Host failures named2”, not an implementation defect
   or a blanket change to existing dispatch. Return from resource-owning scope before
   main's existing process::exit so RAII cleanup actually runs.
4. Build Deno args as native argv: run --no-config --no-lock --no-prompt,
   exact-resource --allow-read, exact-destination --allow-write, only
   --allow-env=LYKN,LYKN_PLUGIN_CONTEXT, compiledcli, create, NAME, --path,
   canonicalparent. No shell, -A, network, run or whole-parent write grant.
   One argument per flag/path; space/Unicode parent path tested. Parent exists
   and canonicalizes before resources/write. Generator independently accepts
   the same public syntax and locates templates relative to its executing
   module. The ordinary reference requires its caller's explicit read/write
   grants; core facade grants exactly its documented create operation.
   Double literal commas in derived permission paths per Deno2's permission-
   list syntax. Original wording also required comma-parent positive coverage;
   that author-added subcase is now explicitly superseded by the actual2.9.6
   upstream-regression limit in arc v1.2/D-2612-DCOM. Retain original failed
   case, exact version/argv/startup/absence observations and plain/space/Unicode
   controls; do not label comma success. Shell-safe argv alone is insufficient
   for this inner grammar. No raw-comma or wider-grant workaround.
5. Generator reads/renders all fixed templates into memory and validates
   destinations before mkdir destination (nonrecursive). Then fixed subdirs
   and createNew files, sequential awaited operations, terminal try/catch.
   Deno.WriteFileOptions createNew is supported by the owning official API
   reference; it refuses file/directory/symlink targets. Track acquisition
   explicitly before reporting a retained partial destination; an unsuccessful
   mkdir does not establish ownership. Do not delete on failure. Public typed
   functions and ordinary errors/explicit path validation implement the arc
   contract; :pre alone cannot enforce untrusted name safety when stripped.
6. Templates generate exactly the arc shape, pure typed greet function,
   module-relative greeting asset, guarded CLI test-command/inspect/help,
   DSL greeting/empty/Unicode tests via package self alias, root-owned explicit
   pins, source-only output and authorable placeholder README/license. No
   embedded CLI binary, git init, overlay, lock fiction or automatic build/test.
   Add minimum public guide15 create instructions and accurately describe Deno
   execution dependency (repair its existing blanket no-runtime-dependencies
   introduction only as needed). Reference README explains using the ordinary
   provider as well as the bundled facade, explicit runtime capabilities and
   source placeholder vs unpublished staged-local route; no publish required.
7. Add real process Rust tests in plugin_create.rs using CARGO_BIN_EXE. Keep
   authored fixture/test programs Lykn. Use owned temps and per-test DENO_DIR;
   never repurpose HOME or mask executables. Isolated create requires no source
   checkout/cached registry: copy executable into owned isolated bin, run from
   empty cwd, fresh cache, and prove no package downloads/build happened during
   creation. Test executable/config identity/context as actual observable source
   or structured generated values; don't invent a host-only diagnostic mode.
   Follow normal build/test/dist with actual tool and published pinned test deps;
   preserve first real dependency failures. Cold creation and online test setup
   are different claims. cargo package --list checks bundled byte inclusion.

## Verification oracles

- Cold copied binary create test-plugin returns0; exact inventory has source,
  config/assets/tests/license, no JS/target/bin/lock/overlay/Git side effect.
  Unrelated caller files/config remain unchanged. Empty cache succeeds without
  preexisting registry objects/dependency fetch or acquired external graph;
  record actual cache before/after inventory, allowing Deno's own local code/
  analysis cache writes. Do not suppress normal cache writes for this oracle.
- Existing nonempty dir (sentinel bytes), regular file and on Unix dangling
  symlink refuse nonzero, preserve exact bytes/links and siblings. Invalid names
  ../escape, leading digit, uppercase, empty/extra/missing CLI args refuse2.
  Missing parent fails before directory creation. Space/Unicode parent succeeds.
- Generator public library import produces no stdout, env/asset read or writes;
  pure renderer/name boundary tests exercise known literal outputs and invalid
  inputs. Generator owns all rendered contents; Rust tests may inspect JSON/data.
- Generated normal build, test and dist succeed; DSL tests select actual cases,
  library import stays silent, source CLI with explicit asset read prints
  `test-plugin: Hello, Ada!`; default World/empty/Unicode remain distinct.
  No read grant fails; unknown subcommand2. Inspect verifies ordinary source
  absence/null context separately from later registered five-field context.
- Stage descriptor admits ./cli; exported targets .js, greeting asset retained,
  library/CLI code imports relative only. Root test pins/config are not runtime
  dependency authority in per-package metadata. Package inventory includes every
  Rust embedding input. Static help/list causes no generation/build/provider run.
- Existing executable/lifecycle/project/package/local/permissions/scaffold native
  populations pass as affected regressions; canonical make check unchanged.
  New linked files committed before cited-paths resolves HEAD. Full original
  logs and actual population/exclusions retained; no docs/fullgate duplication.

## Domain application and author readiness

CDC loaded source SKILL1–868, full09 first1–1117, philosophy1–465 before any
dependent Lykn edit; source remains unchanged at planning. Routed complete
sections loaded:00 fundamentals/bindings/functions through typed params1–340,
modules/control811–1055;01 ID01–05,12–14,25–29;02 ID01–03,06–10;
03 ID01–04,08–15,23–24;06 ID01–02a1–160;07 ID10–12/18;
10 ID01–04/08–17;12 runtime full205;14 intro/ID01–14;
15 ID00/01/04h–j/04b–d;16 initially1–611, with the two-line tail612–613
recovered after issue and before CC source edits. That tail repeats09-first,
already satisfied; do not relabel the initial endpoint as a complete613 read.
Broader chapters were not claimed loaded.
These reads support immutable typed pure rendering, named exports, ? expression
style, literal marker replacement, sequential awaited creation with explicit
terminal errors, root config ownership, module-relative assets, DSL test self
aliases and scoped permissions. Conditional03/07 are triggered and loaded now,
not postponed until async fixtures are authored. Guide10 generic deno.json
wording defers to owning philosophy/14's workspace project.json decision.

Installed framework/PM README→01/02/03, methodology roles/Autonomous326–551,
prompt-authoring, agent packets/integration, work-verification ledger/review,
testing01/03 and focused Rust routes loaded. Rust AP09/25 forbid user-I/O panic;
AP33 requires visible errors; AP34/CLI55 support TempDir kept through wait then
returned before exit. Existing CLI style/process boundary is preserved rather
than wholesale main refactor. This is internal product adapter work, not a new
public Rust API. Source APIs inspected: main PluginCommands/new, plugins
PluginContext/launch/launch_lykn_project/wait, compile_source native emitter,
registry embedded helper, dist plugin validation/assets/staging root, Cargo.

Readiness: consequential bootstrap/resource/permission/failure/generated shape
choices resolved in arc+recipe; tests distinguish checkout-backed bootstrap,
overwrite/partial ownership, per-package imports and source-only fake staging.
No unresolved Operator decision or external write needed for S01. CC local
discretion: private helper names, fixed manifest layout and test grouping while
preserving these observable contracts. Challenge contrary owning-source evidence
before affected work. No investigation-only assignment or scope expansion.

## Gates, artifacts and return

Owned ignored log home target/lykn/arc03-s01/ in source; durable supporting
evidence default this slice's artifacts/ only for actual reproducibility/review
needs. Initial intake/readback and exact commands/results can share one
execution-notes.md in artifacts/. Do not export routine transcripts or duplicate
source. Required focused tests then canonical NO_COLOR=1 make check (known
narrow network route), package inclusion/citations, clean source commit. Explicit
path commits with both required trailers. No remote actions. CC returns candidate
SHA/diff/gates/raw log pointers and all nine row dispositions as attested. CDC
inspects/reproduces, returns numbered corrections as needed, writes independent
verification; closure/retrospective only when actual review occurs.

## Assignment history

Final: [cc-prompt-iteration01.md](cc-prompt-iteration01.md), issued2026-12-10
Chicago after first candidate2f1f4ffb returned clean. Correction count1/5;
CDC Review01 did not accept2f; Review02 independently accepts cleanedc54b6d.
CC returned source/index and serial planning evidence leases to CDC. Grouped repair covers complete controls, generated
lock/README correctness, missing canonical guidance/license, public runtime limit,
hard value-position conditional rule and promised cold-cache/native-tail evidence.
No full-gate replay on known-incomplete2f is requested.

Initial: `cc-prompt.md`, issued2026-12-10 Chicago, no predecessor; returned
2f1f4ffb for independent review, not accepted. Initial correction count0/5 and
precommit observations remain history. Reason: deliver cold bundled creation at
accepted6884 baseline. No source mutation before complete intake.

Intake clarification2026-12-10: issued prompt's guide06 ID01–02a citation
annotated1–160, which is only the initially loaded extent; ID02a continues
through351 (ID03 starts352). Preserve issued bytes. The complete-named-section rule governs:
CC was notified to load the continuation before dependent edits. CDC loaded
161–353 after issue, before any CC source edits were reported. No product
instruction/shape changed, no candidate reset or executed correction iteration;
actual initial author read was bounded1–160, not full ID02a. Mandatory full09-
first and upfront03/07 coverage remain as recorded. CC explicitly acknowledged
the continuation before edits, preserving the simple positional generator API.

Independent intake check before product edits also found CC had read only
prompt-authoring07 sections6–7 and the selected Rust anti-patterns. The named
guide was unbounded in the manifest and Rust SKILL's error route requires
AP01–10. CC recovered full guide07 1–524 and AP01–10 before edits, amended the
same ignored execution note with chronology, and revalidated clean6884. Source
guide16 was fully delivered by CC's1–650 read, actual EOF613. These are reading
recovery observations, not product correction passes or retroactive earlier
coverage claims. Makefile's new-path lint gap is covered by explicit focused
actual-Lykn check/lint of bundled and generated source; canonical gate unchanged.

Author wording disposition2026-12-10: actual baseline main.rs::dispatch External
maps context/config to2 and infrastructure/spawn/wait/build failures to1. The
original recipe's all-host2 sentence conflicted with preserving that accepted
boundary. CDC corrected the body to the existing split; root explicitly agreed
this routine source-grounded disposition needs no Operator decision. Issued
prompt bytes and original sentence above remain identifiable. Current adapter
already follows that split; no product correction pass or counter reset.
Final review must distinguish generated CLI unknown-command2 from generator
operational1 and actual forwarded child statuses, rather than silently accepting
an all2 claim.

Comma-oracle disposition2026-12-10: actual installed2.9.6 rejects documented
double-comma flags before program entry, independently of the generator;
plain-path same-program control succeeds. Upstream37114 reports2.9.8 failing
and2.9.4 working; do not substitute those versions for the actual local receipt.
Root agreed to preserve --no-config/exact scopes and the owning2.3.1 floor,
not introduce -P2.5+ or global runtime changes to obtain green. The initial
prompt's added comma-positive promise remains preserved; current contract
explicitly bounds it as unsupported on this observed runtime, with owned
upstream-fix re-entry. Space/Unicode and all other behavior/gates remain required.
First focused0passed/2failed is retained, not relabelled as accepted evidence.
