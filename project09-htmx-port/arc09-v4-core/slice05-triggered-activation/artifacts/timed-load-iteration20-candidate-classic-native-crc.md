# Iteration 20 candidate classic native reconciliation

## Scope and retained records

Reviewed stable originals under `/private/tmp/lykn-p09-s05-timed-run05.uI9CG9hO/candidate-classic/` against `/private/tmp/s05-timed20-cc-native-primary.md` (SHA-256 `e4d8d699ea69ecef5f34354d27b2c9d428a41b653e9937638ab8aa9b715a09c0`). This is the `candidate-classic` mode only. Root reports the unchanged actual `classic.js` loaded as a plain script through the classic entry; the other candidate mode is separate ESM evidence.

The primary binds this run to source commit `c326f663e8cb3af190bfaaa93cac6ccfbeadb29d`, timed host `5eb5266cbaae1fe28c761daa80f3a0007b430bf3fcb0e2dd72036307559f9930`, and the 32-file root manifest SHA-256 `0bd6ee644e457e1ee241e5c5e411a6096a197b35138a209c0afcea06f2f50b4e`. The retained process record names port 8210 and the candidate classic entry.

All fourteen original health and view responses are present. Health responses are HTTP 200 and the cumulative `(attempts, arrivals, runs)` cutoffs are `3/3/1`, `5/5/2`, `7/7/3`, `9/9/4`, `11/11/5`, `12/12/6`, `13/13/7`, `15/15/8`, `18/18/9`, `22/22/10`, `24/24/11`, `26/26/12`, `27/27/13`, and `29/29/14`. Each view echoes the expected candidate-classic run ID, mode, nonce and case; it ends without failure or retirement and with no waiter or timer. The per-case tags are:

- t01 `C,D,E`; t02 `A,C`; t03 `A,S`.
- t04 and t05 `S,R`; t06 `A`; t07 `A`; t08 `every,input`.
- t09 `poll1,poll2,restarted`; t10 `poll1,poll2,click,restarted`.
- t11 `poll1,replacement`; t12 `immediate,delayed`; t13 `P`; t14 `cleanup-held,replacement`.

All fourteen strict-prefix invocations exited zero and report the expected adjacent attempt/arrival intervals, ending at `29/29`. Final health is `29/29/480/14` in attempts/arrivals/controls/runs order. The final full raw body is 100,971 bytes, SHA-256 `0722e1a2ef9679069be3a6d6ed1692e6c90515d8129eeceaf1aa12bc4f1c5e41`.

## Held advances and browser observations

The original t11 held view is HTTP 200, 438 bytes, SHA-256 `b78d089fc9cbd6788a8ede97b24f96d7451ff9696b06920c15d1662ce5e9aa7d`. It shows ordinal 0 held, one created slot, one app attempt and arrival, waiter and timer present, and no failure or retirement. Final t11 completes ordinal 1 with two app attempts and arrivals and no hold. One actual Release produced one fulfilled `poll-swap` `release-poll` advance for ordinal 0. The actual separate ACK echoed `s05t20-cclassic-t11 / candidate-classic / s05t20-cclassic-001 / poll-swap / release-poll / 0`, HTTP 200, accepted true, and `1/23/23` arrival/global attempt/global arrival counts. The failure latch is false and its stamp null. Browser invocation/Fetch/body stamps are `6683.3/6685.5/6685.6 ms`; retired poll quiet is 756.8 ms, followed by a real replacement.

The original t14 held view is HTTP 200, 457 bytes, SHA-256 `78b7b8fca61355a5aafb232c42a9c672d159e0a3b7ace5efa8d0b2d54ef64b62`. It shows ordinal 0 held with one created slot, one app attempt and arrival, waiter and timer present, and no failure or retirement. Final t14 completes ordinal 1 and the replacement, with no hold. One actual Release produced one fulfilled `pending-cleanup` `release-cleanup` advance for ordinal 0. The actual separate ACK echoed `s05t20-cclassic-t14 / candidate-classic / s05t20-cclassic-001 / pending-cleanup / release-cleanup / 0`, HTTP 200, accepted true, and `1/28/28` counts. Failure is false and its stamp null. Browser invocation/Fetch/body stamps are `8786.1/8788.0/8788.2 ms`; the three cleanup nodes armed at `8785.7–8785.9 ms` and completed after cleanup at `8789.2 ms`, before their original due points. The detached statement direct diagnostic count is zero and the genuine replacement succeeds.

The root primary reports all fourteen documents passed, with empty warning/error logs. It also reports the t01 bracket GET and mount/init ABI, both cross-trigger signal checks through five phases and quiet boundaries, modifier and gated-poll cases, startup-load ordering with no Start, and t13's six-witness force generation. These are browser observations from the root primary, not inferred from server JSON. Rejected-advance behavior remains statically reviewed; no failure was injected. The E4 tuple-array caveat corrected in `candidate-esm-native-crc-scope-addendum.md` is likewise inapplicable here.

## Four-mode timed matrix disposition

The four iteration20 mode primaries independently report fourteen passing programs each and the same cumulative application vector `3,5,7,9,11,12,13,15,18,22,24,26,27,29`: upstream ESM (`/private/tmp/s05-timed20-ue-native-primary.md`, SHA-256 `e92f2c8b72dfec8532f4123109ee909af395f39676806c163bf62eb57c9b555a`), upstream classic (`/private/tmp/s05-timed20-uc-native-primary.md`, SHA-256 `34110cbbd28a134d07ed6fc26a1e2cf6c41a55ec9cf79e6e82206bda8887221e`), candidate ESM (`/private/tmp/s05-timed20-ce-native-primary.md`, SHA-256 `fff1081beef782042d8e82d186b5ae6ed36a34c27186c2eb2c866e6134d8a3cb`), and candidate classic (above). Together they document 56 passing mode/case programs, 116 normal app attempts, and eight successful held advances. All four reports keep native browser events and clocks separate from server raw requests and ACKs.

This supports the timed four-mode matrix result. It does not close all S05 requirements: rejected advance transport/body behavior is source/emission evidence only, and any remaining slice-level rows or final gates stay open.
