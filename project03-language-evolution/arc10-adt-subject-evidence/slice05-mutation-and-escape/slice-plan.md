---
project: project03-language-evolution
arc: arc10-adt-subject-evidence
slice: slice05-mutation-and-escape
status: complete
version: "1.2"
---

# Mutation, escape and fresh evidence

2026-12-20 resumption. [S04a](../slice04a-mutation-value-emission/closing-report.md)
resolved [D-2612-MVAL](dispatch-gate.md). Resume using [the revised assignment](cc-prompt-iteration01.md)
on compiler `e699e8ee` and Book `84537149`. The original pins below
identify the pre-repair baseline.

2026-12-20. Follow the [arc](../arc-plan.md), [S04 acceptance](../slice04-same-owner-joins/closing-report.md), [assignment](cc-prompt.md) and [ledger](ledger.md). Start from private compiler `a38dcf43f3c2ada1e8a9efdac53d792500ccfb59` and Book `c084a66e3c4a25b2a27d759dbfb23b66497efc80`. Continue under the operator’s automatic authorization through S06. No publication.

## Contract

Keep unknown, mutated or escaped values out of the closed proof. Validate effects at expression evaluation time, invalidate every affected origin and alias, preserve independent origins and demonstrate a new proved construction re-establishing evidence. A mutable cell read, JS copy, returned object or assertion alone cannot prove an owner. A protected qualified owner and discriminant survive a direct payload-only assignment. Never retain the payload type from construction. Test checked and stripped execution at the boundary, capture and field/receiver effects, reflective escape, join aliases and a fresh local after an escape. No new runtime validation API or general open-JS rule.

List remaining conservative losses and handoffs separately. Reuse the earlier invalidation machinery. Require exact regression cases for any newly repaired effect boundary. Include a cell storing an already bound object and a conditional used directly as a call argument, including the S04 shadow and evaluation order controls. Keep the fresh-construction recovery case independent of any escaped origin. Check direct reset! storage and a mixed conditional with an open alternative too. An open output does not make the branch references disappear. Preserve unrelated shadows and a fresh qualified construction on the other side of the effect. Invalidation is a compiler policy boundary, not permission to mutate a protected runtime discriminant.

## Paired Book

Chapters 10 and 14. Show an actual foreign payload write and later validation, including checked and stripped behavior. Update guide 05, align Chapter 13 only where necessary. Preserve Project11 PA-03/06 and PG-07 as separate owners of generic and imported result contracts.

## Acceptance

Freeze the previous paired corpus and red controls before enforcement. Verify changes against it, including existing rejects, warnings and runnable cases. Check the re-extracted Book and guides, rendered HTML and EPUB, real supported routes, defensive throws and regressions from earlier slices. Record independent acceptance, remaining limits and handoff. Stop for an unsafe migration, a new policy question, or an unresolved serious issue.
