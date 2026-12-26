# What should compose?

[Project21](../project-plan.md) · [Baseline and replay](inventory.md).
The notation describes relationships between types. The operator contract
below leaves the implementation mechanism and package delivery undecided.

## Composition spellings

On 2026-12-26 Duncan chose the following left-to-right operations in the
Arc01 reader review. The symmetry makes the relationship visible.
`pipe` has several meanings across programming languages and shell
environments. Use the mathematical names when introducing the operators.

| Form | Meaning | What reaches the second function |
| --- | --- | --- |
| `(>>> f g)` | Ordinary composition | The entire result of `f` |
| `(>>= wrapped g)` | Monadic bind | The context determines how to continue with `g`. Result passes an Ok payload. Option passes a Some payload. |
| `(>=> f g)` | Kleisli composition | For Result or Option, the value inside Ok or Some. Err or None skips `g`. |

Keep `->` for immediate threading. Both composition forms save a function.
The [S04 lesson](../arc01-reusable-typed-functions/artifacts/release-ab1706ab.md)
used a local `pipe`. The [S05 comparison](../arc01-reusable-typed-functions/artifacts/s05-teaching.md)
preserves that evidence and aligns the example, Guide 06, skill and Book
with the chosen spellings on their task branches.
Arc02 still needs to establish the typed Option and Result behaviour,
including error adaptation. The spelling alone settles neither generic
dispatch nor where the functions will be exported.

### Shared language contract

Duncan wants `>=>` available at language level to libraries generally.
He selected `>>=` as the value-first operation behind it. Define the
relationship once, with the first stage evaluated exactly once per call.

```text
((>>> f g) x) = (g (f x))
((>=> f g) x) = (>>= (f x) g)
```

The plain name `bind` still introduces a lexical binding. With a Result,
`(>>= r g)` has the behaviour proposed for `(result:and-then r g)`.
With an Option it has the corresponding Option behaviour. This choice
leaves the usefulness of named aliases for Project11 to evaluate.
The implementation must preserve a single context including a fixed
error type for Result. Neither operation implicitly catches exceptions
or adapts unrelated errors. Other contexts can have different rules.

Arc02 should demonstrate the same source operations for Option, Result
and a third library-defined context. Compare an explicit implementation
argument against statically resolved calls. Require lexical resolution,
single evaluation, correct payload and result types, and rejection of
ambiguous, missing and mismatched implementations. Include nested
calls, imported consumers, erasure and unused bytes. Check local names
against existing JavaScript shift and assignment syntax on both compilers.
Avoid a mutable global registry or a switch on constructor strings.
Any wider type-system work needs a scoped Project03 design. Project11's
[parametric contract](../../project11-adt-research/arc03-parametric-type-contract/arc-plan.md)
deferred higher kinds and type classes. No particular mechanism is
implied by the spelling decision.

### Lexical opt-in decision · 2026-12-26

Duncan chose lexical imports. Use the existing named-import grammar.

```lykn
(import "@lykn/fp" (>>> >>= >=>))
```

An importing module may take just one operation, or alias a binding
such as `(alias >>> compose)`. A nearer ordinary binding wins.
Other modules retain their own meanings. Preserve existing JavaScript
shifts and assignments wherever the names are unbound. A call to the
imported operator with incompatible arguments must never retry a shift.
Treat `@lykn/fp` as the intended local spelling. The published package,
evidence format and owner declaration are separate decisions. Track
[Arc02](../arc02-generalised-composition/arc-plan.md) for implementation.

### Reader example

The lead ran the following with `bin/lykn run --no-prompt --cached-only`
in `lang/.worktrees/0.6.x` on `release/0.6.x` at `ab1706ab`.
This native CLI check uses the typed S04 helper under the selected name
and fixes a middle argument in the next example for review.

```lykn
(func (>>> A B C)
  :args ((:function (:A) :B) first (:function (:B) :C) second)
  :returns (:function (:A) :C)
  :body (fn (:A value) (second (first value))))

(bind (:function (:number) :number) add-two (fn (:number n) (+ n 2)))
(bind (:function (:number) :number) twice (fn (:number n) (* n 2)))
(bind saved (>>> add-two twice))
(bind reversed (>>> twice add-two))
(console:log (saved 3) (saved 8) (reversed 3) (reversed 8))

(func format-item
  :args (:string prefix :number count :boolean active)
  :returns :string
  :body (template prefix ":" count ":" active))

(bind with-count
  (fn (:string prefix :boolean active)
    (format-item prefix 0 active)))

(console:log (with-count "items" false))
(console:log (with-count "tasks" true))
```

```text
10 20 8 18
items:0:false
tasks:0:true
```

The check exited 0. It covers local prefix calls only. The earlier
[operator probes](#a-runnable-spelling-experiment) have separate scope.

## 1. Ordinary composition

Use `->` for a value available now. Build a reusable function with a
closure when it is clearer. This works today with concrete inputs.

```lisp
(bind add-two (fn (:number x) (+ x 2)))
(bind twice (fn (:number x) (* x 2)))
(bind saved (fn (:number x) (-> x (add-two) (twice))))
```

A helpful abstraction should save the repeated plumbing when the stages
themselves are supplied by the caller. Compare the closure against a
two-function Lykn helper. Give the alternatives an unambiguous order.

```text
(f >>> g)(x) = g(f(x))            f : A → B, g : B → C
comp(g, f)(x) = g(f(x))           answer : A → C
(add-two >>> twice)(3) = 10
(twice >>> add-two)(3) = 8
```

**Recommendation.** Start with the left-to-right binary form. Require
a number → text → boolean example and the reverse-order negative case.
Nest binary composition before considering arbitrary arity. Derive
`comp` by reversing the operands if both orders earn their place.
Use `(>>> first second)` in Lykn sketches. The optional package name
and its public contents await review.

Test construction separately from calls. Evaluate each stage-producing
expression once in written order, run no stage during construction, and
reuse the same captured functions on subsequent calls. Preserve lexical
scope, fresh per-call values, source exceptions and ordinary argument
evaluation. Do not inject a receiver or additional array callback
arguments. Deliberately cross an opaque JS boundary and reject reliance
on missing static proof. No implicit awaiting, catching or fusion.

## 2. Partial application and checked callbacks

For an argument in any position, use a named closure. For expensive
fixed inputs, evaluate them once outside the closure or inside a factory.
A call in the closure body runs on each invocation. Decide whether
a helper improves this common case only after comparing source.

```lisp
(bind maximum (read-limit))
(bind within-limit? (fn (:number n) (<= n maximum)))
```

Test a captured cell separately from a primitive snapshot. Verify
shadowing, zero and false, repeated calls, receiver-based methods and a
throwing argument expression. Preserve existing multi-clause dispatch
and wrong-arity behavior. Reusing `_` as an argument hole would interact
with existing discards and ordinary expressions. Keep that spelling,
automatic currying, missing-argument overloading and new grammar out of v1.
[Project03 A7](../../project03-language-evolution/BACKLOG.md) addresses
placement of a value *during* evaluation and can be decided separately.

**First compiler question.** Can a checked function return a closure
whose input and output are known? Start with a concrete captured adder,
then quantify A, B and C at the outer head of a fixed-arity composer.
The returned function has one instance. This does not require passing a
universally quantified callback. Require the same typed binding rules
in a standalone file and beside generic declarations. Keep a single
inferred instance at a stored use. Diagnose mismatched stage boundaries,
missing evidence and incompatible results even on skipped branches and
under stripping. Do not turn a local proof into imported authority.

If a pure Lykn helper cannot retain those guarantees, isolate the
smallest missing compiler fact. Compare an explicit closure to a
hygienic expansion only if needed. Require the same single evaluation
of stage expressions, capture, shadowing, diagnostics and output size.
An anonymous macro expansion cannot substitute for an importable
first-class function when a consumer needs a value. A source-only
fallback needs an explicit scope decision and leaves unmet rows visible.

## 3. Fallible composition

The recurring need is to adapt the **output of one function** before
sequencing it. Start with the [approved error design direction](../../project11-adt-research/artifacts/option-result-api-proposal.md).
For any unary function `f` and error constructor `wrap`, compare these
equations with an explicit match.

```text
adapt(f, wrap)(x) = map-error(f(x), wrap)
and-then-with(r, f, wrap) = and-then(r, adapt(f, wrap))
```

Put the mapping inside the next step. It may convert the new failure
only. Applying it to the output of the entire chain could relabel a
previous read failure as a parse failure. Check this with separate error
constructors, original cause references and an exact callback trace.

Ordinary composition suffices after the callback has been adapted.
Here is the construction, with no requirement for special reduced arities.

```text
read  : Path   → Result<Text, ConfigError>
parse : Text   → Result<Data, ConfigError>
check : Data   → Result<Config, ConfigError>

lift(f)    = r ↦ and-then(r, f)
load       = (read >>> lift(parse)) >>> lift(check)
load(path) = and-then(and-then(read(path), parse), check)
```

The same construction works for Option. Equivalently, two functions
returning a common kind of container can compose directly via
`(f >=> g)(x) = and-then(f(x), g)`. This is
[Kleisli composition](https://hackage.haskell.org/package/base/docs/Control-Monad.html#v:-62--61--62-).
For Result the error parameter stays fixed after adaptation. There is
no automatic conversion. The notation describes the relationship and
initially served as notation. Duncan subsequently proposed trying
the exact spelling and selected it in the [reader review](#composition-spellings).

### A runnable spelling experiment

The difference is which arguments are already in hand. Threading has
a value and some steps. Ordinary composition has two functions and
still needs the value. `and-then` has a wrapped value and a function.
Kleisli composition has two functions that each return a wrapped value.
Haskell uses [`>>>`](https://downloads.haskell.org/ghc/9.12.4.20260713/docs/libraries/base-4.21.3.0/Control-Category.html)
for left-to-right composition and
[`>=>`](https://downloads.haskell.org/ghc/10.0.0.20260917/docs/libraries/base-4.23.0.0/Control-Monad.html)
for left-to-right Kleisli composition.

```lisp
;; Proposed API, two ways to describe the same saved function
(bind read-retries (>=> parse-integer validate-retries))
(bind read-retries-explicit
  (fn (:string raw)
    (result:and-then (parse-integer raw) validate-retries)))
```

In [five runnable probes](composition-spellings.tar.gz) both symbolic
names work as local prefix function names without reader changes. The
ordinary closure returns 10 and 20. The optional case yields Some(42)
and None. The result fixture returns the identical parse error without
validating, validates 0 successfully, and reports a range error for 12.
This is a three-input control with a stub parser. Both specialized
helpers use broad function annotations. No shared dispatch, qualified
export, infix syntax, generic guarantee or library approval follows.
Try separate Result and Option implementations before considering a
common abstraction. Compare a readable name and the symbol in context.

I ran native checked and stripped, Public and browser on an export
of c69dbae3 and the [S02 functional input](../arc01-reusable-typed-functions/artifacts/s02-functional.md).
The 20 observation records and generated files matched byte for byte.
The first offline attempt lacked the usual DENO_DIR under a fresh XDG
root and stopped before compilation. Preserve the existing Deno cache.
Archive SHA-256 `5ae79c2a9c0be3ec3eef2a251d38317dd8062ea88e4433d62e36d091284c6ccd`.
Extract in a fresh tree after building the CLI and staging packages.
Replay from the root with the generated observer and its Lykn source.

```sh
deno run --config project.json --cached-only --allow-read --allow-write=target/p21-lead/operator,target/p21-lead/probes,target/p21-lead/numbers,target/p21-lead/lifecycle --allow-run=deno,target/release/lykn target/p21-lead/native-observe.js operator
```

**Decision test.** Run a local Option lookup and a Result pipeline
using explicit matching, closures plus ordinary composition, and the
smallest specialized alternative. Compare readability with Duncan and
record inferred types, emitted JS, bytes and error diagnostics. Require
a real passing constructor as callback, including
`ConfigError:InvalidRetries`, and a wrong-owner negative. Exercise the
[generic retry failures](../../project11-adt-research/arc06-option-result-and-propagation/slice01-local-result-design/artifacts/option-walkthrough.md#9-who-owns-a-retry-error).
Keep domain adapter names when they help. Use a private control for a
typed blocker and send it to the owner. Never infer package success
from the broad local carrier. Do not pre-approve `result:pipe`,
`option:pipe`, `bimap`, one-argument overloads or `and-then-with`.
The ordinary package must not import either family.

## 4. Does Lykn need transducers?

A unary stage that transforms a Result is different from a transformation
of a reducer. The latter receives the downstream reducing operation and
returns a new reducing operation. It can skip a value, emit one or emit
several. [Clojure's protocol](https://clojure.org/reference/transducers)
also handles initialisation, completion, state and early termination.
Partial application alone supplies none of that protocol.

**Recommendation.** Use native receiver methods and lazy iterators now.
Bound Arc02 to one comparison. Filter even numbers, multiply by ten and
take two. Use the same transformation over an array and a fresh generator,
delivering to both a sum and a collecting sink. Expect 60 and [20, 40].
Compare methods, a plain loop and one private reducer transformation.
Count source pulls, sink calls and intermediate collections rather than
claiming speed from smaller source. Record the cost of defining and reusing
the reduction in each style.

- Instrument the generator. Stop after the fourth input. Close it once.
  Test empty input, zero limit, early downstream stop, a throwing callback
  and two independent runs. Do not pull after termination.
- Give each run fresh state. Verify noncommuting filter/map order. A
  wrapped reducer's composition order can differ from left-to-right data
  flow. Prove the output and trace before reusing `>>>` or `comp`.
- If source/sink independence buys concrete reuse beyond the iterator
  baseline, propose a separate opt-in facility. Require an explicit
  completion and exception policy, reduced marker, buffered flush and
  cancellation tests before public delivery. Otherwise record the working
  idiom and stop. No stream runtime or speed target in Project21.

## Related work

| When | Candidate | Reopen when |
| --- | --- | --- |
| Next practical need | `as->`, nil-safe placement, correcting the free-function threading lesson | A documented middle-position consumer needs it. A7 and D-2607-K9RT already own the question. Correct broken examples independently of syntax. |
| Next practical need | Fixed leading/trailing partials, `flip`, argument adapters, `identity`, `constantly`, `complement`, `juxt` | Two real consumers repeat a closure and an ordinary typed function improves the example. Check receiver and arity semantics. |
| After the retry trial | `bimap`, `sequence`, `traverse`, Option/Result conversion, validation collecting multiple errors | Project11 sees repeated domain uses. Preserve first-failure semantics separately from accumulation. |
| After the reducer comparison | `into`, `transduce`, `eduction`, partitioning, scanning, iterator adapters | At least two sinks or a non-iterator driver benefit. Define buffering, close and completion first. |
| After synchronous composition | Async sequencing, cancellation, async iterators and concurrency limits | The Project07/15 reader needs them. Separate rejected promises from Result and preserve explicit await. |
| Later type research | Variadic heterogeneous chains, generic exports beyond the checked profile, higher ranks, constraints, effects, ownership | A small rejected consumer survives explicit specialization and typed closure alternatives. See [callback research](../../project11-adt-research/artifacts/callback-effects.md) and [constraints](../../project11-adt-research/artifacts/where-constraints.md). |
| Later optimisation | Fusion, allocation removal, memoization, trampolines, parallel folds | A measured workload shows a cost and a proof preserves evaluation order, effects, stack or cancellation behavior. |
