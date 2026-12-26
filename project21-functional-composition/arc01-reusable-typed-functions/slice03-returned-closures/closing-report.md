# S03 closing report — 2026-12-26

S03 is closed at language `6e5a551336a356f23af1d52fc05c6b9244021138` and Book
`94d727e6f87ad82788c684ef71e85337cf682655`. The direct local factory can retain
a proved exact returned signature through plain and exact binding, local use,
simple aliases and immediate invocation. Generic scalar captures receive
independent factory instances, while each stored closure keeps one fixed type.
All six [ledger rows](ledger.md) are independently accepted; see
[CDC verification](cdc-verification.md).

Luna 6 High CC implemented and supplied the [execution report and proposed
row walk](artifacts/cc-execution.md). Sol 6.1 High CDC assembled this formal
planning close under the lead assignment, independently inspected and replayed
the product, and authored no product source. The lead supplied committed pins,
full/citation/size/historical/Book gates and archival. The planning commit
that introduces this report also records the [arc disposition](../ledger.md)
and [project disposition](../../ledger.md).

## Delivered source and teaching

The language commit contains these ten paths:

- `crates/lykn-lang/src/analysis/parametric_construction.rs`
- `crates/lykn-lang/src/emitter/context.rs`
- `crates/lykn-lang/src/emitter/forms.rs`
- `crates/lykn-lang/src/emitter/type_checks.rs`
- `packages/lang/expander-core.js`
- `crates/lykn-lang/embedded/packages/lang/expander-core.js`
- `test/forms/parametric-callables.test.js`
- `examples/surface/returned-closures.lykn`
- `docs/guides/06-functions-closures.md`
- `skills/lykn/SKILL.md`

Book changes only `src/part2/chapter7/4-closures.md` on the named Book task.
The source lesson prints `42 5` then `42 tea 42` on every route. Existing
broad/stateful examples remain, with explicit finite-literal, rigid-instance
and mutable-capture limits. No new API, syntax, dependency, general arithmetic,
import authority or browser budget was added.

The complete language patch SHA-256 is
`0355ec21d79a7a2798931622c1e2a5c4564c950396c0cdf1e39820661f15adcb`.
CDC compared frozen and committed tracked paths, the new example and Book
patch exactly. The final release CLI is `e0216d81`; public/embedded/staged
expander is `47466f81`. Full identities are in the independent verification.
The necessary emitter change erases nested rigid annotations within the generic
scope and restores the later nominal guard. NE-C05 terminal-return emission
was not repaired or claimed successful.

## Six-row close

| Row | Status | Evidence and scope |
| --- | --- | --- |
| RC-01 | done | Finite-2 and returned local exact slot work through plain/explicit/alias/local/computed paths. Counter in the factory argument gives 42/5/1 or 40/3/1 after one construction. |
| RC-02 | done | Rigid A/B/literal/shadow negatives, independent numeric/text/boolean/zero/false captures, fixed alias and mutable typed-Parcel rejection are verified. A stored result is not generalized on each call. |
| RC-03 | done | Wrong source/result/input/arity, ordinary local result, skipped/computed calls and all normal returned arms receive relevant static rejection, including stripping and generic-neighbour contexts. |
| RC-04 | done | Lexical/capture/effect controls preserve identity and selected execution. Arbitrary/Infinity offsets and precise runtime guards remain unproved; broad finite guards remain usable. Module, terminal and construction boundaries are explicit. |
| RC-05 | done | Source lesson, Guide 06, skill and named Book lesson agree. Broad/stateful teaching and prior accepted profiles remain, with fresh affected verification and individually reconciled historical deltas. |
| RC-06 | done | Final committed source/Book and mirror/CLI identities reconcile with independent private replay and all lead full, citation, size, historical and Book gates. |

Fresh CDC execution covers 520 route observations/130 distinct native checks,
plus 68 prior teaching observations. The S03 required subset is 192 routes:
84 executions and 108 relevant compile rejections. Eight further S03 boundary
rows stay separate. The affected S02e 320 routes conform, including two known
JS grouped-scalar limits. CDC's copied product tests pass 27/27, Guide fences
42/42 and all four changed Book closure fences, without skips. These counts are
not combined with overlapping CC and lead runs.

The [lead composition](../artifacts/s03-composition.md) reconciles full
`make check`: 2,476 Rust tests/70 suites with no ignores or filters, 1,990 suite
tests/121 steps and 503 docs; committed citations 66/601. Pinned Deno 2.7.7
DD-37 is 116,709 gzip bytes, 725 above entry and 6,171 below 122,880. Historical
2,112 routes reconcile to 2,106 unchanged, four intended generic-return runs
and two relevant typed-return JS diagnostic changes. Seven known warning-block
permutations remain separately normalized; raw failed comparator exits survive.
The Book project passes 547/547 fences; standalone retains only BK29. Book
test-build, 15 tests, HTML/EPUB/link/ZIP checks, fresh FS companion and 13 skill
fences pass. Additional publishing regression selection passes 836 tests/54
suites with 91 filtered; no publication took place.

## History and artifact inventory

The [initial prompt](cc-prompt.md), [initial evidence supplement](cc-prompt-iteration01.md)
and [substantive correction 1](cc-prompt-iteration02.md) remain preserved at
their issued paths. The supplement resolved unfinished initial positions.
The correction narrowed collateral callback result diagnostics and applied-ADT
enrollment exposed by the lead's preview. Early green subsets were not final
acceptance. CC's red tests, mirror/freshness and runtime-A failures, source
retries and the CDC helper compile failure stay identifiable.

Slice supporting artifact: `artifacts/cc-execution.md`, including intake,
chronology, changes, tests, row evidence, boundary dispositions and freeze.
Lead's arc artifacts `s03-baseline.md`/capsule and `s03-composition.md`/capsule
own baseline, previews, final composition and raw CDC before/final data. The
final capsule SHA-256 is
`72ef72dc3e054fd430ab16b38d8646a5f7713516f6f0f1713af49bfca97968e4`.
Lead extracted it and reproduced the three CDC scorer logs and JSON exactly.
Caches, executables and staged package copies are execution substrate.
First-class plans, ledgers, issued prompts, this close, independent verification
and [retrospective](cdc-retrospective.md) remain in the slice root.

CC recovered some truncated required reading after freeze and performed the
last narrowing from live guidance before reading its durable prompt. Earlier
two replay runs reused a JSON/output directory; only their logs survive for
those distinct attempts. These limitations are disclosed, not reconstructed.
The separately retained final replay and independent acceptance provide current
proof. The retrospective records the remaining process follow-through.

## Bubble-up to Arc01

S03 delivers the assigned RF-03 piece within its direct-local proof profile.
RF-03 is met; RF-05 is satisfied for this increment, while whole-arc composition
and Duncan's readability/acceptance remain separate. Source and Book are local
task commits. Release branches, Book main, deployment and publication are
unchanged by this slice's close.

The new [D-2612-FXCT](../../../backlog/discoveries.md#d-2612-fxct--factory-construction-effects-differ-across-compilers)
boundary matters before S04: ordinary factory forwarding and mutation inside
construction succeed on native and encounter conservative Public/browser effect
fences. The argument-counter witness proves single evaluation without claiming
those forms. The [arc plan](../arc-plan.md) carries this finding into
the comparison with a reusable composer. S04 remains queued.

Scope as specified versus delivered is complete across all six rows. The
initial plan explicitly separated module-level capture, static finite refinement,
terminal emission and wider factory chains. Their actual outcomes are retained.
Projected-argument proof, grouped scalar JS proof, QVAL, EXBR, NE-C05 and standalone
BK29 remain separate limits, not deferred slices invented to hide missing rows.
No mandatory S03 capability was silently dropped or weakened.
