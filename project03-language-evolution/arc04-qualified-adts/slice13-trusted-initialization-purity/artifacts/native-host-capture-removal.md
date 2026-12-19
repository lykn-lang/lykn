# Slice 13 native exclusive host capture checkpoint

2026-12-19. The approved
[host capture assignment](../cc-prompt-iteration05.md) follows the
[public case checkpoint](native-public-case-projections.md).
Luna 6 High implemented the change. Sol 6.1 High independently
reviewed and replayed the candidate.

## Ownership and evaluation

The native checked runtime opt-in lowers private `HostReference` values
using the existing type and alias reservation. A slot gets one eager local
capture or one named import when its root is shadowed. The writer checks
the exact expected slot, alias, read and leading position before wrapping
a local read in an annotated zero-argument call. It never moves use of the
captured value into the wrapper. Original owner tokens and case projections
stay scoped to their own producers.

Shadowed roots select one fixed stable-only ESM data module. Its nine
exports use individually annotated eager reads in the existing order.
The decoded module from different producers with different named imports
matched byte-for-byte. The compiler builds that module from the closed
slot list. Only native stable lowering selects it. The default module
still decodes to SHA-256
`03f258528fb235a6331cf7b142b95e7d8075095e9b56d9f83761aaab64b2b`.
The decoded stable helper SHA-256 is
`17be60de99acaf13fb361c1d3aaa0736d7ebe080cb0bb7669f55a4c08b1a5046`.

## Removal and retained behavior

These bytes are minified application ESM from the real pinned esbuild
0.27.4 and native stable generations before and after this change.
The tool SHA-256 is
`6d728a9e07e92beca9a042b2a35e76185a0a02ab5b4c494c71bdd5e738c22e95`.
The runtime is Deno 2.9.6. The
[frozen ownership inputs](bundle-removal-fixtures/README.md) and bundle
recipe remain the comparison baseline.

| Entry | Before | After |
| --- | ---: | ---: |
| Dead public or private owner, local capture | 88 B | 71 B |
| Dead public or private owner, fixed shadow helper | 154 B | 118 B |
| Combined dead public owners and live factory | 1,449 B | 1,396 B |
| Shadowed producer with live shared array capture | 1,792 B | 1,781 B |

The dead unshadowed lanes lost their `Symbol.for` read. The dead
shadowed lanes lost `Symbol.for` and `Number.isNaN`, and the helper's
executable contribution fell from 36 bytes to zero. The metafile still
describes the helper as a source input. Its output contains no helper
bytes and no external import edge. With annotations ignored, esbuild
retains the original owner and captures in the diagnostic bundles.

The shared shadow fixture keeps one `Array.isArray` capture referenced
by both the live fielded factory and an independent named guard. The
dead numeric case and its exclusive `Number.isNaN` capture disappear.
The factory, singleton and owner identity pass. The producer, explicit
side-effect dependency, successful argument and failing argument traces
match the baseline. The bad argument executes before the caught guard
error. A source getter and a user-written closure still execute their
effects. A user binding that collides with a generated alias keeps its
own value and forces the compiler to choose a distinct alias.

Ordinary JS and DTS matched the baseline and ordinary dist retained
its bytes where compared. Default observer controls still report
the eager throwing `Array.isArray` read on the shadowed route and the
established ordered capture and call effects. The actual compiler
still rejects the protected write in both ordinary and stable routes.
Forged host metadata in real portable JSON did not give its writer
hint authority and the user effect survived.

The existing [TDZ compatibility item](../../../../backlog/discoveries.md#d-2612-estz--esbuild-changes-the-top-level-forward-alias-tdz-error)
keeps its separate disposition. Native ESM preserved `ReferenceError`
and esbuild preserved the previously observed `TypeError` on both
ordinary and opted bundles before their arguments were evaluated.

## Verification record

Exact private source `c5528704cdea7047c0043f6aa9615a3917dc85d7`, tree
`94631b3da0e5f1f28482559528ea8ece01384060`. Debug CLI SHA-256
`5f513f435121896968c4bacb48707d73fae0f604c7d5ae9c57e942af68949c98`.
The [shared shadow fixture](host-capture-fixtures/README.md) preserves the
coordinator input. Sol's separate exact-final receipt is
`/private/tmp/lykn-s13-host-captures.eI5cvo53/sol/independent-final-result.md`.
It records 49 real esbuild builds, the execution traces, and two separate
shared factory/guard fixtures whose live alias capture stays intact.
The whole coordinator run is under `/private/tmp/lykn-s13-host-captures.eI5cvo53`.

Canonical `make check` exited 0 at the exact commit, with local loopback
enabled for the real plugin permission test. Rust and Clippy passed,
along with 1,803 JavaScript and Lykn tests (104 steps) and 491 compiler
documentation tests. Focused Rust tests reject missing, extra, malformed
or misplaced capture marks. The genuine macro and host-writer CLI witness
retains its original Deno trace. No Python was used.

This is independent acceptance of the native pinned removal and live
support checkpoint. Broader composition, the TDZ deployment decision,
paired Book work and promotion stay at their existing gates.
