---
project: project21-functional-composition
arc: arc02-generalised-composition
status: active
version: "1.0"
---

# Generalised composition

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

## Next increment after S01

The [comparison](slice01-context-and-dispatch/closing-report.md) supports
[lexical opt-in and owner selection](slice01-context-and-dispatch/artifacts/selection.md)
for review. Keep that choice open. Start with the
[isolated callback discrepancies](../../project03-language-evolution/artifacts/composition-evidence.md)
in Project03, beginning with scalar forwarding. Once the language boundary
is approved, test one scope with three owners and fixed non-payload slots
before changing any module metadata. Require the same spelling across
all three in that scope. Then test imported evidence and the consumers.
