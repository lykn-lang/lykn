---
project: project21-functional-composition
arc: arc01-reusable-typed-functions
slice: slice01-callback-expression-bodies
status: closed
version: "1.1"
---

# Callback expression bodies

Deliver the single coordinated D-2612-AROB repair: native concise arrows
preserve expression meaning when emitted text starts with an object literal.
This makes object-returning callbacks usable, including native stripped folds.
The [arc plan](../arc-plan.md), [ledger](ledger.md) and [CC prompt](cc-prompt.md)
govern this first increment. Project21 owns this bounded compiler repair; wider
language changes still return to the lead and Project03.

## Current preflight and authority

- Duncan selected Autonomous Mode through Arc01, OpenAI Sol 6.1 High CDC and
  OpenAI Luna 6 High CC. This CDC context independently reviews CC; the lead
  owns architecture, all Git mutations, full gates and the integrated replay.
- Source: `/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks`, branch
  `codex/p21-a01-callbacks`, initial HEAD
  `c69dbae38678bd0ebf096cb9f0315c5c1e65827d`, clean at opening. Planning:
  `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch `planning`, HEAD
  `b9bb06443d757078bc31c8dec3719492e1485911`; pre-existing Project21 parent edits
  belong to the lead. Book main `34fc767` is read-only here.
- CC owns only the S01 source paths named in the prompt and its named execution
  artifact. CDC owns this slice's planning. No Git mutations, integration,
  remote actions, `make clean`, or Book edits by either contributor.
- Framework: collaboration-framework 3.2.0, two contributors under Autonomous
  Mode; `cdc-verification.md` records independent review. Maximum five corrective
  iterations before escalation; changing contexts does not reset the budget.
- Initial assignment: `cc-prompt.md`. No implementation findings accepted yet.

Current checkpoint: source committed by the lead as
`f388e1494be9c30079b9d1a3f6e1eda2deccc0ed`, clean, with the four named source
paths. CC returned proposed-done; CDC independently reproduced focused tests,
contexts and the shipped consumer and reviewed the full committed diff. The
lead's first full gate and committed citation gate passed; its explicit stable
full rerun on the named SHA also passed (2,447 Rust tests, 1,969 suite tests
with 121 steps, 501 documentation tests). All five S01 rows are closed. See `cdc-verification.md` and
`closing-report.md` for the current close cutoff, preserving the opening state
above as provenance.

## Scope and engineering route

Inspect `emit_arrow` in `crates/lykn-lang/src/codegen/emit.rs` and `JsWriter` in
`codegen/format.rs`. Preserve its real-block branch. For a single expression,
emit once on the actual writer, then group that complete expression only when
its actual leading token is `{`. A small private writer checkpoint/grouping
operation is the recommended shape. Do not use an independent writer or emit
twice: host invocation requests are consumed, references are address keyed,
and module resolution belongs to the actual writer. Do not classify only the
outer S-expression head; object receivers and contextual expression starts can
also begin with `{`. Normal expressions retain their current text.

Prove empty, single and multiple fields; sync and async; nested arrows; object
receivers/member access; contextual default, binary and conditional starts;
real blocks and lexically bound form heads. Preserve host lowering and the
shipped collection-folds result. Public/browser already use AST/astring and
need behavioral parity checks, not an invented second repair.

No new API, syntax, callable typing/generalization, module profile, prelude,
composition helper, async sequencing, Option/Result change or new dependency.
No broad emitter cleanup. Guide 06, skill and Book are checked for S01 impact;
edit only if the repair changes taught behavior. Later-slice teaching work stays
with its owner. Generated artifacts belong under ignored `target/` paths.

## Verification and evidence

Use Rust product unit/integration tests and existing contributor commands.
All new helper/orchestration/validator logic is Lykn; no Python execution,
Ruby, Fennel, handwritten JavaScript/Node or shell logic. Native shell is only
for direct invocation and simple filesystem lifecycle. Preserve baseline
failures and every repair attempt.

CC records intake, readback, changed files, exact focused checks and failures in
`artifacts/cc-execution.md`. That artifact serves reproducibility and review,
without requiring a new validator. CC scratch is `target/p21-cc/`; CDC scratch
is `target/p21-cdc/`. CDC inspects actual diffs and independently reruns focused
behavior. The lead runs `make check`, then committed `make check-cited-paths`
and the 36-case/four-route replay. Do not run or claim those gates for the lead.
The lead's existing staged CLI/build substrates must not be cleaned.

## Author readiness

2026-12-23: source-grounded inspection completed for `emit_arrow`, expression
dispatch, object/member/conditional/sequence emitters, `JsWriter`, Public arrow
AST construction, existing Rust Deno-runtime tests, testing helpers and the
shipped fold. Binding decisions, a single-writer implementation route, exact
runtime oracles and preservation controls are in the prompt. Rust OB-06 and
AP-08/AP-09 support avoiding duplicate work/state copies and preserving Result
propagation; testing discipline and proportionate proof require real returned
values, not syntax-only success. Required reading is bounded to S01 and leaves
CC implementation discretion over private mechanics. No material design choice
is delegated unresolved.

## Closing and handoff

Close only after each [ledger](ledger.md) row has an explicit disposition,
independent verification, lead gate receipts and a scope-as-delivered check.
Write `closing-report.md`, `cdc-verification.md` and `cdc-retrospective.md` when
closing evidence exists. Bubble RF-01/FP-01 and any teaching/delivery implications
to the lead; higher-scale and Duncan acceptance stay with their recorded owners.
Stop at S01 verified handoff. Do not open S02 until the lead reactivates CDC.

## Assignment history

| Date | Assignment | State | Owner |
| --- | --- | --- | --- |
| 2026-12-23 | `cc-prompt.md` | Prepared for explicit Luna 6 High dispatch | CDC |
| 2026-12-23 | `cc-prompt.md` | Dispatched directly to `/root/fp_cdc/fp_cc`; intake/readback coherent; no model substitution | CDC |
| 2026-12-23 | Initial in-flight feedback | Test fixture/formatting corrections preserved in contributor records; no post-acceptance corrective iteration | CC, reviewed by CDC/lead |
| 2026-12-23 | CC proposed-done | Four source paths frozen, committed by lead as `f388e149`; independent focused review passed, exact-SHA full gate pending | Lead |
| 2026-12-23 | Final S01 acceptance | Exact-SHA full gate green, 5/5 rows closed; no source or Book integration performed, no next slice opened | CDC, with lead gate evidence |

## Version history

- 2026-12-23 v1.1 — Close S01 after independent focused review and the lead's
  final exact-SHA gates. Retain opening state, failed attempts and in-flight
  correction chronology; hold S02 for lead reactivation.
