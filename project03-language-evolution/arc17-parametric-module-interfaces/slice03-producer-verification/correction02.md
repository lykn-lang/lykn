# PV-03 correction 02 · match the S02 lookup rule

A producer exports tax-receipt. An importer asks for taxReceipt and
binds it to my-bill. A second importer asks for myBill and forwards
it to Final. S02 uses normalized emitted names for export lookup, while
the Public closure resolver at 8bbb5f3e compares raw spellings. The
lead routing/normalized.lykn reproduces rejection on the first hop.

Apply the existing physical comparison on both defining and forwarding
lookups, including the cycle and cache keys. Preserve the declaration's
original spelling, identity and the local binding's spelling. Retain
duplicate physical-name rejection and exact module/specifier identity.
No ordinary path changes. Add a two-hop regression, keep the old
corpus, check native parity and repeat the independent replay. Reuse
[closure scope](closure-contract.md).

Use Lykn for all authored helpers, scripts, orchestration, validators,
evidence processing, JSON and command construction. No Python execution
is permitted. No Ruby, Fennel, hand-written JavaScript tooling or other
substitute. Use shell only for direct invocations and simple filesystem
lifecycle. Ordinary product code and tests keep their existing languages.
Observe AGENTS.md, the collaboration framework and relevant guides.
Keep failed attempts. No Git writes, network, licence changes, Node,
npm or new dependencies by delegated contributors.
