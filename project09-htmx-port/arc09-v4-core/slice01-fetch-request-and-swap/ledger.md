# Slice01 acceptance ledger

Final disposition, 2026-12-17: all seven rows are done for source
`4bcdf3c1daac66335659d953bbf94ebe75fd31c8` and the explicitly bounded Slice01
contract. [Independent verdict](crc-verification.md) and
[CC close](closing-report.md) govern; historical open/return records below are
preserved. Full core parity and source integration remain unclaimed.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RF01 | Public native basic verbs/action use real Fetch and exact v4 request shape/headers | Paired actual staged ESM/classic browser routes and server method/query/body/header receipts | correctness-grade | V4-ATTR-VERBS/FORM-VALUES/HTTP-HEADERS-STATUS | done | [CRC](crc-verification.md#rf-disposition); [matrix](artifacts/refinement07-native-service.md) | Basic forms only; full families remain Arc09 open |
| RF02 | Config mutation and strict ctx/request/FormData references persist across applicable stages | Observer retains actual references before mutation; server sees changed values; bodyUsed false before-response/true after-request | correctness-grade | V4-REQUEST-CONTEXT/EVENTS | done | [CRC](crc-verification.md#rf-disposition); [matrix](artifacts/refinement07-native-service.md) | Full lifecycle/before-response observations are primary; raw final snapshots corroborate |
| RF03 | Default-off and explicit inherited target/select plus data-hx alias agree with v4 | Parent bare decoy vs inherited target and direct child override, actual target/selection/sibling controls in four modes | correctness-grade | V4-ATTR-INHERIT/CONFIG | done | [CRC](crc-verification.md#rf-disposition); [matrix](artifacts/refinement07-native-service.md) | Append/extended selectors/full config Slice02 |
| RF04 | Cancellation/error/no-swap and terminal ordering match actual v4 | Config cancel: no request/finally; before-request cancel: no HTTP but finally; 418 response:error + swap; 204 unchanged; final cleanup outside finally event | correctness-grade | V4-REQUEST-CONTEXT/EVENTS/HTTP-HEADERS-STATUS | done | [CRC](crc-verification.md#rf-disposition); [matrix](artifacts/refinement07-native-service.md) | Real receipts and primary event observations; no generic no-lifecycle claim for204 |
| RF05 | Supported innerHTML processing preserves lifecycle and listener ownership | Process twice then one click gives one request; inserted control works once; removed controls are cleaned; selected result and sibling identity checked | correctness-grade | V4-DOM-SWAP/EVENTS | done | [CRC](crc-verification.md#rf-disposition); [matrix](artifacts/refinement07-native-service.md) | Single-task subset only; full task-list behavior and settle timing remain Slice06 |
| RF06 | Actual package/example supports cold ESM and public ESM/classic browser paths | Native source-built compiler, build/dist, fresh staged consumer, generated declarations/exports and actual classic bundle; example docs and make check | correctness-grade | V4-PACKAGE-FORMS; usable increment | done | [CRC](crc-verification.md#rf-disposition); [execution](artifacts/refinement07-execution.md) | Development subset/forwarding declarations, no complete public type/format or publication claim |
| RF07 | Independent review covers exact source, emitted startup and all native observations | CRC reproduces non-browser gates, checks source/served byte applicability, root primary/raw receipts, all row dispositions and bubble-up | correctness-grade | Autonomous Mode | done | [CRC](crc-verification.md); [CC close](closing-report.md) | Independent source/native verdict; final canonical-tree review retained separately |

## Initial independent readiness return

2026-12-17, source candidate58d1f2f: all rows remain open. The
[initial CRC source review](artifacts/initial-readiness-crc.md), SHA-256
`a4d9a1c932d73225105eaa27b8cd056729f66f4afdd78e2d5e241f7129d84874`,
finds that the helper ACK echoes candidate method/status rather than checking
literal HTTP expectations (RF01/02), and that cancellation's zero-request
counter is path-scoped (RF04). RF07 therefore withholds readiness. It is not a
product defect or a failed IAB observation. Source build/cold identity/staging/
IIFE/example/route-200 reports remain doer-attested at their recorded inputs;
none is promoted to an independently accepted RF. Refinement01 addresses those
oracle gaps and completes the originally required full/native/review gates.

## Refinement01 independent return and refinement02

2026-12-17, candidate c91d03eb: all RF rows remain open. The
[unchanged independent source return](artifacts/refinement01-crc-readiness.md)
requires RF02's captured intermediate ctx/request equality to gate the whole-case
observer result. RF04 additionally requires real arrival order, not merely phase
counts. Refinement02 supplies fixed per-case phase/identity folds in the existing
observer and preserves every previous witness. These are oracle defects, not a
claim of failed product behavior. No IAB specimen has run.

Independent build/dist5, cold1/1 and IIFE observations and separately reproduced
eight real HTTP predicate controls remain narrow evidence for unchanged inputs,
subject to final byte applicability. CC's c91 full make success is attested with
an incomplete tool transcript, not a complete retained log or independent full
gate. Raw doer [run03](artifacts/refinement01-protocol-run03.log), its
[earlier failed run](artifacts/refinement01-protocol-failed.log), and
[implementation record](artifacts/refinement01-cc-record.md) retain exact scope,
failures and qualifications. Neither an HTTP oracle pass nor package staging
closes a required native RF. Prompt02 was held before dependent source edits,
then superseded by `cc-prompt-iteration03.md`: same still-unexecuted second repair
of five, plus route-specific generic response IDs and bare-source-scoped queries
to remove source-proven fixture confounds. Original prompt02 is preserved. Same
approved roles, source worktree, case controls and RF obligations; no IAB run.

Current assignment is now `cc-prompt-iteration04.md`, preserving02/03 and
continuing the same executing second repair phase before a returned candidate.
It fixes source-proven418 TextNode and insertion DOM witness confounds while
retaining actual case stimuli and every original acceptance row.03's two-file
delta and actual parse failure are preserved; no budget reset or inferred
product failure. All rows remain open pending coherent source/gates, independent
native-readiness review and actual upstream/candidate IAB receipts.

## Actual first native failure at58f and third repair

All RFs remain open. The independently guarded58f fixture reached exactly one
upstream-classic native GET, then failed its observer ACK with an actual
unhandled `phaseContract is not defined`. Native wire/ten phases were observed,
but the required gate failed; later actions and all other modes are unrun.
[Primary](artifacts/refinement04-upstream-classic-failure.md),
[raw receipt](artifacts/refinement04-upstream-classic-receipts.json) and
[independent source/emission diagnosis](artifacts/refinement04-crc-diagnosis.md)
retain the failure. No product/upstream mismatch or acceptance is inferred.

Prompt05 is current: third actual repair after the second returned candidate's
native failure. It repairs actual lexical scope, string/boolean returns and
binding readiness in observer only; unchanged prior checks remain subject to
new independent applicability. Fresh explicit Luna/high implementation/review
contexts replace completed contexts without resetting history/budget. Original
four native modes and every RF obligation remain required.

## Independent0715 generated-syntax return

All RFs remain open. [Fresh CRC review](artifacts/refinement05-crc-review.md)
rejected0715's actual byte-identical emitted observer at the activation catch;
no0715 IAB action occurred. Actual source full make exited0 but misses this client
parse defect. A separate verified native13-input parser invocation also failed
on those exact bytes ([method](artifacts/refinement05-parser-method.md),
[raw error](artifacts/refinement05-parser-failure.log)). This is an authored
observer topology defect, not a product/compiler claim. Prompt06 is current,
fourth actual repair within cap5; exact minimal closure repair, real13-file syntax
check and independent lexical/served review precede any fresh root IAB release.
No original case, native mode or row is dropped; old58f failure stays failed.

## 41bd calibration, candidate dispatch failure and final repair

All RFs remain open. [41bd native record](artifacts/refinement06-native-and-dispatch.md)
distinguishes the full upstream-classic calibration from the candidate's first
GET failure (config only, zero HTTP/ACK), preserving both primary/raw evidence
and independent causal review. Actual compiler kernel/direct JS confirm a
fourth serialization-if operand omitted the dispatch, not a compiler defect.
Prompt07 is current: fifth/final actual repair, minimal product-source close
relocation only. Observer and all calibrated fixture inputs stay immutable.
Retain upstream-classic only by exact applicability; next order is fresh
candidate-classic first GET/full matrix, upstream-ESM, candidate-ESM. No sixth
repair or RF acceptance is inferred from readiness. Single-task/settle timing
limits remain Slice06-owned and cannot support full parity claims.
