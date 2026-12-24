# Independent review · S01 local controls

2026-12-23. Luna 6 High CC wrote the [reader](artifacts/local-result.lykn).
Sol 6.1 High CDC separately wrote and ran the lexical controls and
replayed the reader, [helpers](artifacts/helpers.lykn), prelude and typed
tail experiments. The coordinator compiled the reader afresh in both
modes, tested the error adapters and compared outputs. The reviewers
used compiler c69dbae3, the promoted fs build and Deno 2.9.6. See
[packet and replay](artifacts/README.md) for exact commands, reports and
earlier attempts. Public and browser here mean checked API compilation
and execution under Deno. Native was exercised checked and stripped.

## What passed

- LR-01. Each of four routes passed 29 helper assertions including
  one exact ordered trace of eleven callbacks and eager arguments.
  The zero-argument absence handler, lazy recovery, nullish conversion,
  wrong-family callback results and thrown object identity were exercised.
  These are local monomorphic controls with open payload slots. The
  API's generic guarantees remain a separate package obligation.
- LR-02. All eleven file cases passed in both native modes. The complete
  [30 output lines](artifacts/reader.txt) agree byte for byte. Zero and 41
  reached increment. A missing file and a Deno denied-read fixture stopped
  at read. Malformed JSON stopped at parse. Array, absent own n, null,
  text, overflow to infinity and negative n each stopped at the first
  applicable check. The denial is NotCapable, not an OS permissions test.
  A separate async read returned zero. Async parity, writing and the
  unchanged Project07 comparison stay in S05.
- The reader catches NotFound and NotCapable at read and SyntaxError at
  parse. In a separate control the coordinator substituted the two host
  calls with a throwing function, retaining both catch bodies. On four
  routes each, eight reference checks proved the original exception
  survived each expected failure, and that a TypeError, a thrown number
  and the other stage's exception escaped unchanged.
- LR-03. Twelve independent sources on four routes yielded 48 compile,
  parse and execution sets. CDC's 487 checks span LR-01 through LR-04.
  Statement guards evaluated once, skipped downstream and preserved
  wrapper, payload and cause. Explicit conversion preserved the cause.
  Cleanup ran inside out. Awaited failure preserved identity. Rejection
  stayed exceptional. A user callback returned to its caller. Same-tag
  foreign and copied values did not match.
- LR-04. The [constructor baseline](artifacts/prelude.md) separates two
  full examples and seven focused sources on four routes. CDC reproduced
  all 36 route observations. S03 and R1 still own optional imports.

## What failed in the compiler

The tests below passed by reproducing defects. None is fixed in S01.

| Witness in the packet | Observed result | Consequence for Project03 |
| --- | --- | --- |
| cdc/fixtures/initializer.lykn | A generated function captured the return in both implementations. A later effect ran. Checked paths threw TypeError and stripped native wrapped Err in Ok. | D-2612-IIFE. Compare to the statement guard and preserve a real callback boundary. |
| cdc/fixtures/contracts.lykn and return-type.lykn | Early returns bypassed a positive postcondition and the declared number check. The ordinary expression control rejected the failing postcondition. | D-2612-RETN. Give normal exits a common return check after cleanup. |
| lead/tail.lykn versus value.lykn | All four accepted the typed explicit tail and emitted invalid JS. The implicit value tail printed 42 on all four. | D-2612-TAIL. Distinguish completed paths from expressions before wrapping the return. |
| cdc/fixtures/try-initializer.lykn | All four accepted ordinary try as a binding value and emitted invalid JS. | D-2612-TEXP. Define supported positions or diagnose at source. |

See the [discovery register](../../../backlog/discoveries.md#d-2612-texp--native-try-initializer-emits-invalid-javascript)
and [R2 handoff](../../../project03-language-evolution/artifacts/parametric-delivery.md#library-and-language-consumers).
The statement probe uses :void to isolate explicit control transfer.
The nested reader reconstructs Err around its problem. It does not prove
wrapper reuse. The separate CDC identity probe does. Local proof of
return control is a prerequisite to implementing the proposed language
form. A macro expanding to an initializer match would be unsound here.

## Coordinator replay

The SHA-256 check passed. An empty-directory extraction recovered 766
files, byte-identical to the staged directories. The extracted validators
reproduced 36 prelude outcomes and 487 CDC assertions. The archived
native helper repeated the 29 checks and exact callback order. Both
archived reader builds ran with fixture-only access and one denied file.
Each reproduced all 30 lines byte for byte. The separately linked Lykn
sources match the archive. Compiler warnings and prior failed attempts
are described in the [packet notes](artifacts/README.md).

## Decision boundary

LR-05 has an independent engineering review. Duncan retains the decision
on the [three proposed choices](artifacts/contract.md). The updated sketch
identifies its enclosing callable explicitly. Keep RP-01 and AD-09 open.
The later proof must cover every admitted checked and stripped path,
including postcondition failure, overriding cleanup, macro expansion,
unawaited promises, incompatible errors and actual imported owners.
