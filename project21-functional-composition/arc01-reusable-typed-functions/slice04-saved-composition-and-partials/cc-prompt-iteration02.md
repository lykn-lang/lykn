# S04 correction 2 — prove precise String/template operands uniformly

Project21 / Arc01 / S04; OpenAI Luna 6 High CC reports to Sol 6.1 High CDC.
Execute this preserved refinement after [iteration01](cc-prompt-iteration01.md)
and the [initial assignment](cc-prompt.md). Current language base is `6e5a5513`;
correction01 preview native CLI is
`b006ed80742ba60b225872fded56ac782627e2d3a2d01a4d93f89b4d73667bb5`, with
source/embedded/staged expander
`4015f809b6be03652a9fd073bdfdf954ae1509354680a28a9059863a8ac3eb63`.
This is substantive correction **2 / 5**. Preserve earlier prompt contents,
first-draft failures, test expectation repair and all relied-upon candidate outputs.

## Reproduced finding — SC-04/06

CDC's independent preview01 copied the above bytes. The 45-source core/context
set passes all 180 routes (84 executions, 96 relevant rejections). A separate
operand extension reproduces native false acceptance:

```lisp
(bind (:function (:string) :boolean) flag
  (fn (:string s) (= s (String ((fn (:number x) x) "bad")))))
```

Native check and compilation accept; checked execution throws TypeError and
stripped execution returns false. The template counterpart does likewise.
Public/browser reject compilation. An opaque String operand also supplies native
equality proof. Existing native String calls `check_expr` then unconditionally
returns string; template similarly ignores missing child evidence. Computed
inline calls lack result proof even when their bodies appear simple. New equality
must not treat those wrappers as proof of valid operands.

Evidence: task `target/p21-cdc/s04/preview01/{operand.log,data/operand/observations.json}`;
lead `target/p21-lead/s04/correction01/{operand.log,export/target/p21-lead/operand/inputs}`.
The lead's 26 paired specimens include eight scalar/named/sum successes and
18 unproved/invalid cases, each observed on four routes. Read the full sources and
report before edits; do not infer the source meaning from a filename alone.

CDC also compared five standalone controls using accepted and preview CLI bytes:
`preview01/{compare-native.log,compare-native.json}` and source inputs in its
`data/operand/inputs`. Native already accepts exact String(:any), template(:any)
and a direct rigid generic template. JS rejects these; scalar exact String and
template succeed all four. These are prior boundaries, not new successes.

## Binding lead decision and prescribed repair

Lead explicitly selected **uniform proof within precise callbacks only**, matching
Public, rather than a new equality-only flag. This intentionally narrows native
exact String/template acceptance. Apply the following rule when
`inferring_callable_argument` is active:

- String with its existing one operand must infer a proved primitive
  number/string/boolean/bigint input through normal `infer_expr`, then provide
  string result proof. Missing/opaque/Any/array/null/computed-inline evidence
  provides no precise string fact.
- Template must infer every interpolation/part in source order through the same
  normal path; every part must be a proved number/string/boolean/bigint. Static
  string parts remain valid. Check all parts once, including known invalid calls,
  and propagate normal effect invalidation between them. Do not infer a part's
  type from the desired template result or bypass nested checks.
- Leave the old non-callback template path, ordinary untyped forms, ordinary
  generic bodies and direct rigid-template boundary unchanged. Preserve head
  binding/macro authority and source ordering. No new context flag, ad hoc
  wrapper walker, general computed-inline invocation inference or unrelated
  coercion/predicate proof. Do not widen JS to accept native's former unknowns.

Recommended source change is local to the existing native `infer_expr` String
and template branches. Replace the current check-then-unconditional fact in the
precise context with normal operand inference plus primitive fact validation.
Reuse existing TypeTerm/BuiltinDtsType and invalidation helpers. Restore any
scoped state correctly; no fact preservation across opaque effects. JS already
uses the required primitive profile; paired tests should establish parity.

These newly rejected native standalone exact Any/opaque/invalid String/template
profiles are **intentional diagnostics**, per lead decision, and must be explicitly
tested and disclosed. Pair each with its nearest scalar/known exact-call success.
This is not a legacy compatibility promise; it also is not permission to alter
other inference. Check the actual historical exact examples. If a legitimate
historical exact example changes, flag it immediately to CDC/lead with the source,
before/after result and cause before claiming closure. Do not hide it in a rejection
total or change teaching to conceal a new defect.

## Checks and useful behavior to retain

Add focused native and paired Public/browser tests for String/template operands:
proved numeric/string/boolean inputs, stable captured scalar and known exact-call
results; named/sum controls; inline good-but-unproved and inline bad, opaque/Any,
array/null, wrong sum, nested wrong exact call, skipped nested wrong call, and
multiple template parts with effect/order controls. Include bigint only through
its existing type/proof surface, with no grammar additions. Preserve valid typed
greeters, number→text→boolean composition, the 45-source CDC core/context set,
local generic returned closures, exact callback arithmetic and prior diagnostics.

Lead's direct generic product/equality controls remain rejected after correction01.
The direct rigid `template` generic outside an exact callback retains its prior
native/JS boundary. Do not accidentally make it a success by processing every
generic body as a callback. Keep literal caps, signed-zero/underflow and head
shadow/macro controls, native stripping and normal exception behavior intact.

## Teaching label finding — SC-07/10

Lead observed the initial partial examples returned undefined in Public/browser
because a local function named `label` collides with statement-marker dispatch;
native had printed the intended strings. CDC relayed the finding while preparing
this packet. CC acknowledged native-only attempt04 and chose to rename to
`describe-item` before this packet's dispatch. Record that chronology honestly;
this paragraph does not backdate a durable instruction. Lead owns the separate
marker discovery, not this slice's compiler repair.

Use that ordinary descriptive function name and verify the full saved lesson's
actual stdout in all four routes, including literal 0 and false in partials.
Preserve the native-only original output and any JS failure already observed.
Do not alter statement-marker emission or redesign the partial examples to avoid
the fixed-position, capture-timing or receiver obligations. Finish initial and
iteration01 Guide06/Guide00/skill/Book teaching scope, without a general rewrite.

## Intake, ownership and return

Before dependent edits, read this prompt fully, the containing native String /
template and JS primitive-inference branches, all 26 lead operand sources and
their 104 route records, and the nine CDC operand controls/raw report. Add their
loaded extents, truncation recovery and source-cited readback to existing
`target/p21-cc/s04/intake.md`. Shared governing plans/ledger and previous required
reads remain binding. This is active CC implementation; after coherent intake,
proceed under the authorized scope without a new approval request.

All new tooling, fixture generation, command construction, orchestration, JSON
and scoring must be Surface Lykn; no Python execution or scripting substitute.
Product Rust/JS and established tests are valid. No Git mutations, release/main
writes or shared lead/CDC output mutations. CC keeps focused task Cargo/staging
until explicit freeze; lead owns all full gates, Git/history, DD-37/citations,
whole Book gates, publishing checks and archival. Use a new candidate attempt
directory and retain failures. Correction count is 2/5, including correction01.

Return focused tests, exact executed/rejected route counts and relevant diagnostics,
newly intentional native-only deltas, historical exact-example assessment, saved
lesson stdout, formatter/consumer review and fresh CLI/mirror/stage identities.
Report proposed SC-04/06/07/10 disposition and remaining work. Explicitly freeze
and release Cargo/staging only once the whole product/teaching assignment is ready;
CDC acceptance and lead's committed pin/full gates stay open.
