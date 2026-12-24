# What should a failed read mean?

**Decision draft for Duncan · 2026-12-23.** The [API proposal](../../../artifacts/option-result-api-proposal.md)
and the following three choices await review. The private reader runs
today. This sketch shows the **body of a synchronous reader function**
returning Result. Names describe stage roles in a future API. This is
neither a runnable top-level example nor the current helper spellings.

```lisp
(bind raw    (try! (read-result path)))
(bind value  (try! (parse-result path raw)))
(bind record (try! (decode-result path value)))
(increment-result path record)
```

Suppose the file contains `{"n":null}`. The first two calls succeed.
The decoder returns an Err identifying the source, field and explicit
null. The function returns that very Err. It never increments the
record. With zero, all four stages run and the answer contains one.
No write happens in this trial. A caller can still choose to recover,
log, retry or translate a failure with an ordinary match.

## A · Keep the libraries independent

Recommend two opt-in roots, `@lykn/option` and `@lykn/result`, in
`lang/lib/option` and `lang/lib/result`. Each owns one canonical declaration.
Neither imports the other. Keep explicit matching available permanently.

| Value-first operation | Contract |
| --- | --- |
| Construct | `Option:Some` takes one value. `Option:None` is a constant. `Result:Ok` and `Result:Err` each take one payload. |
| map | Transform Some or Ok once and rewrap even nullish answers. Skip None or Err. |
| map-error | Transform Err once and rewrap. Leave success alone. Result only. |
| and-then | Call once on presence or success and return the callback's same-family answer directly. Otherwise skip it. |
| fold | Run one handler and return its answer. The absence handler takes no argument. |
| unwrap-or | The fallback argument is evaluated eagerly. |
| unwrap-or-else | Approved for Option during the walkthrough. Invoke the zero-argument fallback only on None. The private trial used fold to exercise lazy recovery. The new helper still needs its own tests. |
| from-nullish | Only Option translates null or undefined to None. Zero, false and empty text stay present. Explicit Some(null) and Some(undefined) stay present. |

Synchronous helpers promise the case and payload on skipped branches.
Do not require wrapper reuse there. No automatic promise chaining, implicit
catching, throwing unwrap, cross-family conversion or new global constructors.
Wrong-family arguments or invalid and-then results are misuse. Diagnose
when statically provable and raise TypeError at a dynamic public boundary.
A thrown callback exception must escape unchanged.

Put adapters at the operation that understands the failure. Keep fs usable
as it is. A reader translates agreed host I/O errors at the read call and
SyntaxError at JSON parsing. Keep unrelated throws intact, including
defects in later processing. Preserve the actual cause object and path.
Decode record shape, own field, missing vs null, type and finite number
before applying a separate domain predicate. Report the field and reason.
Eventually use one application error ADT and an explicit map-error for
stage-specific translations. Do not make every caller know the host API.
The private concrete carrier and its fixtures do not define a public codec.

## B · Make propagation a source return

Recommend `(try! expression)` for Result alone. It consumes one **resolved**
Result. Inspect one evaluated operand, project Ok once or leave the
lexically enclosing source callable immediately with the **original Err**.
Ordinary `try` still handles thrown exceptions. There is no thrown sentinel.
An error value cannot trigger an enclosing catch simply by propagating.

Allow Result<T,E> to exit a function returning Result<U,E> through Err.
The inactive success parameter supplies no field in Err. Check the same
owner, proven failed variant, identical resolved E and compatible runtime
representation. This is a case-specific rule, never a cast between
arbitrary applied values. Preserve wrapper, payload and cause identity.
Different E requires explicit mapping before propagation. That mapping
can construct a new wrapper. If the representation cannot establish these
facts, diagnose the use and revisit the protocol before relaxing identity.

## C · Recognize a declaration, never a spelling

In S02, use a private test registration for one resolved local declaration
and its exact unary success and failure cases and payload slots. No global
name hook, tag duck typing or implicit user opt-in. A renamed binding
resolving to that declaration works. A new declaration with identical
spelling does not. Keep the prototype out of normal language delivery.

In S04, validate the optional producer's protocol against its resolved
module identity, type interface, variant identities, payload parameters,
runtime implementation and ABI. Carry that evidence through aliases.
A second independent owner, stale or inconsistent metadata, copied object,
unsupported dynamic operand or merely similar declaration is insufficient.
Reject an unproved use at source. Never infer proof from freezing alone.
Do not promise a public extension mechanism in v1.

## How to prove the design

[Parent matrix](../../arc-plan.md#propagation-contract) and
[Project03 R1 and R2](../../../../project03-language-evolution/artifacts/parametric-delivery.md#library-and-language-consumers)
govern delivery. R2 should first give explicit returns and early exits a
common source completion path. Lower inside the enclosing callable before
creating expression helpers. Preserve evaluation order, short circuits
and the selected branch. Compare against an independent explicit statement
guard with a trace. An equivalent-looking expression that returns from a
generated function is an invalid oracle.

| Required comparison | Acceptance observable |
| --- | --- |
| Direct expression, binding initializer, nested let, selected value match, ordinary macro expansion | Run preceding effects once, operand once, success projection once, only selected branch. On Err skip remaining effects, preserve all three identities and exit the same source function through any generated scopes. |
| User function or callback nested inside another | Only the inner source callable exits. Its own compatible return type is required. The outer caller can continue. No jumps across user callbacks. |
| Async function | An explicit await on a promised Result precedes try!. Never infer await. Existing fs macro expansion stays separate. Fulfil with the success computation or original Err. A rejection stays the original exception unless deliberately adapted. |
| Nested try, catch, finally | On either exit run each applicable cleanup once, inside out. A finally that throws supersedes the pending return. A real exception remains catchable. An Err alone never enters catch. |
| Return checks and postconditions | Evaluate the return value once. After cleanup, check the effective normal exit once, including Err and explicit return. A failed postcondition fails the call. If cleanup throws, skip the normal-exit check. Stripping removes checks without removing evaluation or cleanup. |
| Type change, lookalikes and positions | Positive changed-success case and explicit mapping. Reject changed error type, foreign owner, tag copy, unproved input, unawaited promise and incompatible target. Require source locations and actionable diagnostics. |

Start with statement and binding uses in ordinary functions. Add nested,
async and macro-expanded uses only as their controls pass. Diagnose every
unsupported position, including top level, parameter defaults, generators,
guards, cleanup bodies or macro definitions without an admitted target.
No accidental acceptance via JavaScript parse failure. Repeat on native
and Public checked and stripped, with browser entry checks and actual
module consumers when imported. The private observations are baselines,
not a claim that the matrix already passes.

## Sequence and limits

After Operator approval of B and C, open the Project03 completion work
and S02 local proof. After A, coordinate S03 and R1 to retire implicit
analysis entries alongside real imports, diagnostics and independent
graphs. Both tracks must pass before S04. S05 compares the original
Project07 control, explicit matching, typed helpers and propagation on
real sync and async reads and writes. Pair guide 05 and Book §10.8 and
Chapter 16 with migration, §9.5 and §17.4 with control flow. Keep the
reader, guide, Book and human source review obligations open. No package,
compiler syntax, migration or release is approved by this draft.
