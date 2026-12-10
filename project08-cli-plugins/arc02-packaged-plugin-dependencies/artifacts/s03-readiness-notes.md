# S03 near-assignment inputs

S03 is not issued. The public decisions below now refine the shared contract;
verify actual integration against accepted S02 before its final plan/prompt.

The existing core link implementation in main.rs writes project.local.json
through config::write_overlay. Its optional overlay reader treats malformed
state as empty. Plugin overrides require their own strict reader and atomic
writer, preserving unrelated entries and rejecting malformed existing state.
Do not reuse that tolerant loader or alter existing core link behavior.

Two concrete interactions need a worked S03 recipe:

- Remote invocation's explicit prepared-cache asset read grant does not cover
  a linked source provider's build assets. Local runtime grants must remain
  explicitly consumer-owned. Resolve whether ignored link state can carry an
  explicit runtime-argument replacement or whether another existing explicit
  host mechanism suffices; never silently grant the linked provider path.
- A new arbitrary consumer may not ignore lykn.plugins.local.json. Existing
  core link relies on scaffolder ignore rules and does not establish them.
  Decide the plugin command's precise ignore-file behavior, tracked-state
  refusal, preservation and error oracle. Do not silently claim a file is
  gitignored merely because the delivered example ignores it.

Unlink must restore the committed package pin/tool-lock/cache selection without
fetching or mutating those bytes. Any ignore-rule maintenance has to be stated
separately from that restoration promise. No direct Git-internal editing,
implicit provider permissions or arbitrary descendant supervisor is proposed.

## Worked direction for the permission interaction

CDC selects consumer-owned optional runtimeArgs on each ignored override
record, alongside its project path. Public link accepts repeatable explicit
--runtime-arg=ARG values; supplying any replaces that command's committed runtime
arguments for the local selection, rather than merging grants. Omission uses
the committed arguments. Re-linking without the option clears a prior local
replacement; unlink removes the record, restoring the committed runtime policy
as well as pin/lock/cache selection. This is the near-assignment public contract,
not implemented behavior or source assignment; verify the accepted S02 parser.

The replacement uses the same accepted runtime parser and strict validation;
unknown/weakening flags fail before state mutation or provider execution. No
provider metadata supplies grants and link never infers a read grant from its
project-path argument. Documentation must show the explicit local build-asset
scope, separately from the remote prepared-cache scope. The source provider
still runs with consumer-root cwd, so relative grants retain that meaning.
An unchanged committed config/lock plus local selection/grants disappearing on
unlink is the direct reversal oracle; test both asset denial and narrow success.

## Actual accepted-source integration preflight

Read against committed bcffe4ce, without inspecting active S02 WIP as accepted:
RunRuntime already parses/normalizes repeatable scoped Deno grants into native
OsString arguments. launch_project canonicalizes separate provider/consumer
roots, selects a live public export, builds with actual LYKN in provider root,
then runs from consumer root with provider config/overlay/lock and explicit
runtime arguments. Preserve that boundary; local grants need no new runtime
authority mechanism beyond the explicit consumer-owned replacement above.

S03 must additionally validate the local package's plugin metadata/admitted
entrypoint/assets, not merely reuse Arc01's ordinary source-export admission.
Use the accepted S01 live-source/asset validators before build and verify actual
built output; do not introduce a second descriptor/code selection or stale
output fallback. A local version may differ, but identity/export must match.

No existing check-ignore/ls-files helper exists in the inspected CLI utility,
config or core link paths. The ignore recipe therefore needs explicit design:
maintain a root ignore rule atomically while preserving existing bytes; detect
and refuse a tracked override file; state whether and how a non-Git consumer or
unavailable Git tool is supported. Unlink should preserve ignore policy, rather
than delete a rule it cannot prove it owns. These are pending near-assignment
details, resolved below without an unconditional new Git dependency or grant.

## Selected ignore recipe and independent applicability review

Root explicitly required ordinary non-repository projects to keep working
without Git. Detect normal worktree indicators through non-following metadata
on ancestor .git entries and explicit worktree environment configuration. Any
entry, including dangling symlink, or metadata error is detected/indeterminate,
not absence. In that case require successful native read-only worktree/tracked/
ignore checks, otherwise named2 before mutation or selected override use. No
custom index parser/tool installation. With no indicators, use prepared root
ignore policy without a Git process or a claim of verified Git status. Preserve
the explicit limit concerning arbitrarily externally configured worktrees.

The shared contract now specifies strict records, canonical stored roots,
replacement/reset behavior, override-before-remote routing, tracked-state
refusal for selected reads as well as mutations, atomic preserved ignore-rule
append before state rename and possible safe ignore-only residue. Unlink
preserves ignore policy and can remove exact orphaned records. No two-file
atomicity or arbitrary-editor CAS claim.

The same approved fresh gpt-6.1-sol/high reviewer read planning41a49267 plus
subsequent classifier steering and relevant accepted bcffe4ce source, without
WIP inspection, edits/tests/network/acquisition. It found the permission direction
coherent within accepted native args/consumer cwd, and endorsed the refined
non-Git classifier with these limits. It specifically required strict schema/
read-time validation and local config/overlay/lock/environment routing, not
remote package policy. This is preflight, not S02/S03 or platform acceptance.
Final binding text and accepted S02 integration still need readiness review.

Final text reconciliation: the same fresh reviewer read both committed texts
at 0d89f675ed905db349ccd5e8a401a1dca047cda9 and found no remaining concrete
design contradiction. It confirmed the operation-specific non-Git support and
unlink-versus-selected-use qualifications. No edits/tests/network/WIP reads.
This completes the bounded public-design check; accepted S02 integration,
actual S03 oracles and source assignment remain pending.

Integration check for the eventual accepted S02 representation: remote runtime
normalization may remove redundant explicit frozen/cached-only flags because
the host inserts them. Do not reuse a cooked remote vector for local routing
if that loses consumer-authored strict flags. Preserve/reparse the original
registration arguments or retain equivalent typed policy; local replacement
and inherited arguments must keep their explicit meaning under the Arc01
provider-owned config/lock. This is a near-assignment check, not a finding about
active S02 WIP or an instruction to change its current public behavior.

## Actual source admission recipe

Additional accepted-bcffe4ce reads: dist.rs package_exports, validate_plugin,
workspace_packages, live_js_outputs, verify_plugin_outputs and build_project;
config.rs public PackageConfig/PluginMetadata. validate_plugin already owns
kind/schema/scoped identity/exact version, live contained exports and assets.
live_js_outputs already rejects colliding source outputs/generated assets.
build_project runs these before compilation and verifies built exports/assets.

S03 should expose a narrow read-only admission wrapper at that existing owner,
returning the selected normalized built-relative path after the existing plugin
and live-output validations and admitted-key check. Do not copy those rules or
run an extra dist/build solely to obtain a descriptor. It is a proposed small
library/bin boundary adapter, not a claim that this new function exists today;
give any necessary public Rust helper a precise contract/doc comment.

Use that admission before constructing the existing source provider launch.
The actual source build still happens once through the accepted Arc01 path,
with its config/overlay/lock and failure behavior. Confirm this recipe against
accepted S02 before selecting final private symbols/allowlist or issuing CC.

## Stable local candidate integration — still not issued

2026-12-09 source reads against clean bbacd550 while root holds the exclusive
publication lease; no source edits/builds by CDC. PackageProvider currently
stores only remote-normalized arguments after removing explicit frozen=true
and cached-only. Retain a second validated source vector before that removal,
or an equivalent typed representation, for inherited local routing. Do not
reparse untrusted cooked remote output or drop those consumer-authored strict
flags. Selected replacement arguments use the same parser and reject weakening
frozen=false before mutation/execution. Remote policy stays unchanged.

Actual registrations allow only name/summary/provider. The earlier contract's
"link through an alias" phrase was an author error: NAME is the exact registered
command; dependency aliases are pin keys, and no command-alias feature is added.
The shared contract is corrected before assignment, with history retained.

The native local module should own strict local-state reading, Git safety,
cooperative guard and atomic ignored-state/ignore-rule replacement. Keep the
accepted S02 package-store writer intact rather than broadening it into a new
generic transaction subsystem. Apply its proven acquisition-before-cleanup and
preopened-parent ordering to the local writer, with deterministic collision/
precommit/postcommit controls. The shared contract now states nonregular-state
rejection and the local rename/committed-durability outcome explicitly. This is
ordinary near-assignment transaction detail, not a two-file atomicity promise.

Proposed narrow owner adapter: dist::plugin_entrypoint_target accepts borrowed
package root/config/export key and returns the normalized built-relative path
after validate_plugin and live_js_outputs, rejecting absent plugin metadata or
an unadmitted key. It does no build/fetch/write. The name/signature is a recipe,
not an existing API or tested code. Reuse actual launch_lykn_project once, with
the admitted identity/export, provider configuration/overlay/lock and consumer
cwd; local version may differ. Final accepted-S02 source identity, reading
manifest, exact allowlist and test sequence still precede the S03 issue.

The same approved fresh gpt-6.1-sol/high context reviewed planning153fd594
against the relevant exact bb parser, local launch and dist validators. It
found no remaining concrete contradiction in this bounded delta. It confirmed
that explicit source flags must survive remote normalization and that the
admission adapter remains proposed. No edits/builds/tests/network/acquisition;
this is author-readiness support, not registry/source/platform/arc acceptance.

CDC's resumed S03 guide intake, before any dependent Lykn authoring: actual
source worktree .worktrees/0.6.x, branch codex/cli-plugins-packages at bbacd550.
Loaded skills/lykn/SKILL.md1–180 as the wayfinder, then the complete
docs/guides/09-anti-patterns.md1–1117 as the first routed guide, then the rest
of SKILL through861 and the complete docs/philosophy.md1–465. Subsequent scoped
reads: guide00 Modules/Control Flow811–1055; guide01 ID07–09,219–339;
guide02 ID06–10,200–334; guide10 ID01–03/08–14/22–26,1–162/250–364/482–559;
guide15 ID04f–i/04d–e,237–517/584–678; complete Deno12 runtime and guide14
No-Node boundary. This is the actual new read order, not a retroactive repair
of S02's intake chronology. It supports named ESM/type boundaries, pure library
versus terminal CLI, source-only output, normal Lykn wrappers, workspace-owned
imports/locks and explicit scoped grants. No Lykn DSL tests are currently
planned; guide16 remains conditional before any such authoring. No whole-corpus
or final S03 author-readiness claim is made by this list.
