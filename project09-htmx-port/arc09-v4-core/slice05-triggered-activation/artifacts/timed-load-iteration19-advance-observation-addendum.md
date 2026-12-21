# Iteration19 held-advance observation addendum

This addendum supplements `/private/tmp/s05-timed19-source-readiness-crc.md`; it does not change that source-readiness verdict or the original native records. It is a read-only conformance finding from the exact frozen source/output pair reviewed under commit `7f8330a18480c248eec6fdce1b81a1215f0e3c5f`:

- Source: `examples/htmx-v4-host/fixture/trigger-timed-host.lykn`, SHA-256 `d2c23adbe07fb12a1cfabbbe43293d0cb62d944c9c85ff0fdab701dbcf9febf3`.
- Normal emitted TIMED host: `examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-host.js`, SHA-256 `5b82c4b84668aec22d5ffcc0c7b42189a552dbc2475c74a40e50866618c59048`.

## Approved requirement and exact loci

The approved iteration19 proposal requires: “For the two existing advances, expose actual initiation time/identity and actual response/echo or rejection with then-current failure flag.”

In the emitted host, `releaseHeld` at lines 714–735 is the t11 `release-poll` path. It sends the real POST with the expected identity, stage, ordinal zero, timeout signal, and bounded ACK checks, but emits neither `advance-started` nor `advance-settled`; a fetch/body rejection is also not recorded there. A successful t11 ACK is therefore functionally checked without the required advance initiation and settlement evidence.

`sendHeldAdvance` at lines 734–752 is the t14 `release-cleanup` path. It records `advance-started` before the request and `advance-settled` only after Fetch and `boundedJsonBody` both resolve. If Fetch or bounded body parsing rejects, control throws before `advance-settled`. The surrounding `runGuarded` catches that rejection and calls `failCase`, which records the terminal failure and attempts failure retirement; this is not evidence of a false PASS. It does leave the original advance rejection and then-current `state.failed` value unrecorded.

The source equivalents are `release-held` at lines 713–735, `send-held-advance` at 738–759, and `run-guarded`/`fail-case` at 1388–1408 and 1335–1385. The actual call sites are `continue-poll-swap` at 786 and pending-cleanup’s `send-held-advance` at 953. These are trace completeness gaps, not mismatches in the observed app count or a demonstrated product-result failure.

## Retained native facts and limits

The upstream ESM matrix completed all 14 cases, with 29 accepted app arrivals, exact cumulative prefixes through 29, and both held rows reaching a real ordinal-zero waiter before a single Release. The t11 advance returned its expected ACK and t14’s advance returned its expected ACK; the final server views are clean. These observations remain valid. The earlier t11/t14 original health/view/full files and prefix outputs were not changed. The root native primary is still awaited for final browser-side reconciliation.

The upstream ESM mode has run. Candidate ESM and both classic modes have not been launched; the candidate ESM preflight guard was zero-state only and was stopped before any IAB action. No source or server edit, new request, retry, or other native action was made by this CRC.

## Prospective bounded disposition


## Correction after the upstream ESM primary

The original addendum above is preserved at `/private/tmp/s05-timed19-advance-observation-addendum.initial.md` with its original SHA-256 `e3e82de0134f36f5fc3ed4e37632d732fa50f766befbaaa6c8e33419aeb2d337`.

The exact upstream ESM root primary is `/private/tmp/s05-timed19-ue-native-primary.md`, SHA-256 `4beca03858866d8e08a861102f65936402bc7cb0b75998fa88d019c90e844437`. It records upstream ESM launched and all 14/14 browser cases passed with the 29-app matrix, empty per-case error/warning console queries, all 14 strict prefixes, and final health 29/29/483/14. The two held controls were used once each after real held ordinal-zero snapshots. The t11 release-poll returned normally and its final app/view result is valid; t14 release-cleanup ACK was observed HTTP 200, accepted true, failed false. Root's browser evidence records the actual t11 and t14 advance success even though the host does not expose both advances' own observation records. The previous paragraph implying no mode had launched is superseded: upstream ESM was launched and completed; upstream classic was guard-only at zero state and stopped before IAB; candidate ESM and candidate classic were never launched.

One refinement to the rejection path: `runGuarded` catches an advance rejection and calls `failCase`, but `failCase` returns immediately when `state.failed` is already latched. In that case it does not record the later advance rejection or its current failure-latch value. When no earlier failure is latched, the existing catch/failure-retirement path still records terminal failure. Neither path is evidence of a false PASS here; no advance rejection was injected or observed in the normal native matrix. The deficiency is that the original advance outcome is not durably represented on every existing completion path, as required by the approved two-advance evidence clause.
