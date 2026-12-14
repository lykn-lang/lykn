# Slice02 verification ledger

All six opening rows are retained. The focused audit evidence is locally
closed; the Operator has not accepted fixes or waived the recorded process
noncompliance. Actual verifier: separate Luna 6/high context, with root's actual
in-app browser observation separately attributed.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| EX-01 | Source, toolchain, surface-route and position population is explicit and release-pinned | Clean task home, source call-path map, tool hashes and frozen fixture inventory | correctness-grade | Operator audit | done | [Independent replay](artifacts/reviewer/independent-replay.md), reproduced | Source 904b13a5; 23 frozen sources plus four cold macro controls. No language census claim. |
| EX-02 | Identical local closed-ADT complete/missing controls reveal position-dependent native check/compile behavior | Real native CLI paired matrix, exits, diagnostics, generated fallback and runtime | correctness-grade | Prior Slice01 gap | done | [Independent replay](artifacts/reviewer/independent-replay.md), reproduced | 23 check + 23 compile calls; each six rejections, 17 acceptances. All 17 accepted native outputs executed: 12 success, five expected fallback throws. |
| EX-03 | Direct public, staged public and actual browser compiler routes are distinguished and tested | Actual build/stage/imports, generated outputs, runtime receipts and root in-app browser observation | correctness-grade | Operator route audit | done | [Independent replay](artifacts/reviewer/independent-replay.md), reproduced; [root browser receipt](artifacts/root/browser-receipt.md), independently observed | Each API route: 23 compiles, then 15 successful executions/eight fallback throws. Actual in-app browser: same 23 outcomes. Staged browser API under Deno is separately labelled. |
| EX-04 | Guards, usefulness, nested and finite/open/structural boundaries have discriminating controls | Guard-only/fallback, real duplicate, nested missing, bool exhaustive, open/structural controls and runtime | correctness-grade | Scope controls | done | [Independent replay](artifacts/reviewer/independent-replay.md), reproduced | Guard-only exclusion/real duplicate work; guard/structural fallback warnings are false; Boolean rejection contradicts Book. Structural-only acceptance remains contract boundary, not a settled rejection requirement. |
| EX-05 | Native embedded/macro route role is checked from cold local state with explicit limits | Real compiler-owned embed materialization and macro invocation, call-path evidence | correctness-grade | Compiler route scope | done | [Independent replay](artifacts/reviewer/independent-replay.md), reproduced | Four real macro controls; first-use absent embedded cache; materialized packages match pinned embedded tree. Native analysis follows expansion; no independent macro exhaustiveness checker claim. |
| EX-06 | Independent verification and planning close preserve findings without fixes | Separate-context replay of frozen evidence, row walk, report, bubble-up and retrospective | correctness-grade | Autonomous Mode contract | done | [Verification](cdc-verification.md), [closing report](closing-report.md), [retrospective](cdc-retrospective.md); independently reviewed closure | No source fixes or scope advancement. Empty Python invocation is disclosed noncompliance, not waived; Operator review remains pending. |

The complete read-only compiler audit does not imply implementation or release
validation. Full `make check` was not run; no compiler source/tests/docs changed.
Supplementary root-native focused suites passed [14/14 and 5/5](artifacts/root/focused-checks.md).
All setup failures, unrun combinations and the policy deviation remain visible
in the contributor records. The broader original census and full initial
Slice01 comparison retain their previous open gates.
