# S01 — publishable provider package

Status: independently accepted atbcffe4ce; all nine rows done. Initial source
baseline dacb3a7968c367995a6ed15f0cfff75694019cb8 on dedicated
codex/cli-plugins-packages, `.worktrees/0.6.x`. Parent [arc](../arc-plan.md),
[shared binding contract](../artifacts/package-contract.md), [ledger](ledger.md).
Whole Arc02 Autonomous Mode and requested models are explicitly authorized;
no publication/creation/remote action follows from this local assignment.

## Useful outcome and boundaries

A provider author can declare a public CLI export and package-relative assets,
use normal Lykn build/run/dist, and obtain an accurate publishable compiled
JSR payload plus static descriptor. The tracked @lykn/plugin-fixture@0.1.0
Apache-2.0 example is selected for local preparation only. A separate consumer
package adapter/lock/override is S02/S03, not implemented in this slice.
No compiler/resolver/emitter change, new dependency, rich SDK, npm plugin parity,
new publish flag/bypass, registry write, integration into release or future arc.

All publisher descriptor/payload behavior in shared contract's first section
is binding here. Later sections are interface constraints/reference for S02/S03,
not permission to implement those commands early.

## Source-grounded implementation spine

1. `config.rs` currently keeps only kind/macroEntry/emitDts in LyknMetadata;
   runtime/tooling dist drops all lykn metadata. Add an optional typed
   `PluginMetadata` (version, entrypoints, assets), strict unknown-field parsing
   and default/skip-none compatibility. Preserve kind/emitDts/macroEntry and
   current package readers. Use named path-scoped Result errors, not panic on
   external metadata. Update the two explicit LyknMetadata test constructors.
2. In `dist.rs`, prepare a workspace identity/export map from actual configs.
   Reject duplicate package identities/short build names and unsafe output name
   components before using them as paths. Plugin names must be valid scoped
   JSR names and versions exact SemVer literals, including normal prerelease/
   build forms; this is validation, not a range resolver. Retain ordinary
   nonplugin runtime/macro/npm behavior. Centralize normalized export targets
   and descriptor/asset validation so build/dist share it.
3. `build_project`/runtime staging compile source with existing pipeline. Copy
   declared regular asset files into matching build/dist relative paths. Live
   source inventory determines staged JS; stale build files/deleted source
   cannot satisfy exports or leak into the new payload. Normalize source .lykn/
   .lyk exports to actual .js while preserving public KEYS (including named key
   unlike filename). Existing .js staging templates stay valid. Generate the
   exact `lykn-plugin.json` contract after payload validation and preserve
   lykn.plugin in deno.json for runtime/tooling. Macro metadata remains intact;
   macro-module plugin advertisement fails clearly.
4. Current `rewrite_imports` assumes alias text plus @lykn. Replace that identity
   assumption with actual workspace package names/version/public exports.
   Staged JSR import metadata derives only from raw committed provider
   project.json workspace imports, workspace aliases and rewritten names to
   correct exact jsr specifiers. Export keys can differ from target filename.
   Preserve external jsr:/npm: entries; exclude dev overlay/source/build local
   paths. A private/unpublishable cross-package edge cannot masquerade as a
   public export. Reuse current imports/IndexMap helpers; no new JS parser,
   native compiler change or dependency unless a concrete mismatch is reviewed.
   Existing @lykn rewrite and npm metadata tests are positive regressions.
5. Add a real process integration harness `plugins_package_dist.rs`, based on
   the accepted owned Option<TempDir>/panic-preservation pattern. Build/run/dist
   via actual CARGO_BIN_EXE_lykn in separate owned provider roots, including
   paths with spaces. Program bodies are tracked .lykn examples, not inline
   authored JS. Native contributor Deno execution of staged JS is allowed as
   a package-boundary check with scoped explicit permissions, not taught as a
   normal user workflow. Do not repurpose HOME/system variables.
6. Deliver example source/provider project and docs in the allowlist below.
   Its `.` pure library and `./cli` executable use different files; CLI imports
   a helper and reads a distinctive declared text asset via module-relative
   URL. Keep modules root-level, typed funcs/callbacks, named `(exports ...)`,
   explicit permissions. Show actual source build/run/dist/JSR dry-run; do not
   teach unimplemented package invocation or claim publication. Add linked
   guidance to existing examples/README/CLI guide/skill, preserving local
   adapter recipes and macro/npm/core controls.

Private helper names/organization are local discretion. Consequential schema,
failure/ownership, state, compatibility and test-oracle changes return to CDC
before dependent edits. A failed dist remains failure, not a promise of whole-
workspace rollback; only completed packages receive a build stamp. Missing/
malformed metadata/asset/export errors must be identifiable by package/path.

## Meaningful checks and contrary behaviors

- Actual CLI example build + source-run + dist, then execute staged selected
  export with scoped read grant: distinctive helper/asset marker, library entry
  not executed. Inspect descriptor exact identity/version/public-map/assets,
  deno metadata, correct compiled graph and byte-identical text/binary assets.
  This rejects merely writing metadata or staging the default export alone.
- Independent-scope workspace fixture with misleading alias and named public
  key unlike filename: staged JSR imports use actual scope/version/key and a
  real dry-run resolves the graph; never @lykn inferred from alias. Existing
  @lykn package/macro/npm tests still pass. Raw project.local.json poison must
  not reach dist. A literal/comment unrelated to actual imports must survive.
- Same predicates reject unsupported descriptor version/unknown fields,
  duplicate/missing export keys, invalid kinds, asset traversal/absolute path/
  symlink escape, missing assets/target and ambiguous package/build identities.
  Positive adjacent valid fixture succeeds. Delete a previously built source
  export/asset then dist: nonzero exact category, no stale successful payload.
- Run `lykn publish --jsr --dry-run` through the actual wrapper in a clean owned
  fixture after dist, preserving output and status. No -A/allow-dirty/force/
  no-build/new bypass. A dry-run proves validation only, not rights/publication
  or registry-consumer success; those remain required in S02/arc.

Focused gates: `cargo test --locked --offline -p lykn-cli --lib` and
`cargo test --locked --offline -p lykn-cli --test plugins_package_dist`.
Then canonical `make check` once with original captured log and narrow network
route for existing pinned astring. NO_COLOR=1 is ordinary output configuration;
do not weaken any gate or repeat docs. Commit new linked source example files
before full gate/citations, then `make check-cited-paths` at committed HEAD.
Retain actual counts/exits/warnings/failures/unrun checks, including inherited
docs15 exclusions/conditional Mycelium body and any provisioning warning.

## Paths and ownership

CC source allowlist: crates/lykn-cli/src/config.rs, crates/lykn-cli/src/dist.rs,
crates/lykn-cli/tests/plugins_package_dist.rs; examples/plugins/package-provider/
{project.json,.gitignore,LICENSE,README.md,packages/plugin-fixture/deno.json,
packages/plugin-fixture/mod.lykn,packages/plugin-fixture/cli.lykn,
packages/plugin-fixture/helper.lykn,packages/plugin-fixture/templates/greeting.txt};
README.md, examples/plugins/README.md, docs/guides/15-lykn-cli.md,
skills/lykn/SKILL.md. No generated tracked payload, Cargo dependency/lock edits,
source AGENTS, other branches or release files. If a required native fixture
needs another source path, propose that concrete path before editing it.

CDC sole planning owner during implementation. Durable S01 evidence uses this
slice's artifacts/execution-notes.md; original large logs remain ignored
target/lykn/arc02-s01/. CC records intake in owned ignored notes while executing,
then explicitly obtains serial ownership of only execution-notes, closing-report,
ledger and slice-plan for the return; all rows remain open until CDC reproduces.
Use explicit-path local commits and static LF message files with contiguous
Codex/Billo trailers. Return source/index ownership; no external write.

## Author readiness and guide application

CDC inspected actual config types/readers, dist pipeline/staging/generators/
workspace loop and representative positive/negative unit fixtures, current
publish wrapper/clean-tree/dry-run routing and accepted process Harness. Source
fits the above recipe; no pending compiler/task API is assumed. Full shared
contract and selected source identities are resolved; external publication is
held and does not block this local authoring increment.

Actual upfront reads: current Lykn skill wayfinder (including recovered middle),
full09 lines1–1117 BEFORE Arc02 Lykn authoring, philosophy1–465, CLI15 ID04d/e.
Retained unchanged Arc01 guide reads cover00 bindings/functions/modules/control
flow,01 immutable/named-export/func/fn/Deno/member rules,02 module purity/exports,
10 layout/config/pipeline,12runtime and14 no-Node. No Lykn test DSL files are
authored here, so16's DSL-specific route is conditional/not triggered; Rust
harness plus executable source probes are distinct. CC must load its own
manifest, not inherit CDC's attestation. Rust error guide EH01/04 maps malformed
data/files to named Result errors; existing config/dist errors provide the
pattern. Testing Proportionate Proof selects actual staging/process/dry-run
controls rather than a new validator framework. Guide09/01/02 named exports,
immutability/typed funcs, pure library versus I/O entrypoint and compiler-owned
target output are concrete source/example review checks. No blanket full-guide
corpus or original Arc01 intake claim.

Author read implementation-prompt-authoring in full and PM planning/layout
sections; retained Autonomous roles/verification/coordination/closing mechanics
apply unchanged. The packet's source/guide/readback coverage is independently
checked, not accepted from a list or hash alone.

The actual publish wrapper currently supplies inherited --allow-slow-types;
this assignment does not add/broaden it or change main.rs. Record the underlying
dry-run command/output truthfully. CDC's one-line module URL probe compiled and
ran at dacb under owned ignored target/lykn/arc02-planning; this verifies that
source expression only, not the complete future example or a public registry.

## Assignment history

Initial `cc-prompt.md`,2026-12-09, no predecessor, issued at planningdffed9a9
for S01-01–09. CC completed intake/readback and began config/dist work. Its
affected package-precedence wording is superseded by iteration01; original
prompt remains immutable. No candidate had returned before that correction.

Preserved `cc-prompt-iteration01.md`,2026-12-09, predecessor initial prompt:
CDC-author correction identified by root philosophy review, restoring existing
workspace-only dependency authority. Only that wiring was held; independent
metadata/assets work continued. Iteration01/5 assigned, execution recorded on
return (no prior source refinement returned and no budget reset). All nine
rows remain open. This finding belongs to CDC readiness/retrospective, not a
claim that CC failed its source assignment.

## Author correction — workspace import ownership

Source philosophy decided question6 says Lykn dependency authoring uses root
project.json rather than per-package deno.json. The initial CDC recipe's
'package entries win' conflicted with that authority; use root-only JSR/source
resolution. Existing per-package imports remain solely legacy npm compatibility
metadata. Generated staged deno imports are derived output, not a new editable
authority. Required controls: conflicting package imports and project.local
poison cannot alter root-owned local/staged execution; a package-only runtime
alias cannot make otherwise unresolved source pass JSR validation. Preserve
existing npm metadata extraction without claiming plugin export/assets parity.

## CC execution return — iteration01

CC returned candidate source HEAD
`3586d7ae89dc00a24d23dcb4622601775940c992` after implementation commit
`eba21f654ebf20e468fe8864b1fc4faa743363f1` and a narrow Clippy repair. The
first full `make check` failed only at Clippy (`let_and_return` and
`type_complexity`); the repair commit resolved those lints. The unchanged
canonical gate then exited 0, JS/Lykn was 1,578/67 steps, docs 482, and
committed-HEAD citation validation passed 64 documents/601 citations. Focused
lib/integration suites passed 102/6. Exact logs, correction readback, limits
and all nine CC-only row dispositions are in
`artifacts/execution-notes.md`.

Rows remain open pending independent CDC reproduction and acceptance. CDC
read-only review reports that the copied example's `.js` staging-template
export fails actual `lykn build` with missing `./mod.js`; S01-02 and S01-06
therefore remain explicitly open. CDC additionally reproduced an unrelated
literal rewrite in staged behavior and a root bare-alias mapping miss after
source run/dist succeeded; the planned iteration02 will address that mapper
behavior. CDC independently confirmed binary asset byte identity across build
and dist. A candidate-range whitespace finding in `greeting.txt` is also left
for the correction. No repair is authorized without a numbered correction.
Source/index ownership has returned to CDC; no S02 work or external action was
performed.

## Preserved correction02 — CC return

The issued `cc-prompt-iteration02.md` (2026-12-09, correction02/5) was
implemented in source candidate `1f2a84f3ad79afbd329124da1f3ba4ed50a3b1f1`.
Focused tests and canonical make check passed; the correction02 execution
notes retain commands, exact initial failure, fixture roots, log path,
counts, and local population limits. All nine rows remain open pending CDC.
CDC independently confirmed the targeted template, alias, literal, and
whitespace repairs, then found a valid duplicate-public-key case (`.` and
`./mod.js` for one `mod.lykn`) that staged execution still does not map. This
is preserved for a numbered correction; no further source edit is authorized
under correction02. Source/index ownership is returned to CDC at the
candidate. The planning evidence return commit is recorded in the closing
report after commit. No S02 work or external action was performed.

## Preserved correction03 assignment

`cc-prompt-iteration03.md`,2026-12-09, predecessor iteration02,03/5, source
1f2a84f3. Independent review confirmed the prior repairs but reproduced valid
equivalent public-key mappings being dropped and an ordinary standalone author
workflow failing on untracked generated deno.lock. Select a deterministic
existing equivalent key; add the actual provider deno.lock to the example and
fixture commits instead of hiding it through private Git exclusion. Exact
additional allowed source path: examples/plugins/package-provider/deno.lock.
Provider README/CLI15 guidance may explain that normal lock/clean-tree rule.
This is local S01 configuration/compatibility work, no new package dependency,
consumer lock or publication. All nine rows remain open; CDC retains planning,
CC receives source/index on dispatch. Actual findings are in cdc-verification.

## Correction03 CC return — 2026-12-09

The issued `cc-prompt-iteration03.md` (correction03/5) is implemented at clean
source candidate `bcffe4ce05eee54ef253f9d0e0cb818747633629`. Equivalent public
keys to one output select an existing root key first, otherwise the lexical
key; live-source collision rejection is unchanged. The provider's generated
root lock is tracked and the normal clean-tree build/run/dist/publish-dry-run
recipe passes without mutating the lock. Focused 103/8, canonical make check,
committed-HEAD citations, and candidate diff-check passed. Actual initial
fixture failures, exact wrapper warning, counts, limits and nine-row
attestation are in `artifacts/execution-notes.md`. All nine rows remain open
pending CDC reproduction and acceptance. Source/index is returned to CDC; the
planning evidence return commit is recorded in the closing report after
commit. No S02 work or external action was performed.

## Final independent close —2026-12-09

CDC acceptedbcffe4ce05eee54ef253f9d0e0cb818747633629 after actual diff,
intake/return and own failed-to-passing controls, plus one exact-source
independent canonical gate0. All9rows done, no deferrals/no-ops. Current
verification/closing-report/retrospective reconcile all attempts, source scope,
slow-types warning and actual docs/DD53 limits. Earlier pending statements are
historical. Source/index and planning returned to CDC; no source repair by CDC.
S02 consumes this exact accepted input. Arcplanv1.1 closes A02-01 only; real
registry/platform/final composition remain open and separately authorized.
