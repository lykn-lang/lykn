# S04 correction 3 — make threading placement observable in teaching

Project21 / Arc01 / S04; Luna 6 High CC reports to Sol 6.1 High CDC.
This teaching refinement supplements the active
[correction02](cc-prompt-iteration02.md), [correction01](cc-prompt-iteration01.md)
and preserved [initial prompt](cc-prompt.md). Complete all remaining compiler and
teaching work; this does not replace correction02 or authorize more compiler scope.
Current source is the in-progress task draft on base `6e5a5513`, Book task base
`94d727e6`. This is substantive correction **3 / 5**, counting the semantic
teaching repair openly, not a separate slice or an unlimited initial pass.

## Finding — SC-09/10

The draft Book chapter13/4-threading.md uses two unary collection helpers for
`->>`, so its result cannot distinguish inserting the value first from inserting
it last. Its following “same semantics” and Heritage prose also overstates the
relationship between the two forms and between Lykn and Clojure. Draft
chapter13/5-nil-safe.md illustrates last insertion with addition, whose
commutativity hides placement. Newly repaired Guide00 and skill examples repeat
the unary-only/commutative weakness. They now run, but do not yet demonstrate the
promised distinction. Lead explicitly requested this ongoing teaching repair.

Before edits, required-full: this prompt and the current changed Book chapter13/4
and /5, Guide00 thread-last and nil-safe sections, skill Threading Macros section.
Required-section: Guide06 ID-18/19 and their summary rows. Add a brief readback
to the existing `target/p21-cc/s04/intake.md`, recovering any output truncation.

## Required repair and recommended concrete source

Use at least one actual binary helper with the collection last in the Book
thread-last lesson; preferably make both transformations discriminate:

```lisp
(func larger-than :args (:number floor :array items) :returns :array
  :body (items:filter (fn (:number n) (> n floor))))
(func scale-items :args (:number factor :array items) :returns :array
  :body (items:map (fn (:number n) (* n factor))))
(->> #a(-1 2 3) (larger-than 0) (scale-items 2))
```

Required value: `[4, 6]`. Inserting the collection first cannot satisfy those
argument contracts, so the example establishes placement. Use the same principle
in the affected Guide00 and skill summary; do not merely rename a unary helper
to sound data-last. Keep actual local definitions and imported console context.

For nil-safe thread-last, use an observable noncommutative function, for example
`prefix(label, value)` implemented with template. `some->> "x" (prefix "A")
(prefix "B")` yields `"BAx"`; first insertion would yield `"xAB"`. Preserve a
null/undefined short-circuit with a later effect that remains unexecuted. Retain
explicit zero/false continuation, either in that same runnable block or a nearby
separate simple example. Do not imply these forms short-circuit on all falsy data.

State first-versus-last argument insertion directly. Qualify the Clojure heritage
claim to the shared insertion convention, with Lykn's receiver syntax and
JavaScript null/undefined contract described on their own terms. Do not claim the
two operators have identical semantics, nor claim every ecosystem detail is
identical. No external comparative research or broad Book rewrite is needed.

Guide06 ID-18/19 now warn that host methods require receivers, but retain
“ELIMINATED BY LANGUAGE DESIGN” status/headings while the summary table says
SHOULD. Make their local labels/status and summary consistent with the actual
host-interop boundary. Preserve any applicable anchors or update affected local
links if headings change. Retain Surface lexical capture and explicit host wrapper
guidance, with no new public API or general receiver-emitter repair.

## Verification and return

Run the changed teaching snippets through the actual native checked/stripped and
separately staged Public/browser compiler routes, retaining exact stdout, null /
undefined and 0/false observations. A compile-only assertion or addition/unary
example does not prove placement. Inspect the final source/prose together and
return affected fence counts/outputs and the actual lesson readability comparison.
Keep prior useful closure/factory/ADT, immediate threading and if-let/when-let
examples; preserve Book lisp fence conventions and normal Lykn CLI workflow.

All initial and correction02 compiler constraints and remaining work still govern.
No product inference, public API, grammar, package/import authority or effect-system
addition is authorized by this packet. Surface Lykn only for new tooling, fixtures,
JSON, scoring and orchestration; no Python execution or scripting substitute.
No Git/release/main/shared evidence writes. CC retains focused task Cargo/staging
until explicit freeze and returns that window to lead; lead owns full gates,
citations/history/size/whole Book/publishing/archive. Preserve distinct attempts
and failed/retried evidence. Correction count is **3 / 5**.

Return this prompt identity and proposed SC-09/10 disposition with the remaining
assignment results to CDC. Final independent acceptance and lead's committed
pin/full-gate receipt remain open; do not prefill closure or start another slice.
