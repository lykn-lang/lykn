# CDC independent verification — current verdict: accepted local candidate

Reviewer `/root/cdc_tail_try`, separate from Sol CC, 2026-12-14. Reviewed source
801524449018ee37297a84f78412ff5a372a5185 against frozen e4d431b7; source clean.
Current semantic contract is the original prompt plus approved iteration02;
iteration03 only authorized CC's canonical report. No source repair by CDC.

## Reproduced positive evidence on80152444

- Read all canonical compiler deltas, private lifecycle module, source guide
  deltas, tracked runtime/macro fixtures and Lykn regression tests; compared
  source boundary/diagnostic/native/public consumers. Remaining mirror/complete
  delivery review will finish on the repaired candidate.
- Actual Deno2.9.6 and task binary; independent focused suite4 passed0 failed
  in a NEW owned XDG embedded cache. Log/source outputs under task
  target/cdc-tail-try-review/. All3 actual cold-materialized compiler files
  cmp0 against canonical classifier, expander and deferred-body module.
- Independent `make check` exit0 on80152444, all native/public/Lykn/docs gates;
  raw log target/cdc-tail-try-review/make-check.log ends All checks passed.
  This is reproduced evidence for that revision, not future repaired source.

## Blocking finding CDC-01 — new tail adapter input slice can panic

Actual local fixtures, stdout/stderr preserved under owned CDC target prefix:

```lykn
(func malformed :body (try 1 (catch)))
(func malformed :returns :number :body (try 1 (catch)))
```

Each separately passed to actual bin/lykn compile exits101 and panics at new
emitter/forms.rs2698 (`range start index 2 out of range for slice of length1`).
The new catch-tail branch slices parts[2..] without validating a binder slot.
The checked route can already have recorded a normal statement-only diagnostic,
but the subsequent lowering panic bypasses its checked failure boundary.
Rust no-input-driven-panic guidance and the prompt's existing diagnostic
obligations require a narrow guard before that new slice. Do not merely replace
it with an empty body and let invalid syntax silently through.

The unchanged top-level `(try 1 (catch))` also exits101, at legacy codegen
emit.rs1125 (`range start index1 out of range for slice of length0`). Codegen
and runtime-name files are unchanged from baseline. This is a separate existing
malformed-catch residual; it does NOT establish that checked-tail preservation
is adequate or excuse unsafe newly added code. CDC initially considered the
shared panic class sufficient for deferral; root correctly required the scoped
new-adapter repair. No broad parser rewrite or #8 reopening follows.

## Disposition and next verification

TT-01 remains Operator-resolved. TT-02/TT-03 stay open. First FORMAL source
correction01/5 is issued as cc-prompt-iteration04.md; previous0/5 initial
self-check/transport history is retained. CC owns the repair after explicit
handoff; CDC will independently reproduce checked+unchecked normal diagnostic,
nonpanic/no-artifact behavior, valid empty-body control, focused suite and final
required gate on the new commit. Prior green evidence is historical applicability
context only; it is not silently upgraded across the repair.

## Correction01 independently resolved on ef8598bc — 2026-12-14

Read the four-line guard and CLI regression delta. Both formerly panicking
inputs now independently exit1: catch-binding error / original checked
statement-only error, no unwind. Own focused5/5 reproduces real output
noncreation/preservation and valid empty-body controls. Own make check exit0:
55 Rust result groups, JS/Lykn1737 tests80 steps, docs486, all passing. Actual
browser build0 and cargo package-list0/empty stderr reproduced; all3 embedded
modules present. CDC-01 resolved; legacy top-level residual remains separate.

## Blocking CDC-02 — last logical operand loses result-tail role

Actual source at ef8598bc (owned target logical-tail.lykn):

```lykn
(func logical-tail :returns :number :body (or false (try 42 (finally 99))))
(console:log (logical-tail))
```

Native compile exits0, but result initializer is `false || try { ... }`;
Deno2.9.6 exits1 with SyntaxError Expression expected. This is a valid last
operand result-tail composition, distinct from an earlier value-tested operand.
Existing direct-logical Return adapters provide needed control flow, but tail
admission/normal summaries omit it. Root confirms the repair is within scope.
Verdict stays changes requested; correction02/5 is cc-prompt-iteration05.md.
Earlier green evidence retains actual source pins, not automatic acceptance of
the repair. A compact existing-adapter/admission/NoValue census follows the
bounded logical fix before final gates, not an open-ended investigation.

## Correction02 final independent acceptance — 2026-12-14

CDC independently accepts clean local task HEAD
`c251364f653a5336eaa79a1735fba5e92e4ba8d3` on `codex/tail-try-contract`, from
frozen e4d431b7, under [iteration05](cc-prompt-iteration05.md). Correction count
ends02/5. Source/index/build ownership returned after all CC processes finished;
CDC checked actual identity/clean status before and after its own commands.
Earlier review findings and their actual source-qualified evidence remain above.

Read the complete immutable43fd0588 native/public compiler and test delta and
the complete c251364f test-only follow-up. Last logical operand alone inherits
Return; earlier tested operands and outer Assign retain prior roles. Admission,
literal short-circuit/abrupt-prefix summaries and terminal/whitelisted kernel
result wrappers agree with existing dispatch. No generic recursive scan or
transport function was added. The finite [census](artifacts/cc-execution.md#correction02-finite-existing-return-dispatchadmission-census)
is source-grounded; selected match42/43, cleanup-before-post and NoValue controls
now discriminate its previously source-only row. The earlier full compiler,
guide/skill, scope/TDZ, finalizer cancellation and reusable-root review remains
applicable; the final whole focused/full runs reproduce affected behavior.

Own evidence under task `target/cdc-tail-try-review/correction02/`:

| Independent check | Actual result |
| --- | --- |
| Focused whole tail suite in NEW owned `cache-correction02` | exit0;6 passed0 failed, native/public/JSON, macro once/order/replay, browser expander, NoValue/strip, catch CLI artifact preservation and expression exclusions |
| Final `make check` | exit0; Rust2106 across55 result groups, JS/Lykn1738 with80 steps, docs486, all0 failed; lint236 clean |
| Same saved logical failure bytes | native compile0; Deno2.9.6 runtime0/output42, separate stdout/stderr; previous false-success bytes remain intact |
| Committed citation gate | exit0;64 documents,601 historical citations |
| Actual browser build | exit0; both standard bundles copied into owned target;2 unchanged upstream astring export-condition warnings retained |
| `cargo package -p lykn-lang --list` | exit0;empty stderr; classifier/expander/deferred-body embedded inputs present; no publication |
| Actual cold materialized payload | all3 modules separately cmp0 against canonical source; no global cache deletion |
| Final source identity / whitespace | clean c251364f;`git diff --check`0;no process remains |

Exact totals were independently computed from the own full log using the
inspected existing Lykn-only summarizer, compiled into owned review output.
No duplicate standalone docs suite ran. Browser evidence is actual bundle build
plus compiler-facade runtime, not a live GUI witness. Existing compiler specimen
unused-binding hints and browser warnings remain disclosed.

CDC briefly templated three cmp command strings in JavaScript tool orchestration,
contrary to the command-construction policy; this authored no helper file or
product code. It was disclosed and replaced by three explicit literal native
calls, each0. No Python execution occurred. This tooling deviation is retained
separately from source correction counts and does not upgrade old evidence.

### Final row walk and programme bubble-up

All3 opening rows remain accounted for; none is silently deferred or dropped.

| Row | Final status | Accepted basis |
| --- | --- | --- |
| TT-01 | done | Duncan's attributed implicit-tail decision with bounded checked-exit support and root's Lykn/JS clarification |
| TT-02 | done | Own source review and native/public/JSON runtime oracles: selected branches, settled finalizers/cancellation, original transfers/identity, type-before-post once, lexical/TDZ, supported async/awaited-post and unchanged generator limits; latest logical/match controls above |
| TT-03 | done | Independently verified local source/docs/skill/payload/delivery/full gates; canonical CC report reconciled, guide/book/P03 handoff routed through actual programme recipients |

The slice delivered its assigned #12 capability at the authorized LOCAL candidate
endpoint, with no general expression try or wider P03 I4 takeover. Ordinary
function regressions, snapshots and normalizers stayed intact. All issued prompts
remain in place (initial plus iterations01–05); CC closing-report/current return
matches iteration05. The actual supporting-artifact inventory is exactly3 files:
cc-execution.md, cc-proposed-done.md and guide-book-handoff.md. Canonical close-set,
plan/ledger, six prompts and cdc-retrospective.md remain first-class slice files.
Ignored task target evidence is local reproduction material, not published data.

This direct-to-project slice has no arc wrapper. Programme body/version history
now records approved semantics and accepted local candidate rather than the
stale unselected-policy row. It owns the [handoff](artifacts/guide-book-handoff.md)
until real P03/P02 recipients consume it, plus existing legacy top-level catch
and public non-tail expression diagnostic residuals with re-entry triggers.
No new programme slice or broader structural dependency is needed for #12.
Book fence/render/HTML/EPUB/human gates, wider I4 and same-version warm-cache
policy remain separately owned; none is claimed resolved here. No integration,
push, remote CI, publication or GitHub mutation occurred or is authorized by
this acceptance. [Retrospective](cdc-retrospective.md) records CDC's own readiness
and review errors as well as successful controls.
