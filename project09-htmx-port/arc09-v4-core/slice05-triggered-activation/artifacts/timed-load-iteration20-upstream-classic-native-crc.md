# Iteration20 upstream classic native reconciliation CRC

## Frozen mode and raw originals

Reconciled original `health.json`, `view.json`, `full.json`, headers and adjacent prefix outputs for t01–t14 under `/private/tmp/lykn-p09-s05-timed-run05.uI9CG9hO/upstream-classic/`, including held views for t11 and t14. Root primary is `/private/tmp/s05-timed20-uc-native-primary.md`, SHA-256 `34110cbbd28a134d07ed6fc26a1e2cf6c41a55ec9cf79e6e82206bda8887221e`.

All run IDs `s05t20-uclassic-tNN`, mode `upstream-classic`, nonce `s05t20-uclassic-001`, and case values match. Scoped app tags/counts match the frozen matrix, with cumulative attempts/accepted arrivals `3,5,7,9,11,12,13,15,18,22,24,26,27,29`. Every final view is responded, with null heldOrdinal, no waiter/timer, failed=false, retired=false and zero failure retirements. All14 strict Surface Lykn prefix outputs pass for both attempts and arrivals. Final health is `29/29/484/14` (attempts/arrivals/controls/runs). The t14 final full capture is 100,990 bytes, SHA-256 `47e65f2756e9e47c4eec6d27c9a0e84094ff14f0b14198805e61a3e91423b520`; t11 full SHA `40a062701f898569e3719d5231d5403c25d2d5f454092c8dc2e0e98de56b0f9d`.

Both held pre-release snapshots are exactly held/0, one scoped attempt and arrival, matching ordinal-zero slot/tag, waiter/timer true, failed/retired false. t11 held view SHA is `b691e93416494a71f12406a8ad3082c3e870fffaba81860f61c3c93367b3c9e9`; t14 held view SHA is `d537d8830a5dd4d146ae6dce3944eab6692787919831f4680e6788def436772a`. Their final views each have the held and replacement tags, two scoped requests/arrivals, no held ordinal/waiter/timer and no failure/retirement. The original full arrays contain the single ordinal-zero `POST /trigger-timed/advance` for each expected stage (`release-poll` and `release-cleanup`). Server records and browser ACK records remain distinct evidence sources.

## Root-only browser observations

The root primary reports all14 fresh native documents PASS, one Start per non-startup case and navigation-only t12, empty warning/error console queries, and actual plain-classic script loading. These browser facts are separate from server JSON. For t11, the single `advance-fulfilled` record preserves the request/ACK identity tuple `s05t20-uclassic-t11 / upstream-classic / s05t20-uclassic-001 / poll-swap / release-poll / 0`, HTTP200, accepted true, counters `1/23/23`, failure false/latch null, and call/fetch/return stamps `9028.4/9030.4/9030.5 ms`. The old poller stayed quiet 764.6 ms before the real replacement succeeded.

For t14, the single fulfilled record preserves `s05t20-uclassic-t14 / upstream-classic / s05t20-uclassic-001 / pending-cleanup / release-cleanup / 0`, HTTP200, accepted true, counters `1/28/28`, failure false/latch null, and stamps `9157.0/9158.7/9158.8 ms`. Nodes were armed at `9156.6–9156.9 ms`; all three after-cleanup reads were `9160.6–9160.7 ms`, detached direct diagnostics stayed zero, and the real replacement succeeded. Both held rows had exactly one Release after their real held-view cutoffs. Root also reports the exact delay bracket, cross-submit signal/phase checks, probes, poll variants, startup-load events, force generation, and empty consoles as detailed in the primary.

## Limits

No Fetch/body-reader rejection was injected or observed. Static rejection-path review is not native rejection evidence. Root separately reports the owned server was stopped, listener absent, and all32 post-stop hashes passed; this CRC did not perform HTTP, browser actions or process management. No candidate ESM or candidate classic claim is made here.
