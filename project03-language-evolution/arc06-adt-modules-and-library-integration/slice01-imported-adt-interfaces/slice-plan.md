---
project: project03-language-evolution
arc: arc06-adt-modules-and-library-integration
slice: slice01-imported-adt-interfaces
status: complete
version: "1.0"
planned-release: null
---

# LI-01 · Preserve nominal identity across imports

Read the [assignment](../arc-plan.md), [v1 contract](../../arc04-qualified-adts/slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md)
and [existing producer](../../arc04-qualified-adts/slice12-public-adt-exports-and-declarations/closing-report.md).
The local producer and lexical binding work are available. Use the
existing explicit public type export. Preserve ordinary object imports.

1. Validate the graph without I/O. Keep physical JS names separate from
   Lykn export and local binding names. Version 1 has no generics.
2. Integrate the validated import table before analysis on both compilers.
   Bind existing per-unit identities to original definitions, preserve
   aliases, fields, patterns, TDZ, declarations and actual ESM reexports.
3. Verify real source and emitted bindings in the adapter. Exercise direct,
   barrel, second instance and missing or stale producer cases. Freeze
   inputs at each milestone. Do not run a producer during discovery.
4. Stage the products, check declarations and examples, build the paired
   Book and review independently before handing evidence to M1. Keep
   unrelated API audit, layout experiments and package publication separate.

Use the [ledger](ledger.md) and [CC prompt](cc-prompt.md).
