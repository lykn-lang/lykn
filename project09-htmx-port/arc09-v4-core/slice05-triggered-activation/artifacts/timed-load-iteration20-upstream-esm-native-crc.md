# Iteration20 upstream ESM native reconciliation CRC

## Frozen mode and originals

Reconciled the complete offline mode under `/private/tmp/lykn-p09-s05-timed-run05.uI9CG9hO/upstream-esm/`, with root primary `/private/tmp/s05-timed20-ue-native-primary.md` (SHA-256 `e92f2c8b72dfec8532f4123109ee909af395f39676806c163bf62eb57c9b555a`). Root primary binds the run to source c326f663, host `5eb5266cbaae1fe28c761daa80f3a0007b430bf3fcb0e2dd72036307559f9930`, the 32-file staged root and actual guarded route hashes. This CRC issued no browser or HTTP requests.

I directly reconciled the original per-case `health.json`, `view.json`, `full.json`, headers and adjacent prefix stdout/stderr for t01–t14. Both held cases also preserve their original `held-view.json` and headers. Every runId is `s05t20-uesm-tNN`, mode `upstream-esm`, nonce `s05t20-uesm-001`, with the expected case. The scoped tags and cumulative attempts/arrivals match the packet and primary:

| Case | Scoped tags/count | Cumulative attempts/arrivals | Final view |
|---|---|---:|---|
| t01 delay-reset | C,D,E / 3 | 3 | responded/2, clear |
| t02 throttle-tail | A,C / 2 | 5 | responded/1, clear |
| t03 throttle-submit | A,S / 2 | 7 | responded/1, clear |
| t04 cross-default | S,R / 2 | 9 | responded/1, clear |
| t05 cross-replace | S,R / 2 | 11 | responded/1, clear |
| t06 cross-filter | A / 1 | 12 | responded/0, clear |
| t07 hx-on-independent | A / 1 | 13 | responded/0, clear |
| t08 every-preserves-delay | every,input / 2 | 15 | responded/1, clear |
| t09 poll-adjacent-direct | poll1,poll2,restarted / 3 | 18 | responded/2, clear |
| t10 poll-spaced-force | poll1,poll2,click,restarted / 4 | 22 | responded/3, clear |
| t11 poll-swap | poll1,replacement / 2 | 24 | responded/1, clear |
| t12 startup-load | immediate,delayed / 2 | 26 | responded/1, clear |
| t13 pending-force | P / 1 | 27 | responded/0, clear |
| t14 pending-cleanup | cleanup-held,replacement / 2 | 29 | responded/1, clear |

“Clear” means the final view had `heldOrdinal=null`, no waiter/timer, `failed=false`, `retired=false`, and zero failure retirements. All14 adjacent Surface Lykn prefix results pass: `0→3→5→7→9→11→12→13→15→18→22→24→26→27→29` for both attempts and accepted arrivals. Final health is `29/29/476/14` (attempts/arrivals/controls/runs). t11 full SHA is `444b7da9faa223fa856c7a2f6cdc9d988855132cab04732d3993b0501ce519cf`; t14 full SHA is `9dd45e810145c68b30528a94e2828a960582de22f54bf3d8c4cff874e3c419f1`, 92,828 bytes. t11 held-view SHA `e27b8bd64ae3d8d44edf85c276d84753b1989c265f0cb31347b802230cd236fe`; t14 held-view SHA `4ab83a75624049ae68778ba13910261ce85b2f31e8d5c7e710225d5844b2cffa`.

For both t11 and t14 the retained pre-release scoped view is phase `held/0`, one scoped attempt/arrival, exact ordinal-zero slot/tag, waiter and timer true, and no failure/retirement. The final view follows one Release and contains the planned held/replacement pair with no remaining waiter/timer. The two original `POST /trigger-timed/advance` control records are present in the server full arrays with exact stages `release-poll` and `release-cleanup`, ordinal `0`. The original full arrays are server evidence and are separate from the browser ACK trace.

## Browser-only evidence from root primary

Root reports all14 documents PASS, one actual Start in each non-startup case and navigation-only t12, empty per-case warning/error console queries, all 14 strict prefixes and exact app vector. These observations are separate from server JSON. For t11, after one Release against held ordinal zero, the `advance-fulfilled` trace records the actual request identity tuple `s05t20-uesm-t11 / upstream-esm / s05t20-uesm-001 / poll-swap / release-poll / 0`, HTTP200, accepted true, scoped/global counters `1/23/23`, `failedAtSettlement=false`, `failureAt=null`, and browser stamps `call/fetched/returned = 18368.0/18370.1/18370.1 ms`. The poller remained quiet for 755 ms before replacement.

For t14, after one Release against held ordinal zero, the `advance-fulfilled` trace records `s05t20-uesm-t14 / upstream-esm / s05t20-uesm-001 / pending-cleanup / release-cleanup / 0`, HTTP200, accepted true, counters `1/28/28`, `failedAtSettlement=false`, `failureAt=null`, and browser stamps `10735.8/10737.5/10737.7 ms`. The arm stamps were `10735.4–10735.6 ms`; the three cleanup observations were `10739.4–10739.5 ms`, before their due points, with detached-statement direct event count zero. Then the replacement completed.

Other root-only witnesses include t01's same-passive-GET bracket `30316.2–30318.5 ms` inside bounds `30234–30588.6 ms`; un-aborted same-submit signal and original context at five phases and two quiet checks for both cross rows; t07 actual form keyup and six probes; t09/t10 polling retirements; t12 actual startup loads and one guest diagnostic; and t13 six ordered force witnesses plus old-generation quiet and new P. Root encountered one t02 pre-click read bound to a previous completed tab; root found the already-open exact t02 ready and performed its only Start there. No stimulus was repeated or document replayed.

## Separate rejection evidence boundary

This was a normal success matrix: no Fetch/body-reader rejection was injected or observed. The static source/emission finding about rejection recording therefore remains a separate conformance gap; no transport failure behavior is claimed as native-tested. This CRC establishes the upstream ESM normal results only. No claim about candidate ESM or either classic mode is made.
