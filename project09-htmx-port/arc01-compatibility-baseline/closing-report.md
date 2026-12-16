# Compatibility Baseline closing report

Arc01 delivered a pinned compatibility contract and a runnable comparator for
the first core port increment. Both slices are closed.

| Slice | Outcome |
| --- | --- |
| [01 Upstream contract](slice01-upstream-contract/closing-report.md) | Frozen core 2.0.11, official SSE 2.2.4 and the downstream application's 2.0.8/SSE 2.2.4 baseline. Independent source reconciliation covers 862 ordinary core declarations, one skipped core declaration and 28 SSE declarations. The inventory preserves the upstream denominator and consumer-specific oracles. |
| [02 Reference and feasibility](slice02-reference-and-feasibility/closing-report.md) | The pinned assets, generated Lykn ESM and generated classic IIFE performed the same GET/fragment and named-SSE interaction in-app. A real Lykn package built and staged and Deno resolved and ran its two entrypoints in a fresh consumer. |

## Composition

- **HB-01 done.** The reviewed release artifacts, source/test mappings,
  compatibility families and downstream application crosswalk define the parity target.
  The SSE source/test commit has identical runtime bytes to the published
  package. Its relationship to the inaccessible registry gitHead is unresolved.
- **HB-02 done.** The official reference and both Lykn delivery forms exercised
  real DOM, HTTP and EventSource against the loopback fixture. The independent
  reviewer ran the comparator against the browser receipt and confirmed that
  changing only the expected fragment caused it to fail.
- **HB-03 done.** The chosen Lykn source and toolchain produced both working
  browser output forms and a staged Deno package. The compiler needed
  expression-form `?` in the callback. The configured Rust 1.97.0 toolchain was
  unavailable, so the native CLI was built with Rust 1.100.1.
- **HB-04 done.** The reviewer reproduced real `lib/htmx` staging,
  both entrypoints, the positive compiled sibling, the missing-sibling failure
  and the three package contribution graphs.

The [independent composition record](crc-verification.md), [ledger](ledger.md)
and [retrospective](cdc-retrospective.md) accompany this close. The
[arc plan](arc-plan.md) preserves execution authorization and the closing
decision. A supplemental [distribution manifest](slice01-upstream-contract/artifacts/distribution-manifest.tsv)
records the SHA-256 of all 32 files in the pinned core distribution and all
eight files in the published SSE package. The original inventory checksums
retain their prior reviewed scope.

## Bubble-up to the project

The compatibility contract and checked feasibility path satisfy the Arc01
roadmap and HT-01. Keep core ESM and an opt-in SSE subpath in the same package
for the planned JSR package, and build classic browser artifacts as the
downstream application delivery target. Core alone excludes SSE. Arc02 may use `.js`
relative specifiers with the current CLI, leaving #11 in its existing
maintenance lane.

Use the pinned source and case index to develop and reconcile executable
comparisons in Arcs02–04. The inventory reviewed the declarations and the
baseline ran a sentinel. Upstream runner execution and equivalent case
replays are owned by those arcs and the Arc05 reconciliation. Arc05 also
owns supported browser versions, declarations, minification, license notices,
the classic global API, and the release disposition of inventoried AMD and
CommonJS forms. The npm-style output's missing SSE export is a fact for
that disposition. Arc06 owns actual downstream application parity. The compiler callback
case is available to Project08 for diagnosis if needed by implementation.
