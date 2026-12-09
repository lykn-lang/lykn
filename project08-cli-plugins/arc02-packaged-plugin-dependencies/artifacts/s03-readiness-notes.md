# S03 near-assignment inputs

Preparation notes only; S03 is not issued. Resolve these details against the
accepted S02 source before changing the binding override contract or prompt.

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

CDC proposes consumer-owned optional runtimeArgs on each ignored override
record, alongside its project path. Public link accepts repeatable explicit
--runtime-arg=ARG values; supplying any replaces that command's committed runtime
arguments for the local selection, rather than merging grants. Omission uses
the committed arguments. Re-linking without the option clears a prior local
replacement; unlink removes the record, restoring the committed runtime policy
as well as pin/lock/cache selection. This is prospective design, not an issued
schema or implemented behavior; finalize after accepted S02 parser review.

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
details, not an implicit new Git dependency or permission grant.
