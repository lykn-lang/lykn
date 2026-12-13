# #11 source-module imports closing report

Implementer Luna 6/high attestation recorded by CDC on 2026-12-13.
Source branch `codex/lykn-11-source-module-imports` is clean at
`4e9cefec985ce54ab1a50a21c48d7bba9641bfba` (tree
`692c4e6ae2dfe4cd9263a2cac1a8e4fb72c5af14`). This is a locally committed
candidate for `release/0.6.x`. Integration and GitHub disposition have
separate authority.

| Ledger row | Implementer disposition | Evidence |
| --- | --- | --- |
| SI-01 | Done | Package-aware rewriting runs at actual import, re-export and literal dynamic-import emission. Objects and switch clauses remain data. The deepest declared workspace member owns its sources. Standalone run identifies unsupported source imports, and the compiler-only APIs retain the written specifier. |
| SI-02 | Done | Workspace run, build, dist and the deprecated alias handle the original two-file case. Real Deno checks and executes copied staged artifacts. The integration suite covers nested, transitive, side-effect, re-export, literal dynamic and ESM-safe cycle behavior. Existing baseline artifacts refresh on the next build. |
| SI-03 | Done | Referenced missing, escaping, symlink-escaping, cross-member and colliding targets fail. Ordinary JS inputs and external specifier handling are preserved. A real warm macro build staged directly after declaring a child omits the old duplicate child payload and keeps the parent's own source and JS. |
| SI-04 | Done | CLI and core idiom guides describe the package boundary. The real plugin project fixture uses distinct surface and kernel stems with its original assertions. Final full `make check` passed on the exact commit in a space-free checkout, including 482 documentation examples. |

[Initial assignment](cc-prompt.md), [iteration 01](cc-prompt-iteration01.md)
and [iteration 02](cc-prompt-iteration02.md) each remain available. The
[reproduction and verification record](artifacts/reproduction-and-verification.md)
holds the baseline comparison, failed review evidence, final receipts and
the sole supporting artifact for this slice. See the
[independent review](cdc-verification.md) and [CDC retrospective](cdc-retrospective.md).

## Bubble-up to Project 08

The delivered source-suffix route extends the recursive workspace behavior
accepted under P02 Arc16/S03. The CLI guide now distinguishes one-file
compilation from workspace resolution. Project 09 independently proved
`./helper.js` in the real `lib/htmx` gate. The fix makes source suffixes
available in later workspace work. Package layout and export behavior
retain their Project 09 ownership.

Independent review also found a pre-existing legacy dist behavior. A
deleted unreferenced source can leave a stale generated JS and declaration
in warm output. Project 08 owns the follow-up in its
[programme plan](../project-plan.md#follow-up-from-source-module-imports).
The referenced-source removal and declared nested-member duplicates
covered by the prompts are verified here.

Every SI row is accounted for. The observed space-encoded scaffold path
failure also occurs on the baseline. The repository gate passed from the
space-free verification checkout using the normal recipes. The issue and
release integration remain open pending the explicit delivery decision.
