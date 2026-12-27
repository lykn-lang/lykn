---
project: project03-language-evolution
arc: arc22-required-constructors
status: complete
version: "1.5"
planned-release: "0.6.0"
---

# Required constructor lists

[Language evolution](../project-plan.md) · [Acceptance](ledger.md) · [Impact survey](artifacts/impact.md)

[Accepted locally](closing-report.md) on 2026-12-26 at compiler d0ef1e3d
and Book 5618abd. [Retrospective](retrospective.md) · [Handoff](slice04-teaching-and-acceptance/artifacts/composition-handoff.md).

## Release integration assignment · 2026-12-26

After local acceptance Duncan authorised fast-forward integration,
validation, pushes of the two named refs and waiting for green CI.
The lead owns Git and full checks in lang/.worktrees/0.6.x and Book
main at /Users/oubiwann/lab/cnbb/lykn. Sol 6.1 High CDC independently
checks the integrated result. The Book workflow deploys Pages and
refreshes its rolling EPUB. Keep the local review and release record
separate. Open the LC-02 and GC-02 work only after the two hosted gates
pass. The same Sol CDC directs Luna 6 High CC for the follow-on work.
Planning records stay in lang/.worktrees/planning.

[Both pushes and hosted gates passed](release-d0ef1e3d.md).

## Decision · 2026-12-26

Duncan chose one spelling for every surface ADT declaration, including
the smallest. The type head stays first. A required `:constructors`
clause takes one nonempty list of data constructors. Keep the current
constructor and field grammar inside that list.

```lykn
(type Switch :constructors (Off On))

(type Label
  :constructors ((Text :string value)))

(type (Option T)
  :constructors ((Some :T value) None))

(type (Result T E)
  :constructors ((Ok :T value)
                 (Err :E error)))
```

A single fielded constructor needs both pairs of parentheses. The outer
pair collects the alternatives. The inner pair groups the constructor
name with its fields. The clause belongs to the type even when there
are no parameters and only one alternative.

This is a clean break before 0.6.0. Accept only the new grammar. No
legacy reader, warning period, switch, converter, backwards compatibility
suite or migration guide. Update current first-party sources in place.
Earlier evidence stays attached to the commits that produced it.

## Boundaries

- Change the declaration, leaving calls, constructor values, match
  patterns, qualified names, field types and export references alone.
  Keep checks for owner identity, scope and exhaustiveness. Keep existing
  immutability, runtime behaviour and module representation.
- Recognise a declaration in context. Decode its clause once per
  compiler into the existing ordered constructors with original spans.
  Look for earlier consumers of raw forms before choosing that boundary.
  The ordinary S-expression reader already handles keywords and lists.
- Reserve no new keywords outside this form. This decision adds neither
  `:doc` nor `:implements`. The latter is the leading design for attaching
  a capability to its owner. Decide its contents and how to prove the
  binding separately in [lexical composition](../arc21-lexical-composition/arc-plan.md).
  Do not build a general protocol system here.

## Work in dependency order

| Slice | Work | Completion |
| --- | --- | --- |
| [S01 · Declaration grammar](slice01-declaration-grammar/slice-plan.md) | Trace declaration paths and implement one grammar in native and Public. Cover simple and parametric types, malformed clauses and unrelated forms. | RC-01 and RC-02 |
| [S02 · Modules and generated declarations](slice02-modules-and-generation/slice-plan.md) | Check producer discovery, macro output, generated type forms for imports and fresh multi-file consumers. Exercise browser default and opt-in module entry points within their supported profiles. | RC-03 |
| [S02b · Reader intent](slice02b-reader-intent/slice-plan.md) | Preserve literal origin for structural list checks in both compilers. | RC-02 extension |
| [S03 · Tooling and first-party code](slice03-tooling-and-consumers/slice-plan.md) | Check formatter, diagnostics and binding roles. Update active libraries, tests, embedded source strings, runnable examples and reviewed snapshots. Rebuild from clean inputs. | RC-04 |
| [S04 · Teaching and acceptance](slice04-teaching-and-acceptance/slice-plan.md) | Update the Lykn skill, guides and Book. Exercise examples, review source shape with Duncan and run independent full checks on the complete candidate. | RC-05 and RC-06 |

Use one dedicated compiler task branch and a companion Book branch.
Keep each slice independently reviewable. Update any fixtures or library
sources needed to exercise a slice as part of that slice. S03 catches the
remainder. Do not promote a partially updated tree. Rebuild embedded
compiler copies from their source. Use Lykn for any new research tooling.
Use the project's Autonomous Mode review roles and keep failed attempts,
independent checks and the retrospective with the owning slice.

## Sequence and handback

[S01 accepted locally](slice01-declaration-grammar/closing-report.md)
at `494b1cba` on 2026-12-26. [S02 accepted locally](slice02-modules-and-generation/closing-report.md)
at `2400fa8b`. [Duncan's review](artifacts/source-review.md) settled
type-first fields and opened S02b before S03. [S02b accepted locally](slice02b-reader-intent/closing-report.md)
at `4f0a55e1`. [S03 accepted locally](slice03-tooling-and-consumers/closing-report.md)
at `97cf6271` with follow-up ecebfc3f. [S04](slice04-teaching-and-acceptance/closing-report.md)
completed the local checks. The duplicate-name defect remains separate.

[Arc21 S01](../arc21-lexical-composition/release-ac262de0.md) landed at
`ac262de0` with green CI. On 2026-12-26 Duncan authorised Arc22 **S01
only** in Autonomous Mode after that gate. The lead owns design, scope,
Git and integrated checks. OpenAI Sol 6.1 High CDC directs OpenAI Luna 6
High CC and independently verifies each candidate. Record the review and
retrospective in S01. Keep the five-pass correction limit. Use
`lang/.worktrees/p03-a22-constructors` on `codex/p03-a22-constructors`
from the refreshed release and `lang/.worktrees/planning` for records.
The original S01 endpoint was reached. Duncan then authorised completion
of the entire arc in Autonomous Mode with the same roles. Continue from
494b1cba through S02, S03 and S04 with independent verification and a
retrospective for each. Use `.worktrees/book-a22-constructors` on
`codex/book-a22-constructors` from Book main ed248c7. The lead owns
planning, integration checks and Git. Preserve Duncan's source review.
Stop at local arc disposition. No Arc22 promotion, push or publication.

After all six checks pass, resume [Arc21 LC-02](../arc21-lexical-composition/ledger.md)
and [Project21 GC-02](../../project21-functional-composition/arc02-generalised-composition/ledger.md)
on the new declaration shape. Try the owner clause with Option, Result
and a third family. Preserve the consumer's lexical imports. Project11
retains the library and propagation decisions.
