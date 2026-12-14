# CDC verification: Slice02 exhaustiveness audit

**Independent reviewer:** Luna 6/high, 2026-12-14. **Execution:** CC Luna 6/high, independently reviewed. **Coordinator:** Sol 6.1/high. The Operator-authorized scope is exhaustiveness only at source commit `904b13a5a8564793f2c248461407a534db5e0a64` on `codex/project11-exhaustiveness-audit`. No compiler fixes, source edits, fixture repairs, integration or release action were authorized or performed.

## Review result

I independently rebuilt the pinned native CLI into a separate `target/reviewer/cargo` tree and replayed all 23 hashed fixtures. Native `lykn check` and `lykn compile` agree: 6/23 cases reject and 17/23 pass. The six rejections are top-level missing ADT, nested missing ADT, guard-only, Boolean literals, number literals and string literals. Four missing ADT matches in function return, function statement, bind initializer and call argument pass both native commands; their emitted native programs throw `match: no matching pattern` at runtime.

I separately replayed all 23 inputs through the direct source public compiler, the byte-identical staged public package, and the staged browser package compiler API. Each route compiles 23/23; generated outputs are byte-identical across route pairs. Each route's runtime has 15 successful executions and 8 fallback throws. The actual in-app browser result is independently attributed to root's [browser receipt](artifacts/root/browser-receipt.md): the production browser bundle observed the same 23 cells, 15 successes and 8 expected fallback throws. Deno API execution is reported separately from that browser observation.

The cold embedded/macro route was independently run with a fresh XDG cache and isolated Deno cache. The materialized compiler payload matches the pinned embedded package tree. A top-level macro-generated missing case is rejected after expansion; a missing return-position case passes native analysis and then throws at runtime. This establishes macro expansion followed by native semantic analysis, not an independent macro exhaustiveness checker.

## Ledger disposition

| ID | Reviewer verdict | Evidence and boundary |
| --- | --- | --- |
| EX-01 | Verified | Pinned source, tool hashes, 23-input manifest, and native/public/staged/browser/macro call map are explicit in [independent replay](artifacts/reviewer/independent-replay.md). |
| EX-02 | Verified | Independent native check and compile both report 6 rejections and 17 acceptances. Four accepted non-top-level missing closed-ADT cells were run and threw the generated fallback. |
| EX-03 | Verified | Direct source API, staged public API and staged browser compiler API were each replayed on all 23 inputs; browser package imports were confirmed resolving to staged `dist/lang`. Root supplies the actual in-app production bundle receipt. |
| EX-04 | Verified | Guarded fallback, duplicate, nested, Boolean, number/string and structural controls were compiled and run. Two false usefulness warnings are reproduced; duplicate warning is a positive control. |
| EX-05 | Verified | Cold materialization and real macro invocation were replayed with separate cache paths; expanded top-level and return-position cases were independently observed. |
| EX-06 | Verified | Independently reviewed the final slice plan/ledger, canonical close, CDC retrospective and parent/arc bubble-up; all six rows and the no-fix boundary remain explicit. Operator review is still pending. |

## Findings retained for Operator review

1. **Correctness-grade native position gap:** analysis checks direct top-level `Match` forms, but misses four expression-contained positions. Native commands accept them although emitted output throws for the missing constructor.
2. **Documented Boolean mismatch:** the Book says `true` plus `false` is exhaustive; native check/compile reject the frozen paired source with generic missing `_`.
3. **False structural usefulness warning:** after a partial object pattern, native compile warns that a reachable wildcard is unreachable; runtime reaches and executes that wildcard.
4. **False guarded-fallback usefulness warning:** a false-guard constructor clause makes the subsequent reachable unguarded fallback appear unreachable to native analysis; runtime executes it.
5. **Structural-only acceptance:** the native compiler accepts a structural-only open pattern and the runtime can throw when keys do not match. I retain this as an observed contract boundary, not a settled defect: Guide ID-04 scopes its exhaustiveness claim to type constructors, while broader Book wording may imply more. The Operator should decide the contract before proposing new semantics.
6. **Open scalar controls:** native rejection of number-only and string-only matches is consistent with the Book's wildcard rule; these are not conflated with the Boolean-specific mismatch.

No finding authorizes a fix. The full source call map, exact diagnostics, route commands and denominators, hashes, macro evidence, setup failures and process deviation are in [the independent replay record](artifacts/reviewer/independent-replay.md). CC's prohibited `python3 - <<'PY'` command with no body is disclosed there: exit 0, empty output streams and no created artifacts. It remains a process deviation and is not waived; this reviewer used no Python or handwritten JavaScript research logic.

**Limits:** no full `make check` because no source changed; no published or deployed package claim, no browser-engine/CSP matrix, and no fixes or Slice03 work. Root's actual browser evidence is one real in-app browser session over local HTTP. Coordinator close is independently reconciled; Operator review remains pending.

**Post-review native runtime completion:** after the initial 13 native outputs, I ran the four complete counterparts for function return, function statement, bind initializer and call argument. All four exit 0 and print `empty`. The native runtime denominator is therefore all 17 accepted native outputs (5 fallback throws including structural-only; 12 controls return successfully); the six native-rejected cases have no emitted output to execute.

**Planning stage check:** I independently confirmed all staged paths were within Project11; concurrent Project09 changes remained unstaged. `git diff --cached --check -- project11-adt-research` exited 2 solely for new blank lines at EOF in the raw `artifacts/root/match-check.log:21` and `artifacts/root/native-semantic-preparation.log:12`. These are original transcript endings and remain byte-preserved; no other staged whitespace finding occurred. This does not change the compiler evidence or source validation status.
