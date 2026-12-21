# L3 release preflight

2026-12-21. GitHub and the clean local checkouts agreed on compiler
`c11e41bf88dc3ad737304cb107819621aca9a437` on `release/0.6.x` and
Book `60da4c0a275446f087259f9fd9a839067c890d35` on `main`.
Published planning was `5d088382`. This draft lives on the existing local
planning branch, which includes separate unpublished work.

The real native CLI was the freshly rebuilt release binary, SHA-256
`79adcd2b4a455025e7ecb527953f9f457b9d5aeb76dadb4fdb678ec332ebee83`.
The Public and browser probes used the five staged packages produced on the
exact prior L2 verification pin. The staged expander and release source
matched at SHA-256
`b9932859c4de1082bdf6222c92c0ecf1f3e2daaaf6b3cf4ef3ef12221b652246`.
Run native `lykn check`, `lykn compile` and
`lykn compile --strip-assertions` on real `.lykn` sources. Use the
[existing staged compiler driver](../../arc13-local-parametric-construction/artifacts/replay/compile-public.lykn)
for strict Public and the browser API. Run successful emission in Deno 2.9.6
and keep compiler status separate from program status.

## Observed release behavior

| Witness | Native check, checked and stripped | Staged strict Public and browser |
| --- | --- | --- |
| Monomorphic qualified `Result`, complete match in a call argument | Accepts and prints `0` | Accepts and prints `0` |
| Applied `Result<number,string>`, complete direct-root or call-argument match | Rejects the case head with a generic owner/constructor alias error | Rejects the pattern with unresolved `Result.T` and `Result.E` |
| Same applied subject, omit `Err` | Same alias error | Same unresolved-parameters error |
| Typed `Option<number>` result, build `Some` from the selected `Ok` payload | Rejects the pattern head and cannot prove the extracted constructor argument | Rejects the typed-bind initializer for lack of a direct constructor or proved value |
| Nested `Result<Option<number>,string>`, with and without the inner empty case | Same alias error for both | Both stop at unresolved `Option.T` |
| Direct `:any` formal, forged tagged object, qualified generic cases with unguarded fallback | Accepts and returns `unknown` through the fallback | Rejects at unresolved `Option.T` |
| Same `:any` source with the fallback removed | Missing unguarded fallback diagnostic | Rejects at unresolved `Option.T` |
| Actual `Reflect:set` through alias of writable `Option:Some` | Both emitted modes print `changed` | Both emitted routes print `changed` |

The complete and incomplete applied patterns currently fail before a
meaningful coverage check. The writable control proves an observed payload
can change through an alias. The [prior erased ABI replay](../../arc13-local-parametric-construction/cdc-verification.md)
separately checks the owner brand and writable field descriptors.

### Smallest paired witnesses

This complete program currently reaches the generic alias or argument error
above. At L3 it should print `0`. Removing the `Err` arm should identify
the missing sibling. The current monomorphic control uses
`(type Result (Ok :number value) (Err :string error))` and an ordinary
`(bind reply (Result:Ok 0))` with the same match.

```lisp
(type (Result T E) (Ok :T value) (Err :E error))
(bind (:Result :number :string) reply (Result:Ok 0))
(console:log
  (match reply
    ((Result:Ok amount) (* amount 2))
    ((Result:Err reason) reason)))
```

This program prints `changed` in all four emitting routes:

```lisp
(type (Option T) (Some :T value) None)
(bind observed (Option:Some 42))
(bind writer observed)
(Reflect:set writer "value" "changed")
(console:log observed:value)
```

Pair it with a typed projection and require a source diagnostic or fresh
validation on writable output, before relying on a claim about the
extracted type. Pair a frozen-outer product with a separate nested mutable
referent so freezing the first object cannot satisfy that control.

## Source seams

- Native `analysis/parametric_construction.rs` already resolves ordered
  application terms and substitutes recursive field types during
  construction. `analysis/mod.rs` runs it before the separate match
  observation pass. The construction pass returns diagnostics, while
  `analysis/match_subject.rs` retains declaration/case/origin evidence
  without a channel for the applied arguments.
- `analysis/lexical_owners.rs` already authenticates qualified pattern
  occurrences and lexical ownership. Use `match_subject.rs` for evaluated
  position, provenance and invalidation, and `match_check.rs` for
  coverage/reachability. The current proof is conservative around
  non-literal guards and observable patterns. The native emitter already
  captures selected payload values before the corresponding guard.
- Public `packages/lang/expander-core.js` keeps its L2 constructor
  `valueFacts` within the construction pass. The existing
  `surface-type-context.js` route has nominal match evidence. The
  preflight diagnostics are consistent with a generic expression walk
  seeing case heads as constructor uses. A pattern-aware traversal and
  an authenticated handoff of current field evidence are needed on both
  compiler families.

The independent Public/browser replay also exercised a monomorphic
missing-sibling diagnostic and a successful monomorphic nested structural
pattern. An attempted generic object payload failed construction before
pattern checking. Use a nested ADT built inside an admitted typed bind
as the initial nested coverage witness, and keep the object control for
the open field case.

## Budget and sequence

`make bundle-size-check` on the clean release tree measured 95,848 gzip
bytes with Deno 2.7.7, leaving 2,456 bytes under the temporary 96 KiB cap.
The prior hosted run on this commit recorded 95,844 bytes. The promotion
receipt and active gate use 96 KiB. The older 90 KiB wording in the
receiving sequence describes the earlier budget. Measure after
the first usable L3 implementation checkpoint and again at close. The
[packaged-size backlog](../../artifacts/browser-packaged-size-backlog.md)
owns wider size investigation.

The current release proves the writable baseline. The accepted
[receiving sequence](../../artifacts/parametric-delivery.md) still lists
F1 as an L3 prerequisite. Establish the frozen producer profile before
opening the implementation slices, then census and replay on the new pin.
