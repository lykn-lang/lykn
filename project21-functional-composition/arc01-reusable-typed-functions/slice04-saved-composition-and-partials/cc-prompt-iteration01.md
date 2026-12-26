# S04 correction 1 — keep the new proof inside exact callbacks

Project21 / Arc01 / S04; OpenAI Luna 6 High CC reports to Sol 6.1 High CDC.
This is an active follow-up to preserved [cc-prompt.md](cc-prompt.md), issued
against reviewed planning `f0d7dffd` and the current uncommitted first product
draft on task base `6e5a5513`. Preserve the initial prompt. This file is
`arc01-reusable-typed-functions/slice04-saved-composition-and-partials/cc-prompt-iteration01.md`
relative to Project21. It is substantive correction **1 / 5**, not new scope
authority or a reset of the initial assignment.

## Finding and required correction — SC-03/04/06

CDC's source review found both new native builtin cases gated by
`inferring_callable_argument || current_generic.is_some()`. The latter applies
while checking an entire generic definition, not only an exact callback. JS's
new cases are gated by `checkingCallback`, so the native draft can admit unrelated
generic primitive bodies. Lead independently established these direct bodies
reject on the accepted base in all four routes. Their admission is outside this
slice; no broader primitive/generic return inference is authorized.

Before freeze, narrow the two new native cases to the actual exact callable proof
context, using existing callback/returned-fn machinery. Recommended: remove the
`current_generic` disjunct from these two additions, while leaving the preexisting
`+`/`-` rule and all other generic behavior intact. Confirm the concrete outer
rigid composer and exact/generic returned closures still gain their intended proof.
If another precise context flag is needed, justify its exact scope with these
paired examples. Do not widen JS to match a native scope regression.

Required-full before this change: this prompt and the current changed native/JS
primitive blocks. Required-full witnesses: lead task
`target/p21-lead/s04/base/export/target/p21-lead/rigid/inputs/{product,equality,returned,saved,nested}.lykn`;
required-data: corresponding `target/p21-lead/s04/base/rigid.log` all 20 route
records plus five checks. Read them in full; recover truncation now. Keep the
`nested` prior unsupported Public operation as a separate boundary.

The direct controls are:

```lisp
(func (scale A) :args (:A tag :number n) :returns :number :body (* n 2))
(func (equal A) :args (:A tag :number n) :returns :boolean :body (= n 2))
```

Both retain rejection outside exact callbacks. In contrast, the same multiplication
inside a returned exact `fn` and a saved result of such a factory must gain proof;
invoke the latter at 21 and observe 42. These checks distinguish a missing
feature from out-of-scope enrollment. Add product tests in the existing native
and paired JS homes for both retained negatives and intended returned positives.
Preserve builtin-head/macro and operand-order controls as in the initial prompt.

This finding is source-grounded; final behavioral confirmation remains required.
Preserve any first-draft executions if they were already run. Do not claim a
private CDC replay of the draft native executable occurred before it existed.

## Authorized adjacent teaching addition — SC-09/10

Lead explicitly authorized the relevant Guide00 summary repair, in addition to
the initial Guide06/skill/Book work. Before this teaching edit, read required
sections `docs/guides/00-lykn-surface-forms.md` “->> (thread-last)” and “some-> /
some->> (nil-safe threading)” in full, including their inputs and the “Putting
it together” example (base lines 938–984). Their free `items`, `filter`, `map`,
`even?`, `double` examples need actual local context or runnable data-last helpers.
Show argument insertion correctly, and distinguish immediate threading from a
saved function. This is the closely related summary cited by D-2607-K9RT;
it does not authorize a general Guide00 rewrite. Preserve method syntax,
nil/undefined semantics, 0/false continuation and Guide00's unrelated content.

Record this conditional read before editing; keep the initial timing and distinct
attempt obligations. Give CDC precise changed-path and fence results on return.

## Constraints, ownership and return

Everything else in the initial prompt and slice plan remains binding: local
scalar rank-one helper, both capped parsed finite nonzero literal orders, only
binary same-scalar builtin equality, no public API/grammar/import/effect expansion,
S03 opaque/mutable lifetime and fixed instances, separate numeric/ternary/FXCT
boundaries. No Python execution; all new tooling/fixtures/orchestration/JSON/scoring
is Surface Lykn, no scripting substitutes. Product Rust/JS/test homes remain valid.
No Git mutations. Lead owns all full gates/Git/history; CC retains task focused
Cargo/staging until explicit product freeze and return of the shared build window.

Add this prompt's required reads and source-cited readback to the existing
`target/p21-cc/s04/intake.md` before dependent edits. Use a distinct candidate output
directory; preserve failed/retried evidence and genuine actual counts. Return
SC-03/04/06 and SC-09/10 proposed disposition, focused tests, four-route controls
and source/mirror/stage identities to CDC. Report first working paired preview;
complete the remaining initial assignment before freeze. Independent acceptance
and lead's committed pin/full gates remain open.
