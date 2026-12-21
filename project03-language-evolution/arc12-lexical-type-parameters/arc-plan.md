---
project: project03-language-evolution
arc: arc12-lexical-type-parameters
status: closed
version: "1.2"
planned-release: null
---

# L1 · lexical type parameters

[Closed privately](closing-report.md) at compiler `06cc2343` and Book
`b5bf4d1`. [Promoted with L2](../arc13-local-parametric-construction/artifacts/promotion-receipt.md)
to `release/0.6.x` and Book `main`. The original assignment follows.

Receive [L1](../artifacts/parametric-delivery.md) for
[PA-01](../../project11-adt-research/arc04-local-parametric-adts/ledger.md).
The [accepted binding contract](../../project11-adt-research/arc03-parametric-type-contract/slice02-type-constructors-and-parameters/artifacts/contract.md)
defines owner identity, proper types and regular recursive applications.

Start on compiler `ee48ef22` and Book `c711761` after L0 promotion.
Deliver [one paired slice](slice01-declaration-resolution/slice-plan.md).
Use private branches `codex/p03-a12-lexical-types` and
`codex/p03-a12-lexical-types-book`. Hold promotion and publication.

The declaration milestone admits direct, local type declarations together
in a strict source unit. Defer executable generic modules to L2. This
prevents an unchecked constructor from entering a program before the
compiler can verify its arguments. Preserve existing monomorphic programs.
Keep imported evidence, callables, frozen producers and library work separate.

Record real release controls, both compiler routes, format round trips,
browser size, package and Book gates in the [ledger](ledger.md).
Escalate any unresolved language decision, compatibility break or budget
overrun. Keep the existing 90 KiB gzip cap.
