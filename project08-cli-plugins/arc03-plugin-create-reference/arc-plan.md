# Arc03 — bundled plugin creator and public reference

Status: closed18/18child and7/7arc at08a20a1a, actual current Mac/Ubuntu
48566784981 and unconditional fresh03 PASS, v1.6. [Final verification](cdc-verification.md),
[close](closing-report.md) and [retrospective](cdc-retrospective.md).
Authored2026-12-09 Chicago, issued December10. Parent: [project plan](../project-plan.md).
Authority: Operator's local-release-integration/Arc03 instruction in the parent
current entry; continuing Autonomous Mode through this entire arc only.

## Capability, ownership and accepted input

Deliver `lykn plugin create NAME`, backed by a bundled Lykn generator and
literal template assets, and a normal independently usable reference. One
generated child must build, test and stage, then run from a separate consumer
through public plugin configuration and `plugin link` against its staged bytes.
P08-12 and P08-13 are complementary; the child need not generate another child.
No arbitrary recursion or public registry installation claim.

Source input is accepted Arc02
6884d0a65aa9f72877a3fb3047ac13cad48f7542, now locally integrated to
release/0.6.x by explicit Operator request. Dedicated branch
`codex/cli-plugins-scaffolder` uses existing `lang/.worktrees/0.6.x`; no new
worktree. Planning began64a1ca21, authority/setup committed1b2ca78b. Preserve
Arc01dacb/Arc02packages6884/release6884. No source propagation follows.

CDC `/root/cdc_arc01` (requested OpenAI gpt-6.1-sol/high) owns planning and
independent slice review. CC `/root/cdc_arc01/cc_arc01` (gpt-6-luna/high) owns
source/index only during assignments. No substitutions. Fresh reviewer
`/root/cdc_arc01/fresh_arc01_review`, same approved CDC model, performs no-edit
final composition review for separation from CDC's assembly. Actual attribution
belongs in `cdc-verification.md`; CC evidence is attested until reproduced.
Planning/source handoffs are serial. Five correction iterations per slice.

## Slice breakdown

| Slice | Usable increment | Dependencies / state |
|---|---|---|
| [S01 — bundled create](slice01-bundled-create/slice-plan.md) | Cold binary creates a source-only plugin project with pure library, CLI, asset, DSL tests and build/test/stage instructions; bounded grants and no overwrite | Current9/9 restored at08 via S02C02/fresh02; historical edc/reopening chronology retained |
| [S02 — staged reference consumption](slice02-staged-reference/slice-plan.md) | Public reference/consumer walkthrough and permanent one-child create→build→test→stage→relocate→activate→invoke integration test; final composition/platform witnesses | Closed9/9 at08 afterC02, current Mac/actual Ubuntu671 and unconditional fresh03 |

Two slices separate the shipped creation capability from its public staged
consumer/reference integration. There is no validation-only third slice.

## Binding creation contract

1. Syntax: `lykn plugin create NAME [--path DIR]`. NAME matches
   `[a-z][a-z0-9-]*`; DIR defaults to caller cwd and must already be a directory.
   Destination is DIR/NAME. No force, overwrite, registry install or automatic
   activation. Name/path errors are named, nonzero, before destination writes.
   Existing destination of any kind, including symlink/dangling symlink, is
   refused without changing it. Missing parent is refused, not recursively made.
2. The core owns `plugin` parsing/help; no provider can claim that namespace.
   Creation delegates to the bundled Lykn program with tail `create NAME --path
   ABSOLUTE_PARENT`. The shared `plugins::launch` context serializer, env and
   foreground wait should be reused. Context command is `plugin`; projectRoot
   is discovered consumer root if present, otherwise original cwd; invocationCwd
   is original cwd; LYKN is actual current_exe. Child cwd follows projectRoot;
   absolute destination preserves caller-relative --path behavior from nested cwd.
   Preserve accepted error classification: invalid input/config/context2,
   infrastructure/compiler/spawn/wait1; forward actual child numeric statuses.
3. Embed the reference's `.lykn` modules and fixed template bytes at Rust
   compile time; compile only those modules with existing strict native
   `compile::compile_source`, without import-macros. Use a fresh exclusively
   owned temporary runtime directory, held until shared launch/wait returns.
   Promote already-locked tempfile3 from dev to production dependency. No
   build-script compiler cycle, runtime checkout lookup, registry bootstrap or
   project-writable cached helper execution. Compile-time include paths are
   allowed; runtime CARGO_MANIFEST_DIR access is not. Deno remains a real runtime
   prerequisite for execution; cold creation needs no registry/cache.
4. This core file-creation operation explicitly grants only read access to its
   fresh bundled resource directory, write access to the exact destination
   subtree, and env access to LYKN/LYKN_PLUGIN_CONTEXT. Use --no-config,
   --no-lock and --no-prompt; no net/run/sys/ffi/global read/write grant.
   These fixed host capabilities are specific to bundled create. Third-party
   registration/runtime grants remain consumer-owned and unchanged. Inherited
   stdin/stdout/stderr and numeric status/lifecycle remain shared boundary rules.
   Encode literal commas in host-derived permission paths as double commas,
   Deno2's permission-list escape documented in the
   [owning release notes](https://deno.com/blog/v2.0-release-candidate#escape-commas-in-file-names).
   Native argv separation alone does not escape Deno's permission-list grammar.
   **Selected-runtime limit, added after real failure:** installed Deno2.9.6
   rejects the documented doubled-comma flag before executing the program;
   plain-path control succeeds. [Upstream37114](https://github.com/denoland/deno/issues/37114)
   independently reports the same regression on2.9.8 (2.9.4 worked). The
   originally added comma-positive oracle is explicitly superseded by this
   bounded unsupported-runtime case, not recorded as a passing create. Keep
   correct escaping, --no-config and exact grants. Any comma-containing granted
   resource or destination path can meet this parser limit. Space/Unicode
   positives remain required. No raw-comma flags, permission broadening, runtime
   replacement or -P2.5+ workaround: owning deno-compat.yml states2.3.1 floor.
   Actual Arc03 execution still claims only its observed runtime population.
   Re-entry is an upstream-fixed compatible runtime plus the same isolated
   startup/create/absence controls; [D-2612-DCOM](../../backlog/discoveries.md#d-2612-dcom--deno-scoped-permission-comma-regression)
   owns the watch item. This disposition changes an author-added edge oracle,
   not an Operator-required capability or the full gate; root explicitly agrees.
5. Lykn owns name validation, fixed-file template rendering and filesystem
   generation. Read the nine independent fixed templates through one awaited
   Promise:all group per actual09-ID18/07-ID13; only after fulfillment render
   contents or acquire the destination. A failed required read leaves no new
   destination. Dependent mkdir/createNew writes remain ordered and serial.
   Use a fixed manifest of relative template paths, literal
   `__PLUGIN_NAME__` replacement, not a general template language. Prepare and
   validate all rendered content/paths before acquiring destination with
   nonrecursive `Deno.mkdir`; create files with createNew, never truncate.
   Creating the directory is the first persistent destination mutation. A later
   I/O failure reports nonzero with destination/phase and explicitly retains a
   possibly partial newly created directory for inspection. No rollback or
   all-failures-unchanged promise; never delete an existing/colliding destination.
   The trusted generator is not a hostile same-user concurrent-filesystem sandbox.
6. Generation never installs/copies Lykn, initializes Git, modifies parent
   config, fetches dependencies, executes the generated project, or creates a
   local overlay. README uses the caller's installed `lykn` wrappers. Successful
   generation gives next steps; no publication or namespace-rights assertion.

## Binding reference and generated shape

The authored reference lives in source `crates/lykn-cli/bundled/plugin-create/`:
ordinary project.json, package `packages/plugin-create/{deno.json,mod.lykn,
cli.lykn,templates/...}` and README/LICENSE. Public library exports pure render/
validation functions; CLI export is admitted via the same lykn.plugin v1
metadata/assets contract as other providers. No compiler-private calls in Lykn.
Rust's bundle table includes this authored source/assets, not a competing
handwritten implementation. Keeping the reference inside the CLI crate retains
all include_str/include_bytes inputs in Cargo source packages; verify actual
`cargo package --list -p lykn-cli` inventory on the clean candidate. A public registration may choose a noncore command
name for this reference; bundled facade supplies the core `plugin` identity.
S02 must actually exercise that ordinary registration with explicit consumer
read/write grants to create a separate bounded child. Keep this public-provider
positive distinct from the core facade's fixed operation capabilities and the
core-created staged-child chain. Each specimen stops after one generation;
multiple independent controls are not recursive self-reproduction.

Generated root contains project.json, README.md, LICENSE (Apache-2.0 starter,
editable by its author), .gitignore (/target/ and project.local.json),
`packages/NAME/{deno.json,mod.lykn,cli.lykn,templates/greeting.txt}` and
`test/mod_test.lykn`. No authored JS, bin install, node tooling, src wrapper,
lock fiction or pre-generated descriptor. Package name `@your-scope/NAME`,
version0.1.0 is an explicit replace-before-publication placeholder, not a
published identity or grant of rights. Exports `.`→mod.lykn and
`./cli`→cli.lykn; tooling kind; plugin version1/entrypoints["./cli"]/asset
templates/greeting.txt. Runtime code uses only relative imports and Deno/Web
APIs. The pure library import has no I/O or CLI side effect.

CLI supports `test-command [VALUE]` (default World), `inspect [native tail...]`,
and help. Greeting asset stores the `Hello,` prefix with a trailing newline;
CLI trims that newline and pure greet inserts the separating space. This makes
the original shorthand “asset is Hello” precise without changing visible output:
test-command Ada prints
`NAME: Hello, Ada!` and exits0. `inspect` prints JSON with packageName,
args and parsed five-field context (null when absent), reading env only in that
mode. Unknown subcommand exits2 with stderr diagnostic. Asset read is relative
to executing module via import.meta.url; it needs an explicit scoped read grant.
CLI main is guarded by import.meta.main and handles awaited failures at terminal
try/catch, reporting nonzero rather than silently succeeding. No arbitrary
status/stdin/watch features added solely for tests; accepted host lifecycle
continues to be covered by existing native process populations.

Workspace project.json owns all imports. Add own-package bare/prefix built
output mappings for tests, exact `testing`/`testing/` pins
`jsr:@lykn/testing@0.5.2` and `jsr:@lykn/testing@0.5.2/`, and only required
test-compiler graph aliases if actual loader needs them (explicit pinned
`lang/`0.5.2, astring1.9.0). Read-only registry metadata confirmed testing0.5.2
exists; no package creation/publication occurred. Generated DSL tests import the
pure package via its self mapping and test real greeting/empty/Unicode behavior.
Normal test workflow may acquire pinned testing/macro dependencies; this is
separate from cold creation and dependency-free shipped runtime. Generated
deno.lock belongs to the generated consumer/author and is committed after real
resolution, not fabricated in templates. No per-package dependency authority.

## Staged public-consumer boundary (S02)

Use a separate consumer with explicit exact placeholder JSR pin, package
registration/public ./cli key and no implicit runtime grants. Before any prepare,
normal `plugin link test-plugin STAGED_ROOT` selects the matching local package;
an unpublished pin is explicitly not fetchable and is never represented as
prepared. No manually seeded lock/cache/registry injection or executable adapter.
The consumer's explicit replacement grants scope read to the staged provider's
built templates and env to LYKN/LYKN_PLUGIN_CONTEXT. Ordinary non-Git roots work.

Move/copy actual normal dist workspace to a separate owned location, then make
the entire original generated project unavailable before link/invoke. The staged
root contains only dist output; source .lykn files, test inputs and original
build directory cannot satisfy execution. Assert normal link state points to
that canonical staged root, emitted exports are .js, metadata/assets survive,
and compiled CLI/library imports have no original-source backpaths. Invoking
from nested consumer cwd prints identity/greeting and inspect proves exact
empty/space/Unicode/native flag tail, context/current_exe/cwd. Missing asset or
omitted read grant fails; no stale source or registry fallback. Help/list do
not build/evaluate. Unlink removes local selection; invoking the unprepared,
unpublished pin then fails honestly. No recursion beyond that one generated child.

Owning-source limit: dist.rs write_dist_project_json emits workspace members,
not root imports/lock. This child runtime is deliberately relative and external-
dependency-free, so the witness proves this scaffold's staged consumption,
not general relocatability of dependency-bearing dist workspaces. Existing
public registry delivery is accepted Arc02 evidence, not a new-child registry
witness. Any consequential extension beyond this boundary returns to Operator.

## Gates, evidence and remaining authority

Each implementation slice returns focused native populations and unchanged
canonical `NO_COLOR=1 make check`, original first-run log under owned ignored
target/lykn/arc03-sNN/. Use approved narrow network tool route for known isolated
astring prerequisite; no deliberate sandbox DNS rediscovery. Commit new linked
files before committed-HEAD citation gate. No -A/force/allow-dirty/skip/noverify
additions, gate weakening or blanket cache priming to conceal prerequisites.
All authored helpers/probes/orchestration/validators are Lykn; NO Python
execution, including help/version. Native Rust product/integration harness is
allowed. No unrelated environment/version probes. Record native test counts,
original failures/warnings/exclusions, exact revisions and unrun checks.

CDC independently reviews diff/intake and reproduces substantive row evidence.
Fresh approved reviewer checks assembled actual one-child/current-product
composition and final platform conditions. Required actual macOS/Linux witness
is complete at08. Exact671 v2 validation push/run48566784981 was separately
approved and passed;1/3attempts used,2unused. No further push/job/publication or
later-arc budget follows. No Windows, full Mycelium or Deno2.3 execution promise.
Preserve D-2612-M6CI ordinary-CI debt and other prior-arc residuals; don't repair
unrelated staging/npm/book/Bitwig work. Slice/arc closing reports, verification,
retrospectives and parent bubble-up are mandatory before full closure.

## Version history

- v1.6 —2026-12-10 Chicago: close18child/7arc on actual08 Mac/Ubuntu and final
  fresh03. Preserve partial capture/full same-job REST, warnings/exclusions and
  process deviations; parent P08-A03/12/13 done, no next arc or propagation.

- v1.5 —2026-12-10 Chicago: actual08 concurrent read barrier/negative, independent
  eight-case/full Mac gate and fresh02 restore local conformance. Preserve late
  named14/default-sandbox/format chronology. New unique671 v2 proposal reviewed;
  no external budget/action, actual Linux/final verdict still required.

- v1.4 —2026-12-10 Chicago: fresh review catches actual mandatory independent-
  read rule missed despite09 intake. Reopen conformance/close rows and route
  bounded repair through S02 correction02/5. Promise:all applies before acquisition,
  not persistent mutation order. C4/78fe remain historical; no waiver or external
  authority, no measured-performance claim.

- v1.3 —2026-12-10 Chicago: first candidate2f1f4ffb's independent focused5/5
  reproduces visible greeting but exposes incomplete controls/guidance; C01 is
  active and no rows accepted. Record S02 preflight without assignment. Explicitly
  reconcile original asset shorthand with actual `Hello,` plus newline bytes and
  pure separator ownership; required greeting/empty/Unicode behavior unchanged.

- v1.2 —2026-12-10 Chicago: S01 actual Deno2.9.6 startup failure and isolated
  plain-path control expose upstream37114. Explicitly supersede added comma-
  positive promise with documented runtime limit/re-entry; preserve correct
  escaping/exact scopes/--no-config and mandatory space/Unicode success. No
  minimum-version increase, full-gate relaxation or implicit passing claim.

- v1.1 —2026-12-10 Chicago: S01 source inspection exposed the author's
  overbroad all-host2 wording; preserve established input/config2 vs
  infrastructure1/forwarded-child classification, with root agreement and
  original wording retained in slice history. Make P08-12's ordinary registered
  reference positive explicit for S02; no new architecture or recursive scope.

- v1.0 —2026-12-09 Chicago: two usable slices; resolve embedded native-compiled
  Lykn bootstrap, narrow create capabilities, no-clobber/partial-failure policy,
  dependency-free staged public override witness and held platform authority.
