---
project: project03-language-evolution
arc: arc23-local-type-derivation
status: active
version: "1.2"
planned-release: unassigned
---

# Local type derivation and callable evidence

[S01](slice01-definition-boundary/ledger.md) accepted on 2026-12-27.
The [repair order](slice01-definition-boundary/artifacts/repair-order.md) starts
with S02a. Verify eligibility before changing body selection. The
original ten sources are regression controls. Do not require that
previous failures stay broken after a repair.

Make a checked function readable at its definition. A named function and
a saved closure with equivalent written evidence must agree on the result,
selected operation and diagnostic. A later caller cannot change a definition.
When several types fit, explain the missing fact at the smallest useful span.
An optional editor suggestion must meet the actual return contract.

## Inputs and delivery

Start on [249ab927 and Book 10e5135](../arc21-lexical-composition/release-249ab927.md).
Required constructor lists, lexical operation imports and the typed retry
control are usable. [Seven findings](../arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/compiler-intake.md)
bound the gaps. Use [Duncan's decisions](../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/source-review.md)
and the original fixtures. GC-04 A2 is a downstream test, so waiting for
its completion would be circular. The first user-visible repair is the
named retry reader and its closure in S02. S01 supplies its executable oracle.

## Slices

| Slice | Deliverable and prerequisite |
| --- | --- |
| [S01](slice01-definition-boundary/slice-plan.md) | Pin the definition boundary and reproduce CSEL and NJON with explicit, conflicting and declaration-polymorphic controls. Establish the shared classification for S02 and Arc24. |
| S02a | Consume S01. Isolate eligibility for a direct local function returning an applied type. Vary only the lexical operator import, generic neighbour and real reference to the reader. Preserve true escapes and shadowing. Correct the narrow prerequisite needed by NJON, with an ordinary producer as a control. |
| S02b | With eligibility established, check named and closure bodies before emitting `>>=`. Exercise CSEL, NJON, the broad `:object` control, explicit closure and saved reader. Make the Book comparison runnable once proven on every route. |
| S03 | Use S02 selection to test BLOS and residual APNG independently. Preserve an unrelated stable owner across intervening closure construction or a generic neighbour. Invalidate real writes, mutable escapes and shadowed evidence. |
| S04 | Feed ordinary nominal payloads to generic applications locally (LBDG), then through clean provider and consumer installations (IBDG). Verify provenance across aliases, different owners with identical shapes, stale interfaces and wrong fixed slots. |
| S05 | With S04 payloads, derive checked fielded constructor signatures (TCRF). Compare direct, stored and imported references in generic `map-error`, including wrong arity, wrong reason and cause identity. Keep zero-field values separate. Return evidence to GC-04 A2. |
| S06 | Use the same signature representation for `(:-> (:number) :string)` and the exact `:function` alias. Keep the bare callable guard, `:returns` and threading distinct. Verify reader, formatter, declarations, exports and diagnostics. |
| S07 | Extend local return evidence into the existing opt-in assistance only for proven shapes. Recheck candidate edits and guard against NaN, divergent branches, mutation and effects. No parameter synthesis, new default edits or changes to explicit contracts. |
| S08 | Replay the complete local and imported comparison and negative controls. Audit API impact, runnable surface examples, guide-only use, Book and remaining findings. Pass verified evidence to Project21, Project11 and Arc24. |

## Engineering and acceptance

S01 exposed two different failure stages. On 249ab927 the native
`collect_callable_signatures` checks shadowing and escape before
`check_callable_bodies` runs. See `crates/lykn-lang/src/analysis/parametric_construction.rs`.
The escape analysis handles a generic neighbour conditionally, and
unsupported forms can independently make the shadowing scan conservative.
Isolate both before attributing the named reader failure to either.
For the compact closure the native checker succeeds and emission fails.
Preserve the invariant check in `emit_fp_call` in
`crates/lykn-lang/src/emitter/forms.rs`. Neither broadening every
callable signature nor selecting a fallback in code generation is sound.

Use one checked selection per call and a lexical binding identity. Retain
owner, substitutions, fixed slots and evidence origin through lowering.
Avoid a second inference algorithm in the formatter or emitter. Compare
native check, native checked and stripped compile, Public and browser.
Track the module compiler separately for imported cases. Check successful
runtime values, once-only effects, declaration shape and static errors.
A missing runtime execution after a rejection is not a passing execution.

Open each later slice against the latest accepted input. Split a local
repair from its imported extension if necessary. Use dedicated task
worktrees, Luna 6 High CC and independent Sol 6.1 High CDC, with the lead
owning integration. Recheck upstream before commits and promotion. Use
only rebase or fast-forward. Require applicable full gates, the 120 KiB
browser budget, unchanged unused cost, fresh consumers, Book checks and
exact hosted checks on integrated revisions. Preserve failed evidence and
reopen affected [ledger](ledger.md) rows on drift. Keep runtime helpers,
general inference, partial syntax and package publication out of this arc.

## Version history

- 2026-12-27 v1.2 — Accept the S01 definition contract and independent baseline. Keep LD-02 through LD-08 open.

- 2026-12-27 v1.1 — S01 separated S02 eligibility from body checking to avoid depending on later APNG work.

- 2026-12-27 v1.0 — Open the arc after the applied comparison and integrated return assistance.
