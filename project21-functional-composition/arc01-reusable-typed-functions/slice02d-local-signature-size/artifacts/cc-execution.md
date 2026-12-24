# S02d CC execution

## Input and readback

Loaded the full S02d prompt, plan, ledger, source AGENTS, functional receipt,
S02b ledger and CDC record. Consulted the installed JavaScript/Deno, testing,
collaboration and verification guidance and repository Lykn reference.
The functional pin is preserved in `target/p21-cc/s02d/input` in the callbacks
worktree. It includes the patch, official pinned output and source/CLI hashes.
The [functional receipt](../../artifacts/ls04-functional.md) identifies the
immutable export and 920-entry packet. Patch fdcb5e5c, CLI 5c936c31.

At expander-core.js:3694, :3979, :4574 and :5757 two weak sets distinguish
checked function lowering from generic-owner erasure. A single private map
can retain the distinction. At :4547 local classification already uses one
name-node map and normalizes only recognized annotations. At :5547 fixed
registration maintains the module catalog and removes stale local facts;
local proof must remain separate. At :4580 exact generic specialization
uses synthetic argument facts. Binding.js:52–75 observes executable slots
through the canonical walker. Preserve its private observation, public
results, keyword checks, lexical scope, and quote/kernel handling.
Share only equivalent preparation and lowering. Preserve effects, finite
literal provenance, diagnostics and the four-route behavior.

Baseline pinned 843,202 raw / 389,119 minified / 114,941 gzip, exit 2.
Cap 114,688, 253 bytes over. Functional receipt records 464 local outcomes,
548 earlier records and 16 private controls. CDC recorded 120 four-route
observations and 67 focused JS tests. No native edits or CLI replacement
are authorized for this slice.
