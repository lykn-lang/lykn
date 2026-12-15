---
project: project08-maintenance
slice: slice05-formatter-layout
version: "1.18"
status: closed
planned-release: null
depends-on: []
---

# Readable, stable formatter layouts

Primary owner of [GitHub #10](https://github.com/lykn-lang/lykn/issues/10).
The formatter fix is on GitHub release `1f538e334` after a rebase merge of
[PR #14](https://github.com/lykn-lang/lykn/pull/14). Issue #10 is completed.
Apply the [programme contract](../project-plan.md) and see
[checkpoint verification](cdc-verification.md).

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

Formatting twice must be byte-stable. Verify raw non-whitespace token
spellings, supported comment text and placement, reader-equivalent structure,
and runtime outcomes. The earlier plan assumed the existing reader exposed
some comments. The release reproduction shows it drops line comments and
normalizes literal spellings. A source-preserving formatter input is now an
explicit prerequisite for layout and write-mode acceptance. Test check mode
exits and no-write behavior, multi-file operation and CLI/config conflicts.
Coordinate accepted examples with P07 authoring and the P02 book owner.

Out: changing Lykn grammar, an arbitrary full formatter rewrite, comment
provenance architecture, or silently reformatting the whole repository. Scope
source changes tightly; corpus-wide formatting needs its own reviewed decision.

## Re-entry and exit

Open source preservation with the scoped recipe and recorded authorization below.
Open layout work after its representative layout decisions and concrete
assignment. Supporting goldens/observations default to `artifacts/` when needed;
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
The current expected bytes are pinned under [the release baseline](#current-release-baseline-and-design-review).
The earlier approved stage pins below retain their historical dispositions.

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

## Current release baseline and design review

Use `release/0.6.x` at `115eb9a4f0bc14f697a977c67bf594ec0d8e7d44`
for this planning refresh. The Operator confirmed the current reviewed
examples as the layout reference on 2026-12-14. Adopt all 17 ported files at
that exact revision for default-width expected bytes. The [baseline packet](artifacts/release-formatter-baseline.md)
records the file paths and hashes, the source and package decisions since the
scoped-let packet, and the real formatter and runtime replay. Use
`recursive-functions.lykn` as a supplemental control for multi-clause heads,
array destructuring, and literal and structural match cases. Include the
verified [long-template reproduction](artifacts/release-formatter-baseline.md#long-icu-template-specimen)
as a supplemental preservation control. The i18n draft illustrates
line breaks in ICU selector syntax while retaining a single literal.

### Layout and width policy

| Concern | Recommended policy and discriminator |
| --- | --- |
| Default and override | Use **88 display columns** so the two existing 86-column authored lines can fit. Count the indent and both delimiters. Review the Unicode display-width model with combining and wide characters. Use 60 and 100 as narrow/wide controls; exceed the budget for indivisible tokens and preserved comment text. |
| Configuration | Use `lykn fmt --line-width N` over `fmt.lineWidth` in the nearest `project.json` found from the invocation directory, over the built-in default. Reuse existing project-root discovery. Keep `project.local.json` import-only. Require a positive integer and an explicit configuration diagnostic before writes. Decide the exact diagnostic and overflow behavior in the implementation recipe. |
| Function and value grouping | Keep `(func name` together. Keep short `:args`, `:pre`, and `:returns` values with their labels. Use the concrete issue fixture and authored examples to decide where short `:body` values stay on the label line and where a body starts below its label. Preserve the approved standalone `async` wrapper, with the complete function indented under it. |
| Binding and control boundaries | Use the scoped sequential binding group in collection folds, the nested groups in goal planning, the pipeline in record queries, and the `try`/`finally` layout in message channel. Include a typed/destructured binding control. Keep comments between entries and keep callbacks and seed values visibly aligned with their sibling arguments. |
| Imports and package calls | Include the explicit `@lykn/consl` import and alias, colon calls, and an existing guide excerpt with `log-lines` or `log-lines-with`. Preserve token spelling, call boundaries, evaluation order and the distinction between conditional branches and sequential statements. |
| Long strings | Wrap the call and its keyword arguments around a literal. Preserve bytes within quotes, including authored ICU selector line breaks, literal spaces, escapes and text newlines. Permit an indivisible long literal to exceed the width budget. Use both the selector-break specimen and an uninterrupted prose control. |
| Modes | Preserve stdout preview, write mode and read-only check mode. Retain the existing read-only check precedence when both write and check are supplied unless the Operator prefers to reject the combination. Validate configuration before formatting any file. Keep malformed or unsupported inputs untouched. |

On 2026-12-14 the Operator approved the **88-column default** and the
override order of CLI over nearest project configuration over default.
The pinned example approvals settle the reference corpus. FL-01 remains
open for the width measurement details and representative layout decisions
the examples do not settle.

### Recommended implementation and verification order

1. Start with a formatter-only lossless view based on the canonical lexing
   rules. Preserve raw token spellings, supported semicolon comments and their
   attachment, including leading notices, in-list comments and trailing
   comments. Exercise comment-only files, mixed Unicode and escapes, raw
   `#a`/`#o` and radix spellings, quote prefixes, and LF/CRLF and EOF cases.
   Use the exact release block and datum probes to define conservative
   no-write diagnostics where the reader cannot reliably handle the input.
   Keep full compiler comment provenance, lint suppression and JS-emission
   retention with [DD-62 for 0.7.0](../../project02-language-toolchain-alignment/arc14-comment-retention/arc-plan.md).
2. Apply the approved grouping and width rules to that source-preserving
   input. Compare all 17 current source files against the default-width
   expected bytes. Also start from deliberately poorly laid-out scratch
   specimens for the original issue and the newer forms so the comparison
   proves that formatting actually improves layout. Compare the long ICU
   example's native output before and after formatting and assert literal
   bytes separately. Manually review differing output and check byte
   idempotence at each selected width.
3. Verify the public CLI modes, help and project configuration. Re-run the
   existing ported and recursive integration suites on authored and formatted
   scratch copies with the real staged `@lykn/consl` package. Compare
   normalized reader structure separately from raw token/comment preservation.
   Run the full `make check` gate and independently assess the exact
   candidate. Use the runnable record-query pipeline for thread alignment;
   the legacy threading script still has its separate baseline runtime defect.

## Current execution preflight

On 2026-12-14 the Operator requested the i18n commit and opened #10 in
Autonomous Mode with the existing selections. This dispatch runs through
implementation, independent review and local evidence for the first
source-preservation checkpoint. The later layout and width increment
requires its representative layout decisions and separate assignment.

| Role | Operator selection and ownership |
| --- | --- |
| CDC | Sol 6.1/high for design, scoped planning commits and acceptance reconciliation. |
| CC | Luna 6/high, sole writer in `codex/lykn-10-formatter-layout` at `/Users/oubiwann/lab/lykn/lang/.worktrees/issue10-formatter-layout`. |
| Independent reviewer | Separate Luna 6/high context, reads the committed candidate and runs checks in an isolated checkout. |

Source parent `9f0623ba2f389b4b49b2686851cc50c6523d775e` is the clean local
`release/0.6.x` commit with the reviewed multiline ICU example and guide.
The 17 approved golden files match the earlier pin at `115eb9a4` byte
for byte. Planning and evidence use `.worktrees/planning` on `planning`.
The [CC assignment](cc-prompt.md) carries the concrete recipe and
required-reading/readback contract. The checkpoint covers FL-P1 and FL-P2
and supplies the preservation component of FL-03. No integration,
publication or external mutation is included.

**Readiness.** The canonical lexer already owns comments and token boundaries.
Its normalized values alone lose the information reproduced in the
[baseline](artifacts/release-formatter-baseline.md#observed-baseline).
Borrowing UTF-8 source ranges reuses its grammar. Preserving top-level trivia,
opaque forms and comment-containing bodies resolves the temporary layout
boundary. Tests require a useful transformation of ordinary forms, round-trip
source and runtime evidence, and no-write failures through the normal CLI.
The canonical `make check` gate and independent verification apply to source.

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

### Preservation correction and accepted checkpoint

[Iteration 01](cc-prompt-iteration01.md) corrects mismatched line endings
when the live CLI wraps an overlong CRLF form, and strengthens the long-LF
test so a terminal newline alone cannot satisfy it. CDC and the independent
reviewer reproduced the mixed result at `b1a71651`. The starting tree is
identical at `a6fa00b9`, with the two commit trailers made contiguous.

The accepted source-preservation candidate is
`0885e44976a65ef75ca85917d0df4cecf60b24fc` on the local task branch. The
[verification record](cdc-verification.md) reconciles the CRLF repair,
real CLI tests, full gate and formatted runtime replay. FL-P1 and
FL-P2 are complete. FL-03 stays open against the final composed layout.
The next assignment needs concrete layout decisions and examples for
label/value placement, especially short versus block `:body` forms,
plus the approved width configuration path.

## Layout and width execution

Iteration 02 starts at accepted source `0885e44976a65ef75ca85917d0df4cecf60b24fc`
on `codex/lykn-10-formatter-layout`. Each of the 17 pinned goldens is
byte-identical at this base and the confirmed corpus revision `115eb9a4`.
Sol 6.1/high coordinates distinct Luna 6/high implementation and independent
review contributors. The default is 88 display columns. An explicit CLI width
wins over the nearest project configuration, which wins over the default.
Fitting authored multiline layouts are retained and eligible overwide source
is reflowed with source-preservation checks. The candidate must pass the real
CLI corpus comparison, transformed controls, the 19 runtime cases on
formatted copies, the exact i18n output comparison, and `make check`. Task
commits stay local pending a separate integration decision.

## Current release route and issue closure

The GitHub issue remains open. Release `d5dba507541ceca8a9615d9040c53ef8338bbe6b`
registers the native handler added by `af817e59`. CDC built the exact release
CLI. The short placeholder reproduction compacts, but the same function
with `(return data)` still explodes its name and labels, and help has no
width option. The 17 golden sources are byte-identical at this release tip.
[Iteration 03](cc-prompt-iteration03.md) tracks bringing the source work
through the registered native handler and verifying the release-compatible
result before closing the ticket.

[Iteration 04](cc-prompt-iteration04.md) records independent width and
indentation failures and the canonical lint failure on the initial
layout candidate. The correction is scoped to the renderer during the
native transport. The 17 default-width and runtime checks passed on the
initial build, so those remain regression gates.

[Iteration 05](cc-prompt-iteration05.md) addresses a second-pass discrepancy
on the real 60-column goal-planning golden. The full gate, exact default
corpus and default runtime replay passed on the native candidate.

## Release closeout

Independent review accepted `12f844a190bcad48e777af8337f8a4f67bfae4d2`.
[Verification](cdc-verification.md#native-layout-and-width-verification)
and the [retrospective](cdc-retrospective.md) record the real 17-file
checks, complete test gate, two-width runtime replay, and exact merged
tree confirmation. PR #14 was rebase-merged to `release/0.6.x` and
GitHub closed issue #10 as completed.

## Bind data layout follow-up

The Operator-approved hanging layout for expanded array and object
literals in a named `bind` is complete on local `release/0.6.x` at
`60242f34`. The [follow-up verification](cdc-verification.md#bind-data-layout-follow-up)
records exact example reproduction, all 26 surface checks and identical
generated JavaScript for both approved example changes.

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

- 2026-12-14 v1.10. Pinned the Operator-confirmed, post-scoped-let and
  post-consl Project 10 corpus at `115eb9a4`, incorporating Project 09
  Arc08 Slice05's source review and the newer compiler baseline. Refreshed
  #10 reproduction, made source preservation an explicit technical
  prerequisite, and proposed width/configuration and verification policy.
  Added the Operator's long ICU string case with the exact-output control.

- 2026-12-14 v1.11. Recorded the Operator-approved 88-column default and
  override precedence, the committed ICU example, and the Autonomous Mode
  source-preservation assignment at the clean task base.
- 2026-12-14 v1.12. Recorded independent acceptance of the safe source
  formatter increment after the isolated CRLF repair and complete checks.
  Preserved the original and corrective assignments and the later layout gate.

- 2026-12-14 v1.13. Authorized the layout and width checkpoint and linked
  the bounded implementation and independent verification assignment.

- 2026-12-14 v1.14. Recorded the current release routing change and the
  Operator’s conditional request to close the live issue after verification.

- 2026-12-14 v1.15. Recorded the concrete layout and lint corrections
  required before accepting the release-compatible formatter.

- 2026-12-14 v1.16. Recorded the narrow-width fixed-point regression
  discovered by replaying the actual reference corpus.

- 2026-12-14 v1.17. Closed the slice after independent acceptance,
  GitHub CI, rebase integration and verification of issue closure.

- 2026-12-14 v1.18. Closed the verified local follow-up for multiline
  bind data layout and the two approved examples.
