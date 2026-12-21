# F1.2 · monomorphic v2 exports and declarations

**Verified privately on 2026-12-21.** Compiler `9ff3fcae3b6c2fdd9c71709a4d5db5c321b7e4cd` on
`codex/p03-a15-frozen-outer-exports` and Book
`f7a2d1e780018cc2c0931e9610ebbc56d0fae0ed` on
`codex/p03-a15-frozen-outer-exports-book`. This closes the assigned
[implementation prompt](cc-prompt.md). The planning pin is this close
commit.

## Ledger walk

| Opening row | Disposition | Verified result |
| --- | --- | --- |
| Versioned exports | Done | A selected explicit exported owner retains its namespace and emits v2 token/case aliases. Unselected and default values use v1. Normalized ABI collisions reject, and legal nested names remain usable. |
| Private artifact pair | Done | Native creates fresh JS, declaration and ordered private manifest together. It rejects invalid sources and existing or reserved destinations. Verified cleanup removes owned incomplete files and preserves a concurrent writer's file. |
| JavaScript consumers | Done | Actual Node and Deno ESM accept direct and package imports, preserve forwarding identity, distinguish independent modules and enforce shallow freezing. |
| TypeScript consumers | Done | The generated declarations support strict narrowing and reconstruction, retain v1 writes, and reject selected outer writes and wrong nominal owners. Both the bare package and direct-file example checked. |
| Composition | Done | Clean release build, actual dist, full compiler suite, staged Public and browser routes, in-app classic bundle and 96 KiB size gate verified. |
| Paired Book | Done | §§14.4 and 16.6 cover the generated package and replacement. Six targeted default fences, exact TypeScript example, HTML and EPUB verified. |

See the [gate receipt](artifacts/gates.md), [independent
verification](cdc-verification.md) and [CDC retrospective](cdc-retrospective.md).
The final cleanup correction followed the first functional pass. It scoped
cleanup to paths the writer opened with `create_new` and added a real
filesystem preservation test. The final receipt uses the corrected pin.

## Artifact inventory

- [Gate receipt](artifacts/gates.md) and [replay](artifacts/replay/)
  contain the exact inputs, commands and emitted consumer observations.
- Compiler changes are in the native analysis, both native emitters and CLI,
  the Public expander and type context with matching embedded sources,
  Guide 05, and focused regressions. Book changes are the two chapters named above.
- Planning changes are this close set, the slice plan and ledger, and the
  parent arc's state and ledger.

## Bubble-up to the arc

F1.2 delivered the planned monomorphic producer exports and real consumers.
The `--adt-producer-out-dir` route emits a single source unit as a local
package. Referenced dependencies must resolve from the emitted module's
location. Public and browser produce JS for the trial. Native supplies the
declaration package. The private branches compose with F1.1.

F1.3 inherits the two profiles, the 348-byte browser margin and the
unchanged L2 control matrix. Applied producers and L3 handoff require
that composed proof. M1 retains trusted imported-owner evidence, and
M3 retains managed compatibility selection before publication or a
default change. Those boundaries match the current arc sequencing.
