# LC-02 / GC-02 · CDC interim verification

Reviewed 2026-12-26 by Sol 6.1 High CDC independently of Luna 6 High CC.
Scope is LO-01 / TF-01 review input only, on
`d0ef1e3d2c3f772af21d4e8ea36303365af81824` in
`lang/.worktrees/p21-a02-composition` / `codex/p21-a02-composition`.
No slice closure, public syntax, implicit dispatch or module changes are
accepted. Source remained clean. Lead retains Git, cross-compiler follow-up,
full gates, archival and operator review.

## Intake and independent execution

CDC read both complete slice plans/ledgers/prompts, the Project03 composition
intake, prior selection and library-author review, relevant current guides,
CC report and every new CC source. CC records complete required intake and
preserves original failures. Its final readback distinguishes current explicit
calls, proposed association and held dispatch; the report was corrected to
retain the settled consumer import spelling and the actual Public/browser
refusal. This is reading attestation plus independently inspected artifacts,
not a claim that receipts alone establish comprehension.

All CDC commands used the absolute current `target/release/lykn` in the task
worktree, SHA-256
`d0c3580117865373cbd116390e611dbbec3ee172d678802fb0ec8f98af3282d0`.
Logs below are in `target/p21-cdc/owner-selection/logs`; CDC-created sources
are under sibling `inputs`, generated outputs under `generated`.

| Reproduced observation | Exit / evidence |
| --- | --- |
| CC `joins-2.lykn`, check and run | 0 / 0; `cc-joins-{check,run}.log`; exact lines `3`, `n=3`, `none`, `r=4`, `early`, `later`, `w=5fg`. |
| CC `saved-1.lykn`, run | 0; `cc-saved-run.log`; same seven lines followed by `n=2`, `none`. |
| CC wrong owner, payload, changed error, unsupported `:implements` clause | Four exits 1; `cc-{owner,payload,error,implements}-check.log`. Actual join conflicts at 10:51, 9:51 and 9:59; extra type clause refused at 2:3. Callback definitions are otherwise well typed. |
| CDC `nonleading.lykn`, check, run, stripped compile and run stripped output | Four exits 0; `nonleading-{check-2,run-2,stripped-compile,stripped-run}.log`. Both runtimes print `value=0`. Generic named continuations retain exact specialization with payload slot 2. |
| CDC nonleading wrong E, owner and payload | Three exits 1; `nonleading-{error,owner,payload}-check.log`. Diagnostics identify fixed-E conflict, different nominal owner and number/string A conflict at the join. |
| CDC `skipped-continuation.lykn`, check and run | 0 / 0; `skipped-{check,run}.log`; exact lines `skipped None`, `original error`. Typed continuations would throw if called, proving absence/early error actually skips them. |

This native matrix has **16/16 expected outcomes: 9 successful commands and
7 refusals**. Compile success and runtime execution are counted separately;
no repetition is called a new backend. CC's own stripped compiles are
attested by its adjacent receipts; CDC separately executed its own stripped
control. These CDC executions do not claim Public/browser runtime success.

CDC additionally read lead-executed `target/p21-lead/owner-selection/order.log`,
`previous/order.log` and `staged.log`. The original forward-reference case
loses the input fact on Public/browser; moving the definition near its use
passes. Delaying a match across later work loses exhaustiveness evidence on
those routes; matching immediately passes. The two release comparison logs
show identical outcomes. Lead's staged-input variants of `joins-2.lykn` and
`saved-1.lykn` succeed on native, stripped, Public and browser with their exact
expected seven/nine output lines. These are distinct corrected-order review
examples, not a silent replacement of original sources or CDC reruns. Lead
owns routing the proof difference as D-2612-CORD and archive/pin reconciliation.

CDC's initial nonleading program used a monomorphic applied-return `func`
as an escaping callback. It failed before the join proof; original input
`nonleading-initial.lykn` and first check/run logs remain. The final positive
uses a genuinely generic `label-number E`. CC independently encountered the
same distinct restriction in `joins-1.lykn`. This is not reported as failure
of named generic callback instantiation. No product repair was attempted.

## Source-grounded boundary

The following are current-code locators at the pinned task commit, inspected
by CDC rather than accepted from CC's summary:

- Rust `crates/lykn-lang/src/analysis/parametric_construction.rs`:
  `collect_callable_signatures` at 1135 and `check_callable_bodies` at 1465
  collect and validate the local callable contract; `infer_named_callback`
  at 3466 checks positional arity and specializes input/result into one
  complete instance; `infer_generic_call` at 3655 collects call constraints,
  defers generic callback names and reconciles the instance; `unify_callable`
  at 6135 recursively checks nominal owner applications and function terms.
  Repeated substitutions must be equal. This supports exact signatures; it
  does not contain an owner capability association.
- JS `packages/lang/expander-core.js`: `instantiateCall` at 3867 recursively
  constrains function terms and same-owner applications; its deferred-name
  `matchInstance` at 3983 reconciles the named callback against expected input
  and result, and requires all named slots. These are ordinary generic call
  paths. Their presence does not establish parity for the entire example;
  lead's concrete Public/browser refusals remain decisive observations.
- `packages/lang/type-constructors.js:29` enforces exactly the current
  constructor clause and explains the unsupported type-local probe. Neither
  this refusal nor ordinary lexical lookup proves future owner selection.

## Disposition

The packet provides concrete native named implementations, actual join-level
negative controls, an independent non-leading payload example and a clear
unsupported mapping for Duncan's review. Native checks support the explicit
signature relation. They do not discharge automatic selection or shared
cross-backend support for its original order. Lead's staged-input controls add
shared-success examples, while the order-sensitive proof loss remains routed
and preserved. Lead owns final LO-01/TF-01 dispositions. Keep LO-02/TF-02 and all dependent
implementation gates held. The five-pass limit and prior evidence remain
unchanged.
