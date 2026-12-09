# Project 08 — CLI plugins

Read the repository-level `../AGENTS.md` and this project's `project-plan.md`
and `ledger.md` before work. Planning lives on branch `planning`, worktree
`.worktrees/planning`, under `project08-cli-plugins/`. Duncan confirmed this
layout on 2026-12-08. Initial project research lives in `artifacts/research/`,
an explicit project-level artifact-home override. Future durable slice evidence
defaults to its owning slice's `artifacts/` unless separately overridden.

The current authorization includes the project roadmap, first arc and first
slice planning after collaborative design. Duncan selected `release/0.6.x` for
the Bitwig-compatible first implementation and added a book arc. Arc01 and its
first slice have planning open sets, including a candidate CC prompt; no
implementer has been dispatched. Source implementation is not authorized by
this planning step. Publication/release remains unassigned.

The inspected source baseline is `release/0.6.x` in repository worktree
`.worktrees/0.6.x`, commit
`82f1b65b92529979afd6c624183912ca31453927`; the assessment records its bounded
0.7.x/0.8.x and Bitwig context separately. Recheck live state before new source
claims. The planning worktree is not a second source tree.

Keep research observations, candidate designs and Duncan's accepted decisions
distinct. The non-conflict requirement for core Lykn commands is mandatory.
The proposed assignment contract is `artifacts/plugin-contract.md`; distinguish
its resolved Slice01 choices from later adapters needing detailed preparation.
The roadmap's book arc coordinates the existing Project02 book-edition owner;
the separate book repository remains the source home for book content.
Doer self-checks remain attested; no independent acceptance is implied.

Repository policy requires all authored research helper/script/orchestration/
validation logic to be Lykn. Do not introduce Python, Node or another scripting
language. Direct shell/CLI invocation and simple filesystem lifecycle are allowed.
No push, publication, release or source/planning merge is authorized here.
