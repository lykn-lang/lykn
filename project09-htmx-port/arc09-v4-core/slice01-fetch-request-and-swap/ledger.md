# Slice01 acceptance ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RF01 | Public native basic verbs/action use real Fetch and exact v4 request shape/headers | Paired actual staged ESM/classic browser routes and server method/query/body/header receipts | correctness-grade | V4-ATTR-VERBS/FORM-VALUES/HTTP-HEADERS-STATUS | open | | Basic forms only; full families remain Arc09 open |
| RF02 | Config mutation and strict ctx/request/FormData references persist across applicable stages | Observer retains actual references before mutation; server sees changed values; bodyUsed false before-response/true after-request | correctness-grade | V4-REQUEST-CONTEXT/EVENTS | open | | No clone/snapshot or replaced Fetch proves continuity |
| RF03 | Default-off and explicit inherited target/select plus data-hx alias agree with v4 | Parent bare decoy vs inherited target and direct child override, actual target/selection/sibling controls in four modes | correctness-grade | V4-ATTR-INHERIT/CONFIG | open | | Append/extended selectors/full config Slice02 |
| RF04 | Cancellation/error/no-swap and terminal ordering match actual v4 | Config cancel: no request/finally; before-request cancel: no HTTP but finally; 418 response:error + swap; 204 unchanged; final cleanup outside finally event | correctness-grade | V4-REQUEST-CONTEXT/EVENTS/HTTP-HEADERS-STATUS | open | | Real server logs and exact event sets required |
| RF05 | Supported innerHTML processing preserves lifecycle and listener ownership | Process twice then one click gives one request; inserted control works once; removed controls are cleaned; selected result and sibling identity checked | correctness-grade | V4-DOM-SWAP/EVENTS | open | | Full styles/morph/OOB/settle families stay open |
| RF06 | Actual package/example supports cold ESM and public ESM/classic browser paths | Native source-built compiler, build/dist, fresh staged consumer, generated declarations/exports and actual classic bundle; example docs and make check | correctness-grade | V4-PACKAGE-FORMS; usable increment | open | | Candidate development subset, no published/full package claim |
| RF07 | Independent review covers exact source, emitted startup and all native observations | CRC reproduces non-browser gates, checks source/served byte applicability, root primary/raw receipts, all row dispositions and bubble-up | correctness-grade | Autonomous Mode | open | | Doer proposes closure; reviewer never authors own fixes |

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
