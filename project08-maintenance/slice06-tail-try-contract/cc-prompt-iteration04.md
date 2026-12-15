# CC source correction01/5 — guard new malformed-catch slice

Current issued correction, 2026-12-14. Predecessor implementation iteration02;
iteration03 was record-only. Source baseline for repair is clean
801524449018ee37297a84f78412ff5a372a5185 in the same attached task checkout.
Read this prompt, current slice plan/ledger and cdc-verification.md required-full;
original semantic/helper/commit/gate contract stays binding. Same explicitly
approved Sol6.1/high CC and separate CDC review. This is correction01/5, not a
reset of prior execution/failure history.

CDC has completed all commands; no build/process remains. You exclusively own
source/index/build again after dispatch. CDC will not mutate source. Repair only
the newly added native Return-tail try adapter's unsafe catch-shape boundary
and add targeted Lykn CLI regression; no legacy whole-parser/codegen rewrite.

## Actual failure and bounded recipe

Both `(func malformed :body (try 1 (catch)))` and its `:returns :number`
variant exit101/panic at emitter/forms.rs2698, parts[2..], on the current task
binary. Existing checked error recording can be bypassed by this later panic.
Before indexing/emitting a catch clause in the new adapter, guard its required
shape with the existing source-span/codegen diagnostic mechanism. Return an
inert lowering result under the recorded fatal error as existing checked
helpers do; never synthesize successful undefined output for invalid shape.
Preserve first-fatal policy and valid `(catch e)` empty-body/NoValue behavior.
This may use an existing earlier checked diagnostic on the annotated case; no
input-driven unwind may occur. No new public API, dependency or semantic option.

The legacy top-level empty-catch panic is separately retained in CDC record.
Do not expand scope to repair it, alter unrelated grammar or reopen #8.

## Meaningful actual CLI regression and validation

Add a Lykn test using real task native CLI for unannotated AND checked-tail
malformed cases; assert ordinary failure status (not101), no panic trace and
appropriate existing diagnostic. Cover output artifact noncreation/preservation
with actual -o path where applicable, using owned target paths. Include a valid
catch-binder/empty-body control so the guard does not reject that distinct form.
Use native source-span/error propagation conventions, no unchecked index/unwrap
reachable from this input, and do not weaken any existing test/oracle.

Run focused new/whole tail-try regressions, required make check and committed
citations on your repaired candidate. Preserve counts/exits/warnings and prior
green/failed logs separately. No source/gate bypass or test normalizer change.
Use explicit --only local source commit paths with both contiguous trailers.
Expected scope: emitter/forms.rs plus existing tail-try Lykn regression; disclose
any additional necessary path before committing. No integration/push/remoteCI.

Update allowed execution/proposed-done artifacts and canonical closing-report
with an appended/current correction section, retaining previous candidate
evidence and source pins. Do not edit plans/ledger/reviewer record or commit
shared planning. Return exact new commit/status and source/build ownership to
CDC after processes finish; TT-02/TT-03 remain awaiting independent review.

All authored helper/script/orchestration/validator/evidence-processing/JSON/
command-construction logic MUST be Lykn; native CLI direct invocation/simple
lifecycle only. No Python execution/parity exception; no new helper needed
beyond the targeted Lykn test. Existing task-write escalation applies; no
checkout relocation or other-model fallback. Persist through this bounded
repair and real checks; surface a concrete blocker, not partial permission asks.
