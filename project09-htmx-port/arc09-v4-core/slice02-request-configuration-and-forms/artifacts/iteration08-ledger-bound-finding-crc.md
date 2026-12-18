# Iteration08 detached-ledger blocker (CRC)

Date: 2026-12-17. Read-only independent source diagnosis against approved source commit `30628452200b627b474c8df677cd47da5a994450` (tree `0c92b2b61d3cfffdeabb716a0b23cc51b76db832`). No source edits, tests, server or browser actions by CRC.

## Observed stopped state

Root's primary IAB run was upstream ESM, runId `33fc1b34-2210-43ff-9cb7-ca49529eb585`. It stopped in the default sequence at row41. Rows1–40 yielded 30 application HTTP entries/completions, 38 accepted ACKs, 31 `finally` events, and two setup-only rows. The full receipt read for row41 rejected because its cumulative response was 152,364 UTF-8 bytes; cutoff was 30, last application entry was the inserted control. The default `detached-check-button` helper invocation failed at its initial receipt read, before detachment check, programmatic `source:click`, or row41 ACK. No startup-profile sequence or profile ACK ran; candidate mode and other profiles/modes did not run. This is a fixture observer/archive-size blocker, not an observed detached-source product failure or acceptance result.

## Source chain and same-helper future risk

- Default row41 calls `verify-detached-source` from the fixture's `detached-check-button` handler (`examples/htmx-v4/fixture/observer.lykn:1154–1162`). The helper (`:815–837`) first awaits `read-receipts`, then checks detachment, performs the click, waits 250 ms, and awaits another full receipt read. Thus the detached click did not happen in this run.
- `read-receipts` (`observer.lykn:802–812`) GETs `/receipts?runId=...` and parses the response using `bounded-json-body`. The fixture reader is unchanged at source commit, `receipt-reader.lykn:57–59` (SHA-256 `d892ed7f0d7e96a59b103a5346f9b407605f5486fc7458ae66d08b3e64370cf6`); it throws `RangeError` once streamed UTF-8 bytes exceed 65,536.
- Server `receipts-response` (`main.lykn:455–465`, SHA-256 `2f7a4fca2363793414235ebcc1f156a81e595af82e0e10246d0d1b6be5efa97a`; root04 emitted main SHA-256 `8c5a705985d0c4ab21e218f2df680d505c8b5062fec54025a9e2bebfb63398df`) serializes full cumulative entries, completions, ACKs, and held-body map. Each ACK includes `delta` and `snapshot` (`main.lykn:444–453`), so growth is cumulative. The 30 completed requests make the default row41 read exceed the reader cap.
- The same helper is called automatically after an accepted `prefix-meta-button` ACK (`observer.lykn:974–983`) in the `prefix-meta` single-control startup profile (`:1085–1095`). Across four modes this is four profile instances. No such profile ran in the stopped attempt; any corresponding full-ledger failure is prospective only, not observed.
- Current changed observer source SHA-256 is `a4a84c0b96e170e972954568c85529612a68cd1fa436f1d55a7d857205959109`; emitted root04 observer SHA-256 is `49a1bc93d333c9f3f0367b1d5a65c4e0e90d7513556ea12ec3cb214cb1d73db4`.

## Prospective bounded fixture plan, not authorized work

If the Operator separately authorizes a fixture change, retain the full `/receipts` archive, existing 65,536-byte reader bound, and full ACK/case evidence. Add an opt-in, run-scoped compact count view on the existing receipt route (for example `view=count`) returning only a validated runId and the same authoritative cumulative `applicationEntryCount`; use that small response for detached before/after comparison. Obtain the complete raw receipt archive separately for operator reconciliation. Do not substitute a baseline endpoint or printed status label for actual ACK/case evidence. This narrow count-view idea addresses the confirmed default row41 read and avoids repeating the same known full-ledger exposure in the four prefix-meta profile instances, without claiming those profiles failed.

This is a proposal only. It authorizes no code edits, test, further source pass, server/browser run, changes to ACK semantics, observation window, product source, case population, acceptance matrix, or validation cap. The iteration08 attempt is stopped; no additional repair is authorized.

## Raw receipt identity

The operator packet is `/private/tmp/lykn-p09-s02-iteration08/evidence-iteration08.tar.gz`, SHA-256 `9bf9b1234db7064108e23fd357990cab9340c039555e12d66bb13568fbaae5fc`. Its final raw receipt body is 152,364 bytes, SHA-256 `d72a502e8202695a5a3d1b645a748c50ad7aa7a707e0731cdf6e5e331a6f750e`, bound to runId `33fc1b34-2210-43ff-9cb7-ca49529eb585`. Root's orderly stop left port8139 free; source remained clean at the commit above.
