---
project: project21-functional-composition
arc: arc02-generalised-composition
status: active
version: "1.2"
---

# Generalised composition

2026-12-27 · [Release CI](../../project03-language-evolution/arc21-lexical-composition/release-87359a59.md)
passed at 87359a59. Duncan opened
[GC-04](slice04-applied-composition/slice-plan.md) with LC-04.

2026-12-26 · [GC-03](slice03-imported-composition/closing-report.md)
verified three imported libraries together at 87359a59. GC-04 owns the
applied comparison, teaching and Project11 handback.

2026-12-26 · [Release CI](../../project03-language-evolution/arc21-lexical-composition/release-9bfb6d09.md)
passed. [GC-03](slice03-imported-composition/slice-plan.md) is open
with LC-03 for imported owners and stages on the existing task branch.

2026-12-26 · [GC-02](slice02-three-family-selection/closing-report.md)
passed at 9bfb6d09 on the task branch. GC-03 and LC-03 own the module
boundary. GC-04 owns the consumer walkthrough and the dedicated Book
section on threading, forward composition and contextual composition.

[Project](../project-plan.md) · [Language contract](../artifacts/design.md#shared-language-contract) · [Ledger](ledger.md)

On 2026-12-26 Duncan authorized Arc02 generalisation in Autonomous Mode
after both [S05 promotions](../arc01-reusable-typed-functions/artifacts/release-692c6bdd.md)
passed exact CI. This opens work without claiming a separate human
acceptance of Arc01. The lead owns design, composition, Git operations
and handoff. OpenAI Sol 6.1 High CDC directs OpenAI Luna 6 High CC and
independently verifies, recording `cdc-verification.md` and retrospective.
Planning stays in `lang/.worktrees/planning`. Use the clean dedicated
`lang/.worktrees/p21-a02-composition`, branch `codex/p21-a02-composition`,
from 692c6bdd. No release, publication or public syntax changes implied.

1. [S01](slice01-context-and-dispatch/slice-plan.md) implements the
   smallest executable comparison on the existing language. Require
   separate evidence for runtime behaviour and static rejection.
2. Derive a bounded implementation plan from the results. Project03
   owns changes to callable evidence, interfaces and type-system rules.
   Do not infer a new type-class system from the operator names.
3. Exercise a real Option lookup and Result retry consumer with typed
   error adaptation, imported consumers and a third owner, then verify
   the selected delivery and hand back to Project11. Keep the reducer
   comparison separately queued. It cannot delay the handback.

The requested target is a language-level operation available to libraries.
The endpoint is the generalisation work or a concrete design or ownership
gate. Preserve human review, separate release integration and the existing
120 KiB browser compiler budget. Follow the existing five-pass correction
limit. Work in dependency order. Keep unaffected evidence and open
criteria visible. No Python, Node ecosystem additions or new tooling in
other languages. Reuse accepted Lykn observers with offline compiler bytes.

## Lexical imports · 2026-12-26

Duncan accepted [lexical opt-in and owner selection](slice01-context-and-dispatch/artifacts/selection.md)
after reviewing the [comparison](slice01-context-and-dispatch/closing-report.md).
Use `(import "@lykn/fp" (>>> >>= >=>))` as the working spelling.
The path is a local trial target. No package has been published.
Check individual names, aliases in both directions and module isolation.
The lead owns a private import trial. [Project03 Arc21](../../project03-language-evolution/arc21-lexical-composition/arc-plan.md)
owns compiler work under the same assignment. Start with the
[isolated callback discrepancies](../../project03-language-evolution/artifacts/composition-evidence.md)
in Project03, beginning with scalar forwarding. Test one scope with
three owners and fixed non-payload slots
before changing any module metadata. Require the same spelling across
all three in that scope. Then test imported evidence and the consumers.

The [local trial](artifacts/lexical-imports.md) and its checked module
controls isolate the delivery gap. The operator requested a walkthrough
of library-author examples before deciding on the declaration form.
Keep these proposals distinct from the approved consumer syntax.

## Author review

2026-12-26 · [GC-02](slice02-three-family-selection/slice-plan.md)
opened together with LC-02 from d0ef1e3d. Retain the existing Autonomous
Mode roles. The current assignment ends at those two criteria or a
design decision requiring Duncan. Both Arc22 hosted gates passed.

On 2026-12-26 Duncan preferred the capability on the type itself. He chose a required
`:constructors` list even for a single, simple constructor and ruled out
migration work. [Project03 Arc22](../../project03-language-evolution/arc22-required-constructors/arc-plan.md)
owns the clean syntax break. Preserve earlier trials at their original
revisions. Use the new shape for subsequent owner examples.

Duncan approved this form after the Arc22 review with a third-party type.

```lykn
(type (Result T E)
  :constructors ((Ok :T value)
                 (Err :E error))
  :implements ((>>= and-then)))
```

The checked signature determines which parameter changes. Here E
stays fixed. The same declaration supplies `>=>` automatically.
The [implementation trial](slice02-three-family-selection/cc-prompt-iteration01.md)
requires lexical imports, including aliases, and rejection of duplicate
or incorrect mappings. Package delivery remains separate.
