# A captured offset has to be finite

[Stored signatures](stored-signatures.md) · [Arc01](../arc-plan.md) ·
[Guide 05 at f388e149](https://github.com/lykn-lang/lykn/blob/f388e149/docs/guides/05-type-discipline.md#L43)

A number can be infinite in Lykn. The number guard excludes NaN.
That gives us a useful distinction between two superficially similar
examples in the [original inventory](../../artifacts/inventory.md).

```lisp
(bind by 2)
(bind (:function (:number) :number) add-two
  (fn (:number n) (+ n by)))
```

Adding the finite 2 cannot turn a number into NaN. An existing infinity
stays infinite and overflow can become infinity. In contrast, a factory
accepting every number as its offset can capture positive infinity.
Calling the returned function with negative infinity then produces NaN.
Changing the callback rule to admit arbitrary number addition would make
this example silently wrong even with a checked caller.

## Controls on f388e149

On native checked and stripped the precise slot capturing `Infinity`
was accepted. The resulting call actually produced NaN. Public and browser
still rejected the bind syntax. The equivalent broad factory ran on all
four paths, and all four reported true for `Number:isNaN`. A captured
string offset also slipped through native checking and printed 402.
Inspection of the generated JS confirms string concatenation.

One explicit source-level defense works on every route today.

```lisp
(func adder :args (:number by) :returns :function :body
  (if (not (Number:isFinite by)) (throw (new RangeError "finite offset required")))
  (fn (:number n) (+ n by)))
```

The calls give 42 for 40 and Infinity for Infinity with offset 2.
Creating the function with Infinity raises the intended RangeError
even under stripping. This is a runtime control with a broad return.
It establishes no static refinement rule.

## Consequences for S02 and S03

- S02 can accept a captured finite constant only when it knows the
  binding identity, the initializer and the absence of a conflicting
  shadow or write. Preserve the original rules for finite literal
  arithmetic. Reject missing proof at an exact slot. Keep ordinary
  broad callability and JavaScript interop.
- S03 should first show that a concrete typed closure can retain its
  argument and a fixed captured value, then return a generic capture.
  A function returning `(fn () value)` isolates this from arithmetic.
  For a precise adder the unrestricted original is a **negative**
  witness unless the implementation proves the actual result.
  Compare a factory that captures a known constant against a guarded
  factory. Document which evidence is supported. Keep general numerical
  refinement and changes to `:number` outside this assignment.
- Keep the Book specialization returning 42 and its wrong-input control.
  Tests for a precise local slot inside an ordinary function and for
  a skipped invalid call expose distinct traversal obligations.
  On native, nested-bad throws at runtime when checked and prints tea2
  when stripped. call-through-branch silently skips the wrong call.
  Record any unresolved positions explicitly before claiming generality.

## Reproduction

[Packet](slot-controls.tar.gz) SHA-256
`9e1e0f5ee6b46aecedc7d5a6b4d021c6c2c2ea9abfb6c466d5f5b6aae98e618a`.
Source lang/.worktrees/p21-a01-callbacks on codex/p21-a01-callbacks,
f388e149 with S01 release CLI and built packages. Deno 2.9.6.
Extract into an empty target/p21-lead. From the checkout run

```text
cp -R target/p21-lead/probes-extended target/p21-lead/probes
cp -R target/p21-lead/numbers-extended target/p21-lead/numbers
deno run --config project.json --cached-only --allow-read --allow-write=target/p21-lead/probes --allow-run=deno,bin/lykn target/p21-lead/observe.js
deno run --config project.json --cached-only --allow-read --allow-write=target/p21-lead/numbers --allow-run=deno,bin/lykn target/p21-lead/numbers.js
```

Read observations.json in each directory against the corresponding
extended copy. There are 31 slot inputs × 4 routes and 4 number inputs
× 4 routes. The earlier 18 include the two known invalid receiver
fixtures from the [first investigation](stored-signatures.md), so
exclude those eight observations. Four-route means native checked and
stripped, Public checked and browser entry checked in Deno. The leading
check status in the log always refers to the native CLI. This is
diagnostic evidence for the lead, separate from CDC acceptance.
