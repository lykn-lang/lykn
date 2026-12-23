# Handoff to M1

Start from the verified v1 graph, explicit file adapter and named
forwarding form in the [integration record](integration.md). Keep
`--type-interfaces` strict and closed. A consumer with only the v1
reader must reject a v2 graph even if its runtime ABI happens to be v1.
Preserve the old no-graph and named v1 controls in the next reader.

Carry the private producer through the v2 lift. It has no public ABI
for the private field owner. A nested field guard in the consumer
cannot assume that owner's token. Require an actual accessible binding
or diagnose the unrepresentable guard. Never expose the internal key
or infer stronger behavior from a structural type. Keep writable v1
fields distinct from the frozen profile.

The local adapter accepts a reproducible checked or stripped v1 product
for nominal identity. M1 still needs to tie profile, assertion mode and
input receipts to each actual producer. M2 owns proof of a helper
return. M3 owns managed compatibility. Neither this work nor the
[review lessons](cdc-retrospective.md) select a runtime package,
approve a new library, or change the existing publication boundaries.
