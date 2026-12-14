---
project: project08-maintenance
slice: slice08-fn-statement-body
status: closed
version: "1.2"
---

# Slice08 · Statement-only anonymous function bodies

[Lykn issue #13](https://github.com/lykn-lang/lykn/issues/13) reports invalid
JavaScript from a callback whose sole body is a one-arm `if`. The usable result
is valid, runnable JavaScript from both compilers and the delivered JS payload.

## Current assignment and authority

On 2026-12-13 the Operator authorized Autonomous Mode for #13 through local
implementation, regression checks, independent review and the complete
`make check`. Report the candidate before merge. Release integration, push,
remote CI, publication and issue closure all require separate authority.

Collaboration framework 3.2.0. Operator selected GPT-6.1 Sol/high coordination
and separate GPT-6 Luna/high implementation and independent review. The
implementer owns source writes and the index. CDC owns this planning slice
and final gate. Independent review is read-only on the assigned candidate.

- Source: `.worktrees/issue13-fn-statement-body`,
  `codex/lykn-13-fn-statement-body`.
- Baseline: clean `0ad9890341de5350f9da662a52d8a9bd0f91ac70`, tree
  `72c09e5992bfd121b9f856c7dc89045617dd3b8a`, equal to the observed GitHub
  and local `release/0.6.x` heads. Release remains the integration target.
- Planning: `.worktrees/planning`, branch `planning`. Project 09 has separate
  active edits. Only this slice and its pointers may be changed.
- Current packet: [iteration 01](cc-prompt-iteration01.md). The
  [initial CC prompt](cc-prompt.md) remains the base contract. Acceptance:
  [slice ledger](ledger.md). Keep #12's tail-try policy separate.
- Contributor contexts: `lykn_13_cc` implements, `lykn_13_review` reviews and records its verdict in `cdc-verification.md`.

## Readiness

The exact issue fails today through the native CLI (exit 0 with invalid arrow
output) and public JS API (one-arm if rejected in value position). The checked
Boolean variant and explicit block already pass, stripped assertions reproduce
the native failure, and sole explicit return is invalid in both backends.
The browser entrypoint uses the JS compiler and the native executable embeds
a mirrored copy. Existing statement, control-transfer and value roles define
the fix. The packet links the actual lowering seams and supplies executable
positive and negative oracles. Test through existing native and public
entrypoints, including the shipped browser and embedded routes before merge.

## Verified local close

The accepted local source candidate is
`78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a` on the task branch.
[The independent review](cdc-verification.md),
[delivery and full gate](artifacts/delivery-verification.md),
[implementation receipt](closing-report.md) and
[retrospective](cdc-retrospective.md) account for the four ledger rows.
Local verification established the pre-merge handoff.

## Release close

The Operator authorized fast-forward integration, the integrated
`make check`, the GitHub push and CI wait, then issue closure and selective
planning publication. `release/0.6.x` now includes `78ffea1d`. The integrated
gate and all six GitHub CI jobs passed, and GitHub closed issue #13 as
completed. [Release and CI receipt](artifacts/delivery-verification.md#release-integration-and-github-ci)
