---
project: project11-adt-research
arc: arc01-adt-capability-audit
status: active
version: "1.2"
---

# ADT capability audit

Reconcile the user-facing contract, current release behavior and outstanding
ADT work. The first usable result is the current-support report with runnable
Lykn witnesses. Its focused checks give concrete documentation and compiler
findings while leaving a visible boundary around the full route census.

| Slice | Useful result | Inputs and downstream |
| --- | --- | --- |
| [01 Current support](slice01-current-support/slice-plan.md) | Initial guides and Book review, broad planning scan, primary-source language comparison and exact-pin spot checks | Reads 0.6.x, Book main and the planning inventory. Provides reproductions and priorities for the route audit and design decisions. |
| [02 Exhaustiveness audit](slice02-exhaustiveness-audit/slice-plan.md) | Closed focused audit evidence: independently reproduced position-by-route matrix, guards/usefulness controls and generated-fallback/runtime observations | At 904b13a5: native 23 check + 23 compile calls and 17 runtime outputs; each public API route 23, actual in-app browser 23; four cold macro controls. Findings await Operator review before fixes. |
| 03 Developer workflow and synthesis | Evaluate a recursive model, optional/expected failures and one real boundary object. Reconcile documentation, backlogs and optional library operations against those workflows. | Can begin comparative design from slice 01. Final disposition needs the relevant slice 02 evidence and accepted consumer contracts. Feeds Project11 Arc02. Not authorized by this audit run. |

The original v1.0 Slice02 was a broader "Compiler and package contract census"
covering static coverage, guards, membership, imports and declarations. The
Operator's 2026-12-14 follow-up selects exhaustiveness as the current bounded
increment. Membership, imported metadata and declarations remain explicitly
unexecuted census work; Project03 Arc04/06 retains engineering ownership. They
are not discharged by the focused Slice02, and need a separately commissioned
increment before the full arc can close.

Slice02's [independent record](slice02-exhaustiveness-audit/cdc-verification.md)
shows that native totality checking reaches direct top-level matches but skips
the four tested expression positions. Public/staged/browser routes accept the
tested incomplete matches and reach runtime fallback. Guard and structural
fallback warnings conflict with reachable runtime arms, and the Book's Boolean
claim differs from native rejection. Structural-only acceptance remains an
observed open-domain boundary for contract review. Proposed responses belong
with existing Project03 compiler ownership and the Operator; no fix is accepted
or scheduled by this audit close. The explicit empty-Python-invocation policy
violation is retained in the slice records and is not waived.

## Dependency and exit

Keep the release pin independent of task-branch scoped prototypes. Match
acceptance on the native CLI, public compiler, browser/compiler materialization
and real package routes to the specific claim. Reuse current Project03 and
Project09 evidence to bound reproduction. Record which combinations are left
open. The arc closes after independent review of the audit and owner handoffs,
with no language or package design adopted by implication.

## Execution and stopping point

The 2026-12-14 follow-up authorizes Autonomous Mode only for focused Slice02
exhaustiveness evidence, independent review and local planning close. Sol
6.1/high coordinates; separate Luna 6/high contexts execute and independently
review. Task source is `/private/tmp/lykn-project11-exhaustiveness`, branch
`codex/project11-exhaustiveness-audit`, clean pin
`904b13a5a8564793f2c248461407a534db5e0a64`. Planning remains in `.worktrees/planning`.
The actual in-app browser receipt belongs to the root browser context. This
endpoint overrides automatic advancement: no compiler fixes, Slice03, broader
census, merge, push, release or publication. Operator review of findings remains
pending after local slice close.

## Version history

- 2026-12-14 v1.0 — Start with the documented contract, existing ownership and
  targeted native/public runtime checks.
- 2026-12-14 v1.1 — Operator follow-up opens focused Slice02 exhaustiveness
  audit in Autonomous Mode with selected roles; preserve the broader original
  census explicitly and stop before fixes or Slice03.
- 2026-12-14 v1.2 — Slice02 independently reproduced the focused route matrix
  and exposed native traversal, JS route, usefulness and Boolean-contract
  boundaries. Record the results without closing the broader census, accepting
  compiler fixes or advancing beyond the Operator-authorized endpoint.
