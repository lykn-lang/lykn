---
project: project03-language-evolution
arc: arc17-parametric-module-interfaces
slice: slice02-versioned-graph-readers
status: active
version: "0.1"
planned-release: null
---

# Read generic interfaces without evaluating a dependency

[LI-01](../../arc06-adt-modules-and-library-integration/slice01-imported-adt-interfaces/integration.md)
passed independent technical review. Start at `3f20af81` on
`codex/p03-a17-m1` in `lang/.worktrees/p03-a17-m1`. Book `4f85bf6`
is a read-only reference. Autonomous Mode, Luna 6 High CC and separate
Sol 6.1 High CDC. The coordinator owns integration and planning.

Follow the [wire decision](../slice01-interface-contract-and-entry/artifacts/v2-interface-decision.md),
[compatibility matrix](../slice01-interface-contract-and-entry/artifacts/compatibility.md)
and [PT-04](../../../project11-adt-research/arc03-parametric-type-contract/slice04-integration-and-staged-delivery/artifacts/interface-contract.md).
Build pure, internal readers and substitution first. The existing v1 CLI
and compiler must continue to reject v2 before any effects until producer
verification and actual lowering are ready. Do not throw away parameters
to pass a v2 graph through a v1 compiler. No new public package exports,
trusted signatures, mode changes or browser budget changes.

The wire examples scope binder 0 to a declaration but do not fix the
integer width. Use nonnegative JavaScript safe integers for binder IDs,
unique within each ordered declaration list. Keep reference kind,
module and declaration alongside each resolved binder. Enforce the
Source rules for binder names, positional applications, regular
recursion and return-only void. Compare the [ledger](ledger.md) to
actual mixed graphs and same-spelling declarations, with private fields
and callable value exports. See [CC prompt](cc-prompt.md).
