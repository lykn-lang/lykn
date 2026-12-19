# Slice04 CDC retrospective

2026-12-18. S04 delivered the request queue, confirmation, timeout, abort and
resource increment at source `2ab251bf`, tree `63458c19`. Four native queue
modes and 15 timing profiles in each of four modes passed, alongside the
affected prior regressions. The final exact-tree make passed 1,784 tests and
486 documentation examples, with 15 doc skips.
This CDC analysis uses the actual prompts, returned source/oracle findings,
native primaries, retained raw records and distinct CRCs. It complements the
[independent acceptance](crc-verification.md) and [author close](closing-report.md).
The source remains on its task branch. Arc09 composition continues separately.

The useful design improvement was treating a request as a queue-owned live
context rather than collecting form data again when a slot opens. The actual
production queue and native replacement sequence exposed the ownership boundary:
a predecessor's finally cannot release the successor, while independent
indicator/control counters allow one owner to finish without clearing another.
The same kept resources observable during confirmation and late acquisition.
Seven real production-component units, upstream-calibrated held HTTP and actual
IAB resource snapshots gave different, complementary evidence for that design.

CDC's initial fixture readiness was insufficient in two places. First, a stale
B1 retirement could consume B2 without correlating the actual occurrence. The
real protocol negative made this a concrete acceptance gap. The correction
bound each request/echo to the current held ordinal and retired work on failure.
Second, host failure/continuation/readiness paths could miss a late body event,
write to a removed node, resurrect controls after failure or publish PASS from a
stale response. The host-only return made failure terminal across asynchronous
boundaries, used the authoritative held view and saved original A document-finally
witness. These were two genuine review returns across the slice. Decomposed
assignments and initial unreturned author self-checks did not reset or inflate
the five-return budget. Exact failed inputs and limitations remain preserved.

An emitted property is not the source value merely because its name looks right.
Direct full affected-chain inspection caught native Map iterators referenced
without invocation, plain numbers incorrectly read as cells, expression-position
async blocks and free bindings. Source lint with warnings as failures, actual
normal build, explicit module/classic grammar checks and lexical/type inspection
address different failure modes. The future prompts should put them before
browser release without adding a new generic verifier or changing the compiler.
The brief unpinned debug-binary invocation was a coordinator/tooling mistake,
not a compiler finding. The pinned release reproduced the graph byte-identically.
The missed-version-path exit127 and all such historical exits remain explicit.

The operator lane stayed useful during fixture work: exact frozen product bytes
ran affected S2, original finite SSE, response and lifecycle regressions in both
formats while CC finished timing inputs. Byte equality retained earlier upstream
proof where applicable. Current candidate graphs and startup still received real
native checks. This saved duplicate runs without substituting source presence
for execution. Large archives and compact live views stayed separate, retaining
the earlier 64KiB lesson. A lifecycle ESM attempt failed because an operator wait
used the wrong case label and crossed a safety deadline. Preserving it, fixing
only the operator binding and using a fresh unchanged guarded process produced
an attributable passing run. The source stayed unchanged for that repeat.

Evidence precision still required active correction. Handler identity was partly
structural, not a browser pairwise-reference observation. A cleared timeout's
retained handle value is not a still-live timer. Pre-retirement server state is
not its later response-created snapshot. A body read rejection is not a Fetch
promise rejection. The independent receipts and narrow preserved addenda retain
those distinctions rather than rounding them into parity claims. No TCP or modal
text inference was needed. An unused-helper compile warning is not a new or old
source warning merely because another run had the same count.

For S05, keep the single real trigger engine, spec-array ownership and original
native observer records explicit. Preserve S04 live queue/resource state while
testing force reinitialization. Recorded listener-array differences and the abort
marker are concrete handoffs. Use callback-driven body readiness, finite actual
case actions, bounded current views and exact full receipts. Put newly authored
case predicates through source/upstream calibration before candidate execution,
and keep early author checks within one integrated initial handoff rather than
serial speculative returns. The recommendation will be evaluated against actual
S05 guard failures/review returns and native evidence quality, not assumed useful.

S03 recommended prebrowser source lint and emitted binding inspection. S04 used
both before the frozen native batches and preserved actual initial failures.
Those checks caught fixture faults early. The differing scope and operator
steps prevent a controlled claim that this method reduced overall effort.
Follow-through in S05 will compare the actual defects caught before freeze,
remaining false-green predicates and native receipt quality within its own
unchanged acceptance contract.

No new structural slice or arc is needed from this work. S05 retains
trigger/process/force, S06 swaps/style/settle, S08 navigation keepIndicators,
S09 public/malformed input/logging and S10 assembled validation. Original finite
vendor SSE proof does not clear persistent Arc04 entrance. CDC remains responsible
for completing acceptance and the next usable opening under the existing Arc09
authority. The final exact-source gate and independent review retain their own
evidentiary responsibilities.
