---
project: project03-language-evolution
arc: arc14-applied-adt-matching
slice: slice02-nested-evidence-guards
status: complete
version: "1.1"
planned-release: null
---

# L3.2 · nested evidence and guards

The Operator opened this slice on 2026-12-21. Use promoted compiler
`b6f4a512` and Book `08118b45`, with the ordinary writable and
`frozen-outer-v2` producer profiles. Autonomous Mode uses Sol
6.1/high for CDC and independent verification and Luna 6/high for CC.
The private branches are `codex/p03-a14-s02-nested-match` and
`codex/p03-a14-s02-nested-match-book`.

## Delivery and checkpoints

1. Start with `Result<Option<number>, string>`. Match all three paths,
   reject an omitted `Result:Ok Option:None`, and reject a wrong type at a
   nested captured field. Demonstrate the full declared family, even when
   the current construction is statically visible. Use authenticated,
   lexically resolved constructor identity, instantiated field types,
   simultaneous slot substitution, and product-aware row handling.
   Include regular recursion, several field positions, shadowing, and
   conservative unknown nested data. Unfold recursive applications only as
   needed by the finite pattern frontier.
2. Verify failed guards after the nested checkpoint. Guarded rows
   contribute no guaranteed coverage. A failed guard must fall through
   in source order and a later arm must see current fields. Preserve
   the pre-guard value of a captured primitive and reject stale concrete
   evidence after a potential write. Verify actual ordinary writes, a
   separately referenced mutable payload under a frozen outer, guard
   exceptions, once-only subject evaluation, arm-local names and normal
   joins. Preserve the defensive runtime failure and conservative open
   fallback.
3. Run native check, checked and stripped emission, strict Public, and
   browser routes, including statement, binding, argument, explicit return
   and tail where supported. Compare real staged build/dist behavior with
   workspace behavior, then run `make check` and the pinned browser size
   gate. Record any gate failure and dependency on a
   broader proof contract.
4. Pair Book §§10.3, 10.4, 10.7 and 10.8 with runnable nested and guarded
   examples. Show zero, absence, and reading failure as separate cases.
   Pair a missing inner case with its repair. Use §5.5 as a bridge where
   useful. Run the actual examples, render HTML and EPUB, and inspect
   the lesson in the in-app browser.

Evidence from opaque calls, structural host tags, and unsupported
representations must stay conservative. Broad validation and restoration,
imported evidence, and conditional patterns retain their separate gates.
This slice ends at private verification. Promotion and Slice 03 retain
their own authorization.

## Assignments

- [CC prompt](cc-prompt.md)
- [Ledger](ledger.md)

## Assignment history

| Iteration | Prompt | Disposition |
| --- | --- | --- |
| 01 | [Initial brief](cc-prompt.md) | Established nested proof and uncovered guard and literal controls |
| 02 | [Opaque guard and coverage correction](cc-prompt-iteration02.md) | Closed the named ordinary guard gap and reduced repeated usefulness work. Final replay found a protected scalar regression |
| 03 | [Protected scalar correction](cc-prompt-iteration03.md) | [Independently verified](cdc-verification.md). The 98 KiB gate still held acceptance at this iteration |
| 04 | [Temporary 108 KiB cap](cc-prompt-iteration04.md) | Passed independently and [closed privately](closing-report.md) |

The [verification receipt](artifacts/verification-receipt.md) names the
private candidates, verified compiler and Book paths, and inherited
direct-formal proof limit.

## Version history

- 1.1 · 2026-12-21. Recorded the approved temporary 108 KiB cap and
  closed Slice 02 after independent reproduction of the pinned gate.
