# What parametric types can build on

**Arc03 S01 · 2026-12-19 · accepted locally.** The four [ledger rows](ledger.md)
close for the release-pinned research assignment. The next decision is
how to bind type parameters and instantiate a family. Syntax, compiler
work, Book changes and the wider contract remain open.

Lykn can distinguish two families whose constructors have the same name.
It can also accept a function that promises a string and returns a number,
then catch that mistake only at the call. A useful generic Result must
express something stronger. If a mapper changes the success value, what
evidence says the error value is still of the original type?

## What was verified

| Row | Finding | Evidence |
| --- | --- | --- |
| CW-01 | Constructor arity is checked before execution. A callback or return mismatch can survive compilation. Fresh and aliased subjects have different coverage guarantees. | [Source and runtime map](artifacts/current-types.md), [paired Alpha/Beta and nested controls](artifacts/selected-case-control.md) |
| CW-02 | A correct owner and tag can accompany a mutated payload. A helper's runtime result can cross ESM while its declaration says `unknown`. | [Foreign writes and revalidation](cdc-verification.md#foreign-mutation-and-validation), design controls below |
| CW-03 | Current local Option succeeds, bare prelude names still fail. The decoder distinguishes missing, null, invalid and valid. File failures leave the destination intact. | [Three prelude controls](artifacts/current-types.md#the-three-prelude-observations), [real files across three outputs](artifacts/file-replay.md) |
| CW-04 | The current Book and guides need precise claims about implicit imports, runtime checks and callback relationships. | [Independent disposition](cdc-verification.md#final-row-disposition), delivery owners below |

Luna 6 High returned the [research proposal](artifacts/cc-return.md).
Sol 6.1 High [reproduced the cases](cdc-verification.md) in a separate
release snapshot and recorded the [retrospective](cdc-retrospective.md).
The arbiter repeated the eleven-input matrix and 27 scope checks from
the retained sources in another clean checkout, inspected the errors and
outputs, and repeated the file, callback and omitted-case controls.
The snapshot is language `746202ca`, Book `33abd069`, Deno 2.9.6.
Private Slice 13 output contributed no evidence to this decision.

## Contract controls for S02 and S03

These signatures are mathematical notation. They make no choice of Lykn
grammar. Evaluate alternatives against both accepted and rejected programs.

| Proposed relationship | Must work | Must be rejected or explained |
| --- | --- | --- |
| `identity<A>(x:A) → A` | Return x. Instantiate once at number and again at string in the same module. | Return 42 with A abstract, even with no calls or only numeric calls. |
| `map(Result<A,E>, A → B) → Result<B,E>` | Change the successful payload, preserve E, skip the callback on Err. | Supply a callback expecting a different input or silently change E. |
| `map-error(Result<A,E>, E → F) → Result<A,F>` | Transform only the error and preserve A. | Apply the error callback to Ok or lose A. |
| `and-then(Result<A,E>, A → Result<B,E>) → Result<B,E>` | Call once on success and propagate an existing error unchanged. | Return an unrelated family or incompatible error without an explicit conversion. |
| `fold(Result<A,E>, A → R, E → R) → R` | Run only the selected handler, exactly once. Propagate thrown exceptions. | Accept unrelated result types without a defined common R. |
| Writable `Box<T>` | Preserve invariance. Invalidate payload facts when an alias or foreign function can write. | Widen a number box to a box accepting strings, write a string and continue treating the original read as a number. |

For each of `Some(42)`, `None`, `Ok(42)` and `Err("missing")`, test a
return annotation, parameter position, branch join, explicit argument,
no context and conflicting context. The first constrains T. The others
leave T, E and T respectively unknown. Require a useful error for
unresolved or incompatible evidence. An explicit dynamic input and a
failed inference have different meanings.

S02 should define binder identity, shadowing, application arity,
substitution and nested or recursive instances. Keep ordinary JS erased
and the runtime token per evaluated producer under the agreed design
direction. S03 should specify callback and helper-result evidence, joins,
dynamic boundaries and when validation restores a fact. S04 must settle
the trusted, versioned interface and assign the receiving Project03 work.
A matching tag alone supplies no imported type identity.

## Reader and delivery handoff

- Book §10.8 at the pinned revision promises automatic runtime imports.
  Guide 03 ID-25 already declares a local Option and uses qualified cases.
  Keep the current release example separate from the historical bare
  constructor failure. [Arc06 RP-07](../../arc06-option-result-and-propagation/ledger.md)
  owns that migration with Project03. Show both the missing-import error
  and an actual optional-package consumer before teaching the new route.
- Guide 05 ID-02 promises compile-time return checking. The verified
  discrepancy is [D-2611-RTCK](../../../backlog/discoveries.md#d-2611-rtck--guide-return-check-timing-is-contradictory)
  under Project07 Arc03. Pair Book §7.5, §10.7 and the named-boundary
  lessons with a rejected abstract body, a checked call and stripped output.
  Keep the documented fresh-subject limit until the broader proof exists.
- [Project03 Arc04](../../../project03-language-evolution/arc04-qualified-adts/arc-plan.md)
  owns local representation. [Project03 Arc06](../../../project03-language-evolution/arc06-adt-modules-and-library-integration/arc-plan.md)
  owns imported evidence. Pair Chapters 14, 16 and 33 with a real helper
  import, declaration inspection and the distinction between owner and
  payload validation. Preserve the [broader coverage handoff](../../artifacts/implementation-sequence.md).
- [Arc06 RP-08](../../arc06-option-result-and-propagation/arc-plan.md#reference-application)
  compares a typed file pipeline with the original Project07 application.
  Keep Guide 19 and the Project15 filesystem macro handoff in that review.
  The historical 66-case gate, staged macros, typed packages and human Book
  acceptance were outside S01.

## Replay the retained matrix

In a fresh scratch root, place a checkout of the language at `746202ca`
in `source`, the [fixture directory](artifacts/fixtures) as `baseline-cases`,
and [the matrix](artifacts/replay-baseline.lykn) and
[scope comparison](artifacts/s25-isolate.lykn) at the root. Select the
release CLI and Deno 2.9.6 on PATH and a prepared dependency cache.

```sh
(cd source && lykn build)
mkdir -p target/current target/s25-isolation
lykn compile replay-baseline.lykn -o replay-baseline.js
lykn compile s25-isolate.lykn -o s25-isolate.js
native=$(command -v lykn)
runtime=$(command -v deno)
deno run --config source/project.json --cached-only --allow-read=. \
  --allow-write=target --allow-run="$native,$runtime" \
  replay-baseline.js "$PWD" "$native" "$runtime"
deno run --config source/project.json --cached-only --allow-read=. \
  --allow-write=target --allow-run="$native" s25-isolate.js "$PWD" "$native"
```

The matrix records individual exits, including expected failures. Check
their diagnostic text and runtime outcomes against the review table.
The scope driver checks exit codes. Some used bindings attract unused
warnings as described in the [file receipt](artifacts/file-replay.md).
The modules, foreign writes, decoder, original application and historical
inputs are retained for the additional focused replays.
