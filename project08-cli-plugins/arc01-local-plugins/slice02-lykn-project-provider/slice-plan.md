# Slice02 — invoke an independently owned local Lykn project

Status: independently accepted atc8251a68 after correction01, 2026-12-08.
S01 is independently accepted.
Parent: [Arc01](../arc-plan.md). Acceptance: [ledger](ledger.md).
Current assignment: [cc-prompt-iteration01.md](cc-prompt-iteration01.md).
Current corrected source candidate is c8251a68; its parent baseline37c472b2 is
the message-only amendment of returned fddcc20f with identical product tree.
Initial implementation base3d3a9feb remains historical below. All nine rows
are done; see cdc-verification.md and cdc-retrospective.md. The original
assignment/ownership narrative below is historical; CDC owns closure and the
next serial assignment.

## Outcome, source and authority

A consumer registers a local Lykn provider by project path, exact workspace
package and public export key. Invoking its command prepares that provider's
code using the actual Lykn host, then runs it with its owning project config
while retaining consumer-root cwd/context. A broken consumer product is not
built. Editing provider source changes the next invocation; a failed provider
build cannot fall back to stale output.

This details the adopted Arc01 local-provider direction under Duncan's
2026-12-08 whole-arc Autonomous Mode. CDC /root/cdc_arc01 requested OpenAI
gpt-6.1-sol/high; CC requested gpt-6-luna/high, no fallback. Dedicated source
branch codex/cli-plugins-local uses .worktrees/0.6.x; lineage release82 remains
unchanged. Exact source baseline is accepted S01 commit
3d3a9febf46183f832befccb15eb12db610a0407; branch/status and actual private
module/parser delta were rechecked before issue. Planning remains
.worktrees/planning on planning.

CDC completed S01 review/closure and now hands task source/index plus allowed
S02 planning evidence mutation to CC /root/cdc_arc01/cc_arc01. CDC suspends
planning writes until explicit serial handback. At return, hand both back to
CDC. Slice acceptance uses cdc-verification.md and a CDC retrospective.
No later arc, merge, push, publication, remote CI or source propagation.

In scope: additive lykn-project provider kind, exact export selection, owning
preparation/config/imports/lock paths, explicit consumer runtime flags, real
Lykn process tests and public docs. Out: package installation/dependency
activation/overrides from Arc02, scaffold/create, compiler/resolver changes,
selective compilation, REPL, custom signal supervision, new dependencies or
public Rust SDK. Ordinary whole-provider-workspace builds are intentional.

## Binding adapter schema

Within the existing v1 commands array, add this provider shape:

```json
{
  "name": "my-tool",
  "summary": "Run the local tool",
  "provider": {
    "kind": "lykn-project",
    "project": "../my-tool",
    "package": "@example/my-tool",
    "entrypoint": "./cli",
    "runtimeArgs": ["--no-prompt", "--allow-env=LYKN,LYKN_PLUGIN_CONTEXT"]
  }
}
```

project is an explicit absolute path or consumer-root-relative directory. It
must contain its own project.json exactly; do not walk upward into a different
project when it is missing. package is an exact workspace package identity.
This increment requires a separate provider project: reject a canonical provider
root equal to the consumer root before building. A same-workspace convenience
route is not implemented here; re-enter when its explicit build-selection
contract is agreed. No future selective compiler API is assumed.
entrypoint is a public export key, `.` or `./...`; a string exports field only
supplies `.`. Object exports select an exact string value. No guessed mod.js,
private file-path fallback, wildcard, conditional/array export or registry route.
Accept ordinary authored .lykn/.lyk targets and staged-template .js targets;
each maps to its corresponding .js path under that package's actual build home.
Targets must be clean ./relative paths without parent/root/prefix traversal.

runtimeArgs is an optional array of strings, default empty, owned by the
consumer. Parse it with a small private Clap wrapper flattening existing
RunRuntime; disable wrapper help/version. Store only the normalized existing
RunRuntime::deno_args output. Unknown flags/positionals disable that registration.
This preserves existing allow/deny categories, explicit allow-all, no-prompt,
cached-only and frozen values, and rejects config/lock/import-map/permission-set,
watch, inspector and script injection. No provider metadata becomes a grant.
Relative permission scopes use consumer-root cwd, matching the runtime process.

All registration/provider unknown-field, name, duplicate, core-reservation,
disabled-selection, catalogue and v1 context rules remain shared with S01.
Discovery validates only consumer metadata and never reads/stats/builds the
provider project. A non-existent provider directory can still appear in static
help/list; invocation supplies the named failure. Exact native tail remains
unchanged, including --; the selected top-level name is not prepended.

## Invocation and ownership sequence

1. Validate/serialize the unchanged five-field v1 context before provider
   preparation effects. Determine actual host with current_exe, never PATH lykn.
2. Resolve the explicit provider root. Read its ProjectConfig and workspace
   package metadata using existing config APIs. Find exactly one package with
   the requested name. Validate safe single-component short output names and
   reject duplicate output short names before whole-workspace build can select
   the wrong package. Reject a selected macro-module as a runnable program.
3. Resolve the exact public export and built target. Invalid/missing provider
   config, identity, export or runtime arguments is a command/path-identified
   configuration failure, exit2. Do not mutate the consumer.
4. Spawn actual host `build` with cwd=provider root, inheriting normal I/O/env.
   Reuse the public CLI so compiler/macro config is owned by that project, with
   no global cwd mutation or new compiler API. Check completion. Spawn/wait,
   abnormal termination or unsuccessful preparation returns named exit1; never
   execute old output. Verify the selected built program exists only after a
   successful build. Preserve source-only trees and generated target paths.
5. Run Deno internally (installed runtime lookup is distinct from plugin PATH
   discovery) with consumer-root cwd and explicit provider-root project.json
   config. Keep that config in place so relative compiler/runtime config paths
   are not accidentally relocated. Pass selected provider lock and any owning
   overlay import map explicitly, then normalized consumer runtime flags, built
   program and exact native tail. Inherit I/O/env, overriding only LYKN and
   LYKN_PLUGIN_CONTEXT as in S01. Numeric runtime exits propagate, including17;
   spawn/wait/non-numeric failures are named exit1.

Provider compilation/macro evaluation remains trusted compiler execution;
runtime permission grants do not sandbox it. cached-only/frozen are existing
runtime controls, not a new promise that arbitrary macro preparation is offline.
No retry, shell, implicit grant, safety bypass, automatic timeout or fallback.

## Runtime config, locks and local overlay

The provider's project.json remains the Deno config. Workspace-level imports
are authoritative, following philosophy Decided design question6 and current
native build/run behavior. Package metadata selects identity/export; this slice
does not invent per-package dependency precedence.

Select lock explicitly from that provider config: absent/true means provider
root/deno.lock; string means that absolute or provider-root-relative path;
object uses its path or default, retaining its frozen behavior through the
unmoved config; false means --no-lock. Validate supported shapes/types with a
named config failure. Consumer runtime frozen options retain their normal
explicit override semantics. Never consult or modify consumer lock state.

Honor the provider's existing project.local.json imports. Read it at that
provider root; malformed present overlay is an explicit failure, not silent
remote fallback. When nonempty, generate only an import map under provider
target/lykn/plugins/: merge base imports then local imports, rebase relative
values from provider root (preserving prefix slashes), retain/rebase root scopes
if present, and pass its absolute --import-map path. Keep project.json itself
as --config. An external importMap plus a nonempty overlay is explicitly
unsupported in this local adapter; fail rather than silently discard it.
With no overlay, leave the root config's importMap handling to Deno unchanged.
No metadata, lock or generated file is written into the consumer root.

## Source-grounded recipe and guidance

- plugins.rs: generalize the private validated command/spec to an enum with
  Executable and LyknProject variants. Keep ordered discovery shared and branch
  structural provider decoding by kind. Retain S01's exact native executable
  pathway. Add private prepare/runtime-command helpers and typed named errors;
  avoid public SDK/trait hierarchy or needless new crate.
- main.rs: retain core parser/census/dispatch; expose existing RunRuntime to
  the child module through Rust's ordinary privacy rules and a private wrapper.
  Centralize final plugin-error exit classification if useful. Do not alter
  ordinary run flag semantics or core typed ProjectConfig.
- Existing dist::build_project and cmd_build compile all literal workspace
  members to target/lykn/build/<short> with nested layout preserved. The public
  self-build child establishes cwd-sensitive macro/import ownership; do not
  call build_project from consumer cwd and assume an explicit argument fixes it.
- Existing config::write_effective_deno_config is cwd-sensitive and relocates
  config. Do not call it for the wrong owner. The explicit import-map approach
  preserves original config location and makes path/lock tests discriminate.
- Rust CLI-10 retains derive-owned parsing; EH-04/AP-09 named errors prevent
  user-input panics; AP-02 borrowed Path/slices and private enum ownership avoid
  ABI machinery. Testing guidance selects actual provider/consumer boundaries
  plus focused negative controls, not private validation alone.

## Real witnesses and validation

Create a Rust plugins_project integration harness with separate provider and
consumer under unique ignored target paths. Source specimens are tracked Lykn:
project-main.lykn, project-helper.lykn and project-read.lykn; reuse existing
exit-17.lykn for status/control. No handwritten generated JS or helper scripts.
Provider has valid workspace/package metadata, a nested selected entry, a
helper imported through provider-root alias, and distinctive stdout/stderr,
actual cwd/host/context/argv observations. Consumer maps that alias to poison,
has its own deliberately broken declared product and distinct lock bytes.

Required discriminating controls:

- Select named export ./cli while . points at the distinct exit17 control;
  separately exercise string export `.` and .lykn/.js target forms. Missing
  package/export and parent-traversing target fail without running a fallback.
- First invocation builds the provider, works from nested consumer cwd and
  reports consumer root/original cwd/actual host/exact tail. Assert own helper
  marker, not consumer poison. Root help/list with missing/broken provider paths
  remain static and do not create provider target output.
- A same-root registration fails with a named configuration2 before consumer
  build/output effects; independent preparation requires the separate project.
- Edit provider helper; next invocation reports changed marker. Then make its
  source invalid: invocation fails with named preparation error and never
  prints the prior program marker. Core build of the real consumer must fail
  positively while provider execution remains successful.
- Overlay imports override base provider alias and preserve relative path
  bases; no generated consumer config. Malformed present overlay fails. A
  consumer poison lock is unused/unchanged; explicit provider custom corrupt
  lock is actually read (fails with that path), and lock:false bypasses an
  intentionally corrupt provider default lock. Keep default/custom/false
  command-construction checks and frozen true/false/cached-only preservation.
- A provider read operation is denied with no grant/no-prompt, succeeds with
  explicit scoped consumer-root read grant, and is denied again with explicit
  deny. A provider-authored permission request is not implicitly activated.
  Invalid runtime flags disable only their command; valid unrelated commands
  survive. Existing executable tests plus cross-kind duplicate/core controls
  establish shared ownership.

Run focused binary, plugins_project, plugins_executable, run_permissions and
scaffold_runway checks, then canonical make check (docs included). Use narrow
network permission for existing isolated macro-cache fetches, not new grants.
After explicit-path source commit rerun committed-HEAD make check-cited-paths.
Capture exact counts/exits, failures, warnings/unrun populations and preserve
owned failed fixtures. CDC reproduces substantive claims, full gate and docs.
Current live substrate is macOS; later lifecycle/platform gate stays in S03.

Supporting evidence home: this slice's artifacts/, with concise execution-notes
for intake/results; no routine giant exports. Closing report and independent
review are written only for actual returned/reviewed work. Local source commits
remain candidate delivery, unmerged/unpushed; accepted integration is the named
task branch only. No release is implied.

## Assignment history / readiness

Draft prepared during S01 correction's source-only validation interval after
explicit planning handback. Before issue CDC rechecked the accepted S01 module,
actual RunRuntime/config/build helpers and pinned Clap wrapper API against the
concrete recipe and nine row oracles. The source/.js export forms are both
intentional; provider build failure never selects stale output. No material
architecture/scope/acceptance question remains for this local increment. The
later lifecycle/platform gate remains S03, and later package transactions remain
Arc02. No source prototype or S02 success is claimed by this readiness record.

| Date | Assignment | Predecessor | Reason | State |
|---|---|---|---|---|
| 2026-12-08 | cc-prompt.md | none | Add owning local Lykn-project preparation/runtime adapter after accepted S01 | Returned fddcc20f/planning9c199b6b; metadata amended37c472b2/f8298fba; CDC review failed F01–F03 |
| 2026-12-08 | cc-prompt-iteration01.md | cc-prompt.md | Static public-key validation, failed-fixture preservation and discriminating controls | Returned as c8251a68; independently accepted after first correction; nine rows done |

Correction readiness: CDC inspected actual source/tests/docs and independently
reproduced207/7/4/16/1 plus full canonical gate. The malformed-key catalogue
failure was directly reproduced; the TempDir and path-test issues are grounded
in actual code. The prescribed fixes enforce existing schema/evidence rules,
with no scope/architecture change. Original→amended tree identities and gate
applicability are preserved in the review; source product code was CC-owned
during implementation.
Correction 01 return: source commit c8251a68 addresses CDC F01–F03 within the
original nine-path allowlist. Current focused suites and full gate are green;
all nine rows remain open pending independent current-candidate review.

Final closure: CDC independently reproduced207/8/4/16/1, canonical make check
and committed-HEAD citations64/601 on c8251a68, inspected actual correction
and handback, and dispositioned F01–F03. Nine rows done; retrospective complete.
S03 lifecycle/platform and fresh Arc01 composition remain separate gates.
