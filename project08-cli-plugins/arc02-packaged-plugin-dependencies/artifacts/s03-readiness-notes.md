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
