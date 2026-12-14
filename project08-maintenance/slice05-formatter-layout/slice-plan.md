---
project: project08-maintenance
slice: slice05-formatter-layout
status: planned
planned-release: null
depends-on: []
---

# Readable, stable formatter layouts

Primary owner of [GitHub #10](https://github.com/lykn-lang/lykn/issues/10).
Planned; apply the [programme contract](../project-plan.md). No CC assignment.

## Useful result and design gate

Format surface functions without needlessly separating the function name or
keyword labels from short values. The original example, with a concrete body
such as `(return data)`, remains a paired before/after acceptance fixture.
The issue's retest at 2d0470ea confirms the layout and missing width option.
Broad formatter mentions in DD-20 and
[P07 Arc03](../../project07-core-library-research/arc03-findings-and-integration/arc-plan.md)
were indirect; this slice is the actual delivery owner.

Before implementation, CDC proposes representative layouts for Operator review:
compact forms under width, function heads, :args/:returns/:body pairs, long or
nested values, multi-clause functions and comments. Decide default width,
config/CLI exposure, precedence, invalid-width diagnostics and unavoidable long
tokens. A configurable threshold is part of the requested outcome; omitting it
requires an explicit issue/Operator disposition, not an unnoticed scope reduction.
Do not invent a setting name before inspecting existing formatter/config APIs.

## Scope, verification and compatibility

Deliver agreed grouping/width behavior end to end through default formatting,
write and check modes, help/config documentation and representative guide forms.
Check deterministic golden examples at default/narrow/wide widths, long strings,
Unicode columns, mixed syntax, nested comments, macro forms and file endings.
Golden changes require manual review, never automatic acceptance.

Formatting twice must be byte-stable. Reader-equivalent structure and runtime
controls must prove no semantic/token/string/comment changes. Retain comments
that the supported reader already exposes; missing comment support must be
explicitly routed without making this a full provenance redesign. Test check
mode exits and no-write behavior, multi-file operation and CLI/config conflicts.
Coordinate accepted examples with P07 authoring and the P02 book owner.

Out: changing Lykn grammar, an arbitrary full formatter rewrite, comment
provenance architecture, or silently reformatting the whole repository. Scope
source changes tightly; corpus-wide formatting needs its own reviewed decision.

## Re-entry and exit

Open implementation only after layout/width agreement, source-guided recipe and
sizing. Supporting goldens/observations default to `artifacts/` when needed;
product goldens belong in the source test home. Exit requires all [FL rows](ledger.md),
independent golden/idempotence/semantic and required full-gate review, docs and
affected authoring/book handoff. No claim of fresh runtime validation is made here.

## Reference examples from Project 10

[Project 10](../../project10-surface-examples/project-plan.md) owns the
LFE-derived, runnable example sources and their hand-reviewed default layout
under `examples/surface/`. Use its first accepted examples to review layout
choices and its final source revision as the shared default-width reference.
This slice retains the original issue fixture, varied-width cases and formatter
test wiring. Source behavior and provenance verification belong to Project 10.
Use real formatter output on scratch copies to compare to the authored files.

The first approved set is the local task branch
`codex/project10-surface-examples` at
`256a11fa993d11cf66654225fadef647913f4241`. It supplies
`examples/surface/fizzbuzz.lykn`, `examples/surface/church-numerals.lykn`
and `examples/surface/factorial-cli.lykn`. The [pinned paths and hashes](../../project10-surface-examples/arc01-core-language-lessons/slice01-starter-examples/artifacts/layout-review.md#approved-golden-source)
record the accepted expected bytes. Compare actual formatter output to them
when #10 implements its reviewed layout policy. Width behavior and test
wiring still belong to this slice.

The second approved set adds geometry and units, collection folds, the
scripted guessing game and native in-memory record queries. Its local pin is
`9be05b5fac0b6baf5cfa204ca99512560b3863cc`. The
[second set paths and hashes](../../project10-surface-examples/arc01-core-language-lessons/slice02-data-and-collections/artifacts/layout-review.md#approved-golden-source)
identify the accepted bytes and bring the corpus to seven references.

The third approved set adds closure objects, account transitions, the
short-circuit macro and goal planning. Its local pin is
`80fe82097e211a8db8aefca6ca54f0c012f8cb84`. The
[third set paths and hashes](../../project10-surface-examples/arc01-core-language-lessons/slice03-state-and-macros/artifacts/layout-review.md#approved-golden-source)
identify the accepted bytes. This pin contains all eleven approved core files.

The Project 10 task branch was rebased onto the linear release tip
`9e67f980`. The accepted source sets are byte-identical. Their equivalent
commits on the rebased branch are `1a5acb9a` (starter), `ba819705`
(data and collections), and `fa4a7132` (state and macros). The original
pins above remain the historical acceptance references.

The fourth approved set adds sequential and concurrent Fetch, the message
channel and the message counter. Its local pin is
`6d71fa0c6687bd684b8ea53789678a5dad0ad79a`. The
[fourth set paths and hashes](../../project10-surface-examples/arc02-host-idioms/slice01-fetch-and-message-channels/artifacts/layout-review.md#approved-golden-source)
identify the fourteen-file approved corpus. An async wrapper opens on its
own line, with the complete function indented beneath it.

## Parallel handoff for Project 09

**First executable result.** Get agreement on representative layouts and
default/configurable width behavior. Use the issue's concrete function and
a small set of long, nested and commented controls to make the proposed
layout reviewable. Then deliver the selected formatting changes and the
existing FL ledger checks.

**Likely ownership.** `crates/lykn-cli/src/formatter.rs`, focused formatter
tests and the affected CLI/docs surfaces. Keep token and reader semantics
stable. Test widths, grouping, byte idempotence and the check/write modes.
Manually review goldens. Preserve existing formatting across unrelated
trees. Assign shared CLI/config wiring to one owner if it overlaps with #11.

**Project 09 handoff.** Supply the chosen width policy and a before/after
example representative of larger browser modules. This lane is independent
of the port feasibility decision and of #9. Suggested task branch
`codex/lykn-10-formatter-layout`.

## Version history

- 2026-12-13 v1.0: Gave #10 a dedicated layout/width delivery home and policy gate.
- 2026-12-13 v1.1: Prepared the isolated parallel handoff for Project 09.
- 2026-12-13 v1.2: Linked Project 10 as the source of runnable default-width
  reference examples.
- 2026-12-13 v1.3: Recorded the first three Operator-approved golden source
  files and the exact Project 10 source revision.
- 2026-12-13 v1.4. Recorded the four approved data and collections goldens.
- 2026-12-13 v1.5. Recorded the four approved state and macros goldens and
  the eleven-file core corpus pin.
- 2026-12-13 v1.6. Recorded the equivalent approved source pins after the
  Project 10 branch rebase onto linear release history.
- 2026-12-13 v1.7. Recorded the approved Fetch and native messaging set,
  including the Operator's nested async layout.

- 2026-12-14 v1.8. Revisited the goldens at the integrated scoped-let
  release pin. The [golden review](artifacts/scoped-let-golden-review.md)
  records four matching approved files, ten proposed replacements, the
  three new host candidates, and observed formatter behavior. Candidate
  layouts and width policy await the existing review gate.

- 2026-12-14 v1.9. Updated the reviewed collection folds, record queries
  and message channel candidate pins and SHA-256 hashes. The
  [candidate update](artifacts/scoped-let-golden-review.md#reviewed-candidate-update)
  records the sibling-argument, thread-stage, and cleanup-clause layouts.
