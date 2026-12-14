---
project: project03-language-evolution
arc: arc01-compiler-semantic-integrity
slice: slice23-guard-aware-match-usefulness
status: closed
planned-release: unassigned
related: [project11-adt-research]
---

# Guard-aware native match usefulness

## Accepted task candidates — 2026-12-14

All four GU rows are independently reproduced in [CDC verification](cdc-verification.md).
Source `115eb9a4f0bc14f697a977c67bf594ec0d8e7d44` and Book
`28643306cee56cd3151fd4149928359ecc6abdbf` are committed and clean in their
dedicated worktrees. The canonical [close](closing-report.md) and
[retrospective](cdc-retrospective.md) complete this one-slice endpoint.
Full independent make passes2068 Rust/1711 corpus(+76steps)/485docs;
Book fences3/3, real native outputs/negative and actual in-app reading pass.
Source/Book integration and publication, wider candidate scope, arc/project
acceptance and designated human/edition gates remain pending. No next slice
is opened. Opening and refinement records below remain history.

Operator on 2026-12-14 authorized the first implementation opening from the
cross-project ADT sequence in Autonomous Mode, with CDC Sol 6.1 High and CC
Luna 6 High. Endpoint: this one bounded slice, native guarded prior-row
usefulness and paired Book chapter 10 §4. Stop after its close or a concrete
unresolved gate. No source/Book integration, push, publication, release,
remote CI or additional planning push is authorized.

## Preflight and ownership

- Source: `/private/tmp/lykn-p03-a01-s23-source`, dedicated branch
  `codex/p03-a01-s23-guard-usefulness`, initially clean exact
  `7fb021a320762b9cfc7059081071ae29d6b7d015` (release/0.6.x).
- Book: `/private/tmp/lykn-p03-a01-s23-book`, dedicated branch
  `codex/p03-a01-s23-guard-book`, initially clean exact
  `c76ab7102edd63fbdada648d5b9f1687f030c7dd`.
- Planning: canonical `.worktrees/planning`, branch `planning`, opening HEAD
  `93e93f97`; preserve unrelated untracked Project09 evidence and unpublished
  history. Parent root is read-only for these paths.
- CC owns source/Book mutations and exact-path local commits. CDC owns open
  set, independent review, parent/bubble-up amendments and planning close commit.
  Mutation ownership transfers back to CDC after CC returns.
- Two contributors: distinct CC implements; CDC independently reproduces in
  `cdc-verification.md`. Root supplies actual in-app rendered Book observations.
  Retrospective mandatory; no arc/project acceptance is implied.
- Gates: focused real tests; native CLI fixture/output replay; `make check`;
  focused Book lisp fences, real mdBook render, actual reading and negative
  Book coverage witness. Rust1.97.0, real Deno2.9.6, isolated writable caches.

Root's read-only preflight built the exact release CLI and replayed frozen
Project11 fixtures: guard-fallback falsely warns 4:3 but prints `fallback`;
guard-only rejects missing Filled; duplicate warns and prints `first`.
Structural-wildcard separately warns/prints `other`; structural-only compiles
then throws. These identify scope, not candidate acceptance. Original audit
remains pinned to 904b13a5.

## Contract and route

`analysis/match_check.rs` already carries guarded flags and excludes guarded
clauses for coverage; usefulness ignores them. Correct prior-row selection:
earlier guarded rows cannot guarantee coverage. Still test a current guarded
row against earlier unguarded coverage. Preserve warning severity/message/span
and incomplete-match errors. No truth evaluation, public API/model, registry,
lowering, parallel public analyzer, dependencies or reader grammar changes.

Recommended shape: iterate rows with index, keeping a private prior matrix of
unguarded rows only. Check every current row, then add it only if unguarded.
This avoids recreating/copying every prefix. Private mechanics are CC discretion.

Tests distinguish guarded→unguarded and guarded→guarded continuation from
unguarded→guarded genuine subsumption; preserve duplicate warnings and guard-only
rejection. CLI runtime proves the false guard reaches fallback. Do not suppress
the usefulness pass or skip checking current guarded rows.

Book §4 becomes a runnable source walkthrough: define ADT/value; false guard
then same-constructor fallback; actual output; fully defined guarded-only
negative witness; authentic unguarded duplicate warning. Preserve short pacing
and wildcard alternative, lisp fences and Lykn-only user commands. No structural
§5 edit or wider native-position guarantees.

Root's final readability direction within iteration02's local-package setup
obligation: the Book base has no consl installation passage, so §4 includes a
short link to the published source pin's
`https://github.com/lykn-lang/lykn/blob/7fb021a320762b9cfc7059081071ae29d6b7d015/lib/consl/README.md#local-package-resolution`.
The heading exists at source line58. Reader review checks the rendered link;
no second Book file or source tooling change is opened.

Held separately: structural warning/open fallback enforcement (remaining
Project11 candidate), traversal, Boolean domain, nested precision, payload
typing, nominal/modules, S09 public owner/case work, CI-04/05 and existing
ADT/Book/human obligations. Their original scope is retained.

Artifacts: `artifacts/` holds exact fixture outputs, gate logs and intake/readback
for reproducibility. No new harness/helper. Generated output stays ignored under
target/. All research/helper/orchestration/validator/evidence-processing/JSON/
command construction logic must be Lykn; native direct CLI/simple lifecycle is
allowed. No Python execution is permitted; no parity exception.

Current assignment: `cc-prompt-iteration02.md`, 2026-12-14, root-resolved Book
doctest import/eval limit. Keep explicit consl imports and observed output in
prose/blockquote; the real lisp fence route proves compile-string behavior,
while exact native local-package execution proves output. Preserve failed
output-fence receipts and link/route the existing tooling finding. No tooling
fix or dependency is opened. Two of five refinements used; prior prompts remain.

Assignment history: initial `cc-prompt.md`; iteration01 early Book draft review:
the draft Lunch match appeared inside a bind, outside current native traversal;
the correction moves the authored example to the direct checked boundary,
retaining source scope and all gates. No source algorithm concern was found;
source acceptance remains pending independent/full validation.
Five-refinement cap.
Report first unresolved substantive failure or policy/scope conflict. Exit:
all four ledger rows independently reproduced; local source/Book commits and
planning close; clear task-only state.

Author readiness: source symbols/existing tests, pinned Book §4/adjacent sections
and scoped guidance inspected. Algorithm and ordering/error oracles distinguish
suppression or guard-skipping mistakes. Rust AP-04/AP-08/AP-58 and testing
application are explicit in prompt. No consequential choice remains unresolved.
