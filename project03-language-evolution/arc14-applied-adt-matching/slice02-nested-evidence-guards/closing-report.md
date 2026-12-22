# L3.2 · nested evidence and guards

**Private close verified on 2026-12-21.** This closes
[iteration 04](cc-prompt-iteration04.md) under the Operator-approved
temporary 108 KiB cap. The private compiler candidate is
`36da0b1496e1ffd2024b519e9530421993cda201`. The technical compiler pin
is `09e7f233` and the paired Book pin is `92919b4`.

| Ledger row | Disposition and evidence |
| --- | --- |
| Entry | Done. The Operator opened the slice from promoted compiler `b6f4a512` and Book `08118b45` with Sol 6.1/high CDC and Luna 6/high CC. |
| Baseline | Done. The [preflight](artifacts/preflight.md) and [checkpoint](artifacts/nested-checkpoint.md) record the promoted behaviors and retained controls. |
| Nested evidence and row coverage | Done. Native, strict Public and browser checks covered missing inner cases, product correlation, finite recursion, literal constraints, wrong owners and unknown-host fallbacks. |
| Guard fallthrough and effects | Done. The replay covered ordered reads, captured scalars, ordinary writes, a protected frozen scalar and a writable child of a frozen outer. Independent review reproduced the final protected-scalar and stale-reference controls. |
| Book | Done. The coordinator checked 38 fences, built HTML and EPUB, checked EPUB integrity and followed the lesson link in the in-app browser. [Verification receipt](artifacts/verification-receipt.md) |
| Composition | Done. On the technical pin, `make check`, the 310-oracle workspace and staged runs, 287 retained Slice 01 oracles, and 11 classic browser checks passed. The cap and documentation changes preserve the verified inputs. [Verification receipt](artifacts/verification-receipt.md) |
| Browser size | Done. The pinned CC and independent CDC runs both measured 100,530 gzip bytes below the approved 110,592-byte cap, with 10,062 bytes of headroom. [Size receipt](artifacts/browser-size-close.md) |

## Independent verification

The [CDC review](cdc-verification.md) records the exact cap amendment
and independently reproduced gate alongside the retained functional
evidence. The [retrospective](cdc-retrospective.md) records what the
opaque guard and its frozen counterpart taught the review.

## Durable artifacts

- [Preflight](artifacts/preflight.md), [nested checkpoint](artifacts/nested-checkpoint.md),
  and [technical verification receipt](artifacts/verification-receipt.md).
- [Opaque failed guard](artifacts/opaque-failed-guard.lykn),
  [direct throw in a guard](artifacts/direct-throw-guard.lykn),
  [typed formal](artifacts/pure-formal-typed.lykn),
  [formal wrong-sink control](artifacts/pure-formal-bad-sink.lykn),
  and [recursive frontier generator](artifacts/recursive-frontier-generator.lykn).
- [Final size receipt](artifacts/browser-size-close.md),
  [CC gate log](artifacts/cc-size.log), and [CDC gate log](artifacts/cdc-size.log).

## Bubble-up to the arc

Slice 02 delivers nested applied evidence, nested coverage and guard
fallthrough in its reviewed local scope. The paired private branches
carry the verified compiler and the Book lesson. Promotion and opening
Slice 03 retain their separate approval gates.

The temporary 108 KiB cap is the current private candidate threshold.
The 98 KiB failure remains in the record. The
[packaged-size audit](../../artifacts/browser-packaged-size-backlog.md)
remains queued for the longer-term decision. Slice 03 retains its
boundary and producer-composition scope.

The inherited native proof limit for guarded direct formals and
the registered direct-throw guard emission defect remain explicit.
The broader escapes, validation, conditional patterns and imported
evidence retain their planned boundaries. The scoped checks account for
all seven ledger rows.
