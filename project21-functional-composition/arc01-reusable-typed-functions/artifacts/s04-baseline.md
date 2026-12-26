# Saved composition on 6e5a5513

[Entry verification](release-6e5a5513.md) · [Inputs, outputs and scorer](s04-baseline.tar.gz)

## What the language already makes possible

A local function with a rank-one signature suffices to build a reusable
function. Its first parameter's result and its second parameter's input
must describe the same type. At the call, each stage must supply evidence.

```lisp
(func (pipe A B C)
  :args ((:function (:A) :B) first (:function (:B) :C) second)
  :returns (:function (:A) :C)
  :body (fn (:A x) (second (first x))))
(bind (:function (:number) :number) add-two (fn (:number x) (+ x 2)))
(bind (:function (:number) :string) show (fn (:number x) (String x)))
(bind saved (pipe add-two show))
(console:log (saved 40) (saved 8))
```

The four routes return text 42 and 10. The stripped definition becomes
`function pipe(first, second) { return x => second(first(x)); }`.
The direct closure with threading is also a reusable function.
Threading an available value through two forms alone executes those
forms immediately. There is no automatic pipe binding or new import.
A bare function annotation, an unproved named function or an untyped
slot is insufficient to justify specialization.

The `scalars/stages` trace shows A,B before the first call, then
A,B,f,g,f,g after two calls. The `throws` controls use a named
guard, effect logs and the same Error object at the catch site.
An exception during construction or argument evaluation prevents
later work. A first-stage exception skips the second. A second-stage
exception preserves the first call. The stored functions work on a
subsequent valid input. Method receiver, fixed argument and live
cell versus primitive snapshot controls work in ordinary closures.

## Two specific missing proofs

The arithmetic order test needs a stage that doubles its argument.
The direct type-changing test needs a natural text comparison. Exact
bindings for `(* n 2)` and `(= s "42")` fail separately even without
a composer. The explicitly wrapped `(? (= s "42") true false)` works.
Fix result evidence where the operators are resolved, retaining existing
scope and argument checks. Do not add a special case for a function
spelled pipe.

- A number may be infinite. Multiplying it by finite nonzero 2 cannot
  yield NaN. Multiplying it by either signed zero can. Check both operand
  orders, lexical replacements and the literal as represented after
  parsing. A computed or unproved operand cannot stand in for the proof.
- Check a real builtin binary equality over matching proved scalar
  operands. Neither shadowing the head nor an ill-typed nested call can
  inherit this evidence. Keep namespace handling separate.

## Reading the evidence

The lead used a clean export of 6e5a5513 from
`lang/.worktrees/p21-a01-callbacks`, branch `codex/p21-a01-callbacks`,
with the accepted release CLI and private staged packages. Each of
115 inputs has one native check and four routes (native and stripped,
Public and browser compiler entries under Deno). There are 460 records.
Scoring against the proposed contract gives 112 expected executions,
208 rejections, 84 unmet positive rows across 21 programs and 56 rows
for separate inspection. Both raw programs and reports matter. The
56 include mutation inside a callback, the standalone conditional
throw emitter defect, and numeric range and Infinity probes. The
`errors` and `throws` groups deliberately differ in how effects are
recorded. A mutable-property assignment meets the existing Public
fence. The log approach verifies the observable property in all modes.

The first two rejections in the `wrong-join` pair identify incompatible
middle types. A source error or a runtime failure alone cannot substitute
for the correct diagnostic. Read the negatives and controls individually.
The `routes` warning in the scorer is spurious. Its emitted code checks
membership via `routes.includes(row.route)`.

From an empty extraction run
`deno run --no-config --allow-read=base score.js base/export`.
It returned 1 and reproduced the preimplementation discrepancy list
byte for byte. Packet SHA-256
`c42d82ecb4d5579cf445850d46a23ddc892a5de2c28c43310d71203dc7187f88`.

## Literal representation

The [additional eight controls](s04-numeric-controls.tar.gz) use ordinary
unannotated bindings to isolate existing literal behavior from exact
callback inference. All 32 observations are separate from the table
above. Native integral emission clamps 10²⁰ (D-2611-NUMI). For the
exponent spelling `1e-10`, Public and browser output `1e10`. For 340
nines native emits a reference to `inf` and both JS paths emit `null`
(D-2612-LNUM). Decimal 10⁻²⁰, decimal underflow to zero, -0 and
9007199254740994 are adjacent controls. Preserve the ordinary contract
and keep reader and general emission policy separate from callback proof.
SHA-256 `6a2a7a6de4937a4de6b9e7da92db386a57456959bff3fa3d377b5cf5890b56d3`.
