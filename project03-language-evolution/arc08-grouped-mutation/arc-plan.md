---
project: project03-language-evolution
status: closed
version: "0.3"
planned-release: unassigned
depends-on: []
related: [arc05-binding-semantics-and-hygienic-emission, arc07-scoped-let, arc09-binding-discoverability, project08-maintenance, project10-surface-examples]
---

# Grouped mutation

Add `multi-set!` for related property writes and `multi-swap!` for related
cell updates. Both forms run their clauses in source order and use the existing
single-operation semantics. Deliver them through the native and public
JavaScript compilers, source formatter, surface examples, language reference
and skill, and the separate Lykn Book.

## Surface proposal

Each form takes a parenthesized list of one or more clauses. A `multi-set!`
clause contains a property path and value. A `multi-swap!` clause contains
a cell target, updater and any extra arguments that ordinary `swap!` accepts.

```lykn
(multi-set! ((link:href (template "http://localhost:8080/" entry:code))
             (link:target "_blank")
             (link:class-name "code")
             (link:text-content entry:code)))

(multi-swap! ((blocks (fn (:array items) (conj items block)))
              (i (fn (:number n) (+ n consumed)))))
```

The proposed first contract is a statement group with no lexical bindings or
trailing body. The next sibling form runs after the group. Each write becomes
visible before the next clause, and a thrown exception leaves completed
writes in place. A repeated target is allowed and each operation sees the
state reached by the preceding clauses. Compare observable evaluation
order and multiplicity to the exact sequence of ordinary operations,
including effectful target expressions accepted by `swap!`. Trace target and
value/updater evaluation separately. Include a throw after one completed
clause and exercise rejection of unsupported value positions. Preserve the
ordinary write target checks, source spans, allowed shadowing and nested
control-flow behavior. Resolve statement and result-position diagnostics
before issuing the compiler assignment. `let` remains the canonical scoped
binding form.

## Slices

| Slice | Outcome | Required input |
| --- | --- | --- |
| 01 · Contract and compiler parity | Confirm grammar, position and diagnostics, then deliver both forms with native and public JavaScript regressions. Exercise any shipped embedded/browser compiler entrypoints that consume the affected code. | Current scope/dispatch behavior, the ordinary mutation forms, and agreed observables for the paired tests. |
| 02 · Formatter layout | Add hand-reviewed narrow and default-width goldens for both forms, including compact groups, nested RHS/updaters, extra arguments and comments. Verify stable output and equivalent behavior. | Accepted clause shape from S01 and the shipped [#10 formatter](../../project08-maintenance/slice05-formatter-layout/slice-plan.md). |
| 03 · Source examples and Book | Teach both forms in the source reference and Lykn skill and add or update runnable surface examples. Use the Book's chapter 38 anchor configuration and chapter 36 parser updates as the first adoption cases. Review related mutation prose and run the source and Book gates. | Accepted compiler and formatter candidates, exact source and Book pins, and verified example output. |

## Inputs and ownership

Planning inspected the `release/0.6.x` worktree at
`124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb`. The native mutation admission
and emission live in `crates/lykn-lang/src/classifier/forms.rs` and
`crates/lykn-lang/src/emitter/forms.rs`. The public compiler sources are
under `packages/lang/`. Check its actual browser and materialized embedded
consumers when choosing mirror updates. The formatter lives in
`crates/lykn-cli/src/formatter.rs`. Revalidate these inputs at dispatch.

The Book lives in its own repository. Planning inspected its `main` at
`a83053c500fed491f9fe17c513179dd235c55ac9`, including
`src/part8/chapter38/4-render.md` and `src/part8/chapter36/3-parser.md`.
Use the accepted compiler to verify Book changes. Replay the renderer in an
actual browser and the parser on representative input. Include a callback
whose sole body form is grouped mutation in the generated-code checks. [Arc07 Book verification](../arc07-scoped-let/slice03-book-guidance/cdc-verification.md)
provides the established doctest and build route.

Arc08 owns mutation guidance and mutation examples. Coordinate overlapping
edits in `docs/guides/`, `skills/lykn/`, example sources, and the Book with
[Arc09](../arc09-binding-discoverability/arc-plan.md). Coordinate shared
example and golden changes with the [Project10 example owner](../../project10-surface-examples/project-plan.md)
and the [formatter owner](../../project08-maintenance/slice05-formatter-layout/slice-plan.md).
Both arcs can plan independently and compose on the accepted source and Book
tips once their patches are ready.

## Workflow and version history

The Operator selected the existing Autonomous Mode setup on 2026-12-17.
Use OpenAI Codex with GPT-6.1 Sol/high for CDC and GPT-6 Luna/high for separate
CC implementation and independent review. This checkpoint records the arc
plan and [acceptance ledger](ledger.md). Independent Luna/high planning review
confirmed coverage and called out separate target and updater traces. At
implementation dispatch, pin the
dedicated source and Book task worktrees and write the first slice's plan,
ledger and prompt. Use independent slice and arc composition checks and CDC
retrospectives. Release targeting and promotion are separate decisions.

- 2026-12-17 v0.1 — Plan both mutation forms and the compiler, formatter,
  example, source guidance and Book delivery.
- 2026-12-17 v0.2 — Open [S01](slice01-compiler-parity/slice-plan.md) under
  the Operator's explicit Arc08 then Arc09 execution authority. The endpoint
  is independent closure of both arcs. Use `codex/p03-grouped-mutation` and
  `codex/p03-grouped-mutation-book` in the dedicated sibling task worktrees.
  Sol 6.1/high coordinates. Separate Luna 6/high contexts implement and review.
- 2026-12-17 — [Close S01](slice01-compiler-parity/closing-report.md) after
  independent review of the native diagnostics correction. [Open S02](slice02-formatter/slice-plan.md)
  on the accepted compiler and pinned source worktree.
- 2026-12-17 — Open [S03](slice03-examples-book/slice-plan.md) Book-only
  authoring from the accepted compiler while S02's formatter review runs
  independently. The source edits and composition use the accepted S02 tip.
- 2026-12-17 — [Close S02](slice02-formatter/closing-report.md) at
  `5bff3d75`. S03 now owns the source guidance and examples in addition
  to the Book.
- 2026-12-17 v0.3 — [Close Arc08](closing-report.md) at the accepted source
  `edc81976` and Book `0cf05779`, after the checked-statement repair and
  full source and Book gates.
