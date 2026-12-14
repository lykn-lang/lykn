# CC execution intake — P03 Arc01 S23

Date: 2026-12-14. This record was prepared before source or Book edits.

## Assignment and state

- Assignment: `project03-language-evolution/arc01-compiler-semantic-integrity/slice23-guard-aware-match-usefulness/cc-prompt.md`, read from the canonical planning worktree at its opening state. Current slice-plan and ledger were also read in full; the assignment remains GU-01…GU-04, planned release unassigned, endpoint this slice only.
- Source: `/private/tmp/lykn-p03-a01-s23-source`, branch `codex/p03-a01-s23-guard-usefulness`, clean at `7fb021a320762b9cfc7059081071ae29d6b7d015`.
- Book: `/private/tmp/lykn-p03-a01-s23-book`, branch `codex/p03-a01-s23-guard-book`, clean at `c76ab7102edd63fbdada648d5b9f1687f030c7dd`.
- Planning: `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch `planning`; CDC owns parent plan and ledger changes. This CC writes only this intake artifact and its eventual `closing-report.md`.
- A no-content-change update to the slice open set was committed by CDC as `94bf3afa`; it does not change this assignment.

## Required reading manifest and completed extents

All required text was loaded from disk. Conditional material: none was declared by the prompt. Required-data replay is execution evidence, not a substitute for the text reads; the frozen fixture set will be replayed at its pinned source identity and exact bytes during verification.

| Manifest item | Source state / loaded extent | Applicability |
| --- | --- | --- |
| Initial CC prompt | Planning slice `cc-prompt.md`, full file (required-full) | Binding |
| Slice plan and ledger | Planning slice `slice-plan.md` and `ledger.md`, full files (required-full) | Binding; all GU-01…04 remain open |
| Source and Book AGENTS.md | Pinned task worktrees above, each full file (required-full) | Binding repository and Book rules |
| Lykn skill | Source pin `7fb021a…`, `skills/lykn/SKILL.md`, full file (898 lines; full read recovered through line 898) | Applied to authored Book source/fences and user-facing commands |
| Installed collaboration-framework skill | Catalog path `.../skills/collaboration-framework/SKILL.md`, full 587 lines; installed version 3.2.0 | Applied: CC intake, role separation, evidence discipline, Autonomous Mode |
| Installed Rust skill | Catalog path `.../skills/rust-guidelines/SKILL.md`, full 611 lines; installed version 2.0.0 | Applied; AP-04/AP-08/AP-58 loaded below |
| Installed testing skill | Catalog path `.../skills/testing/SKILL.md`, full 35 lines; installed version 1.3.0 | Applied: real behavior tests and native gates |
| Methodology: Roles and Shared Invariants | `collaboration-framework/knowledge/engineering-methods/guides/01-engineering-methodology.md`, complete section, lines 85–105 | Scope authority, proposed-done, no self-acceptance |
| Methodology: Two-Contributor Workflow | Same guide, complete section including Responsibilities, Decision Authority, Handoffs, Verification, Escalation, Closure; lines 106–162 | CDC is independent reviewer; this CC reports proposed closure |
| Methodology: Autonomous Mode | Same guide, complete section and all subsections; lines 330–~574, with targeted reads across the section | Task-only endpoint, dedicated branches, one mutation owner per worktree, required independent review, local commits only, compact preflight and closure obligations |
| Prompt authoring: Required reading and CC intake | `collaboration-framework/knowledge/engineering-methods/guides/07-implementation-prompt-authoring.md`, complete section, lines 305–406 | Read coverage, source-cited contract readback and recover truncation before edits |
| Testing discipline | `testing/guides/01-testing-discipline.md`, full file | Behavior contracts, full failure triage, no weakened tests |
| Validation gates | `testing/guides/03-validation-gates.md`, full file | Real substrate, precise selected population and exact gate results |
| Rust AP-04, AP-08, AP-58 | `rust-guidelines/guides/11-anti-patterns.md`, complete entries for each | Explicit collection type; avoid per-prefix matrix allocations; use `enumerate` for diagnostic index |
| Lykn philosophy | Source pin, `docs/philosophy.md`, Preamble and Principles 1–3, lines 12–88 | Lykn is the taught surface; use its CLI for user tasks; compiler owns generated output quality |
| Lykn type guidance | Source pin, `docs/guides/05-type-discipline.md`, full ID-04 section, lines 127–171 | Matches are exhaustive by type; fallback throws if an unguarded case is missing |
| Native production baseline | Source pin, `crates/lykn-lang/src/analysis/match_check.rs`, full 715 lines | `check_match_with_owner_lookup` carries `guarded`; exhaustiveness filters it, usefulness currently does not |
| Native CLI validation tests | Source pin, `crates/lykn-cli/tests/match_clause_validation.rs`, full 330 lines | Existing real CLI/check/compile/runtime test patterns reviewed |
| Makefile gates | Source pin, `fresh-artifacts` lines 214–227; `test-rust` 229–237; `test-suite` 239–247; `test-docs` 257–261; `common-checks` 363–365; `check` 367–371 | `make check` is canonical and already includes docs; no duplicate `test-docs` after it |
| Book §4 and adjacent pacing/held claims | Book pin: `src/part2/chapter10/4-guards.md` full 44 lines; `3-match.md` and `5-structural.md` full files | Rewrite §4 only; retain pacing/wildcard pattern and do not repair structural claims in §5 |
| Book toolchain config | Book pin `book.toml`, full file | `index`, `links`, `mermaid`, EPUB-only image path preprocessor and HTML/EPUB renderers recorded |

## Iteration 01 intake

Current refinement assignment: `cc-prompt-iteration01.md` in the same planning
slice, read in full. I also re-read the current `slice-plan.md` and `ledger.md`
in full and the current candidate Book §4 (`src/part2/chapter10/4-guards.md`),
including every fence. The iteration keeps the initial source contract and all
gates; no production source change is assigned. It clarifies a material
acceptance boundary: put the Lunch match at the directly checked top level so
the native checker, rather than the held traversal gap, observes its warning
semantics. It further requires actual old/candidate warning comparison at that
boundary; a complementary unguarded-Apple → guarded-Apple Warning with exact
lowercase `warning:` text/span and runtime `first gala`; the native guarded-only
error wording; and explicit wildcard `_` teaching. Original source red/green
and five fixture evidence remain applicable at their recorded states. No
conflict with the initial contract was found.

## Iteration 02 intake

Current refinement assignment: `cc-prompt-iteration02.md`, read in full. I
re-read current `slice-plan.md` and `ledger.md` in full and current Book §4,
including every fence. I also loaded source `crates/lykn-cli/src/doctest.rs`
sections `look_ahead_for_expected_block` (lines 194–230) and
`generate_test_file_with_fences` expected-output/compile branches (lines
470–500). The source confirms output blocks within the look-ahead window run
generated JS via indirect `eval`; an import-bearing module cannot use that
route. With no nearby output fence, the documented lisp fences remain
compile-string checks. The root disposition is to retain ordinary explicit
`@lykn/consl` imports and move output observations to prose, proving exact
runtime results with the candidate CLI and local built package. The initial
failed output-fence result remains recorded and is not erased. Project09
Arc08 S05 records the same eval/import limitation; CC will cite it without
mutating that project. Source algorithm and all original gates remain in
force.

## Source-cited contract readback

The regression is in the distinction between coverage and reachability. In source `match_check.rs`, lines 67–74 build the exhaustive matrix from only unguarded rows because guards can fail. Lines 101–109 then build `full_matrix` from every deconstructed pattern and compare each row with every previous row, so a guarded constructor can incorrectly hide a later valid clause. Correctness requires the usefulness matrix to contain only earlier unguarded rows; it must nevertheless check each current row (including a guarded one) against that matrix before conditionally appending the current row. This preserves true unguarded subsumption warnings and the current clause span/message/severity/suggestion. `:when true` remains guarded; guard truth is not evaluated.

The exhaustiveness contract does not change: a guard cannot complete coverage, and guard-only matches must keep their existing non-exhaustive error. The discriminating checks are guarded→unguarded (no false unreachable warning), guarded→guarded→fallback (no false warning; current guarded rows still checked), unguarded→guarded duplicate (original warning retained), ordinary duplicate (warning retained), and guarded-only Option (Error retained). A real CLI run must also show the false guard proceeding to the same-constructor fallback. No public signatures or diagnostic wording change; source edits stay within the listed match checker and optional focused test file.

The Book replacement must start with a fully defined valid ADT/value and false guard followed by a legitimate same-constructor fallback, show the observed runtime output, explain separately that guard coverage and usefulness/reachability answer different questions, then show a genuinely redundant unguarded row with its actual Warning. Every snippet defines its inputs; fences are `lisp`; `consl` must be explicitly imported if used. Verify the exact authored excerpt with the focused fence runner, replay its accepted output and guarded-only negative with the candidate CLI, build the real mdBook under `target/`, and serve it for the assigned in-app readability observation. Fence compilation alone does not establish runtime behavior or prove every snippet: the runner’s assertions and skipped expected errors must be reported narrowly.

No structural matching, JavaScript analyzer, reader, registry, lowering, dependency, broad API or additional planning changes are in scope. Frozen Project11 controls stay byte-identical: only guard-fallback should lose the false warning; runtime still prints fallback; duplicate remains warned and prints first; guard-only rejects; structural warning/throw observations remain held and unchanged. Use Rust 1.97.0 and real Deno 2.9.6 with isolated writable caches, focused Cargo tests first and then `make check`; preserve actual exits, warnings and test denominators. Do not use mocks/fakes, Python, helper logic outside Lykn, warning suppression, broader permissions, shared cache mutation, or safety bypasses. Review generated output manually. Source and Book commits are separate, exact-path `git commit --only` commits with contiguous required trailers; no merge, rebase, push, publish, release, remote CI or source/Book integration is authorized. All acceptance claims remain proposed-done until CDC independently reproduces them.

Root readability direction applied: §4 now includes a short link to the pinned
local `@lykn/consl` package resolution instructions in the 7fb021a source tree.
The final chapter explicitly retains the ordinary imported package and states
observed results in prose because the real doctest runner's indirect eval
cannot execute imported modules. The exact native compile/run checks already
establish those observations separately; the compile-string fence claim stays
narrow. Source ownership was handed back after the clean source-only commit
`115eb9a4f0bc14f697a977c67bf594ec0d8e7d44`; no source binary will be used or
mutated during the remaining Book-only render and serve work.
