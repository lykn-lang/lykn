# S04 upstream ESM native batch — offline CRC

## Inputs and integrity

Root primary: `/private/tmp/lykn-p09-s04-sync-upstream-esm-iab-primary.md`, SHA256 `d66a99b2d4646ce9f784770982ef43bf35064cea69e482e1cc17646e862e931e`. It records one root-operated IAB process on port8150, all seven `upstream-esm` cases, actual page/body readiness and visible result descriptions. It explicitly distinguishes the separate raw server receipts from browser/native observations and notes no complete browser trace was retained here.

The preserved run root is `/private/tmp/lykn-p09-s04-stage.CBf9HG/sync-native03-run`; the primary records initial manifest SHA256 `818ac70c6508d02f51077d1b28e51b77e0daa62df7596dfc721ce39d10163d04`, 197 entries. I compared initial and post-stop manifests: both have197 entries and the same SHA; `cmp` exited0. A fresh `lsof -nP -iTCP:8150 -sTCP:LISTEN` showed no listener. Root reports server Ctrl-C exit130. No server, browser or source was rerun/changed.

Pinned upstream ESM is `htmx.esm.js` SHA256 `de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83`; served host is `sync-host.js` SHA256 `b7faabbc3435d8ab457929b33fea3ef9ac51455a7f532259f01cc3e39aa05da8`.

## Raw cumulative receipts and terminal per-run views

The seven `health.json` snapshots have cumulative `(attempts, arrivals, runs)` prefixes `(2,2,1)`, `(5,5,2)`, `(7,7,3)`, `(10,10,4)`, `(12,12,5)`, `(15,15,6)`, `(18,18,7)`. Each corresponding `view.json` is scoped to the current run and shows its exact ordered app arrivals, expected slots, created HTML slot list, retirement data, and final empty `heldOrdinals`, `activeTimers:0`, `failed:false`, `retired:false`, `errors:[]`:

| Case / run | Local slots and ordinals | HTML-created slots | Actual retirement |
| --- | --- | --- | --- |
| `default-first` / `s04-uesm-q01` | A,B / 0,1 | A,B | none |
| `all-fifo` / `s04-uesm-q02` | A,B,C / 0,1,2 | A,B,C | none |
| `last-drop` / `s04-uesm-q03` | A,C / 0,1 | A,C | none |
| `replace-owner` / `s04-uesm-q04` | A,C,D / 0,1,2 | A,C,D | none |
| `abortable-owner` / `s04-uesm-q05` | A,C / 0,1 | C | A, ordinal0, status204 |
| `independent-counts` / `s04-uesm-q06` | A,B,C / 0,1,2 | A,B,C | none |
| `cleanup-abort` / `s04-uesm-q07` | A,B,B / 0,1,2 | A,B | B1, ordinal1, status204 |

Per-case `full.json` is cumulative for that run root, not a per-run-only list. The final q07 snapshot contains exactly18 attempts and18 arrivals spanning q01–q07, and the preceding full snapshots end at the corresponding prefixes above. The request records I inspected contain matching attempt/arrival rows: POST `/sync/request`, `probe=prepared`, `application/x-www-form-urlencoded;charset=UTF-8`, `Accept:text/html`, `HX-Request:true`, `HX-Request-Type:partial`, exact source and target IDs, `HX-Current-URL` matching the current upstream ESM run/nonce/case, and `X-Sync-Probe:sync-v4`. The app-slot order agrees with each run's terminal view. q07's full retained JSON SHA256 is `51674d4411ef92286680806a2123bc003cef02d5b20c1ad3fdd07f02e9fc9c48`; the HTTP headers record 200/JSON, content length16175. The other exact raw hashes are listed in run files under `.../upstream-esm/<case>/{health,view,full}.json`; see the source path, not a reconstructed digest.

Root guard captures show pre-registration zero state (`attempts:0, arrivals:0, runs:0`, empty receipts); the first actual A was held with arrival1, no created response, held A ordinal0 and one timer; post-registration remained no attempts/arrivals and run count1 with registered/no held work. Each available `native-held-a.json` shows the expected actual `held-A` state with response not yet created and ordinal0. The final seven views reconcile to 18 app attempts/arrivals, 16 HTML-created slot outcomes plus two 204 retirement outcomes, zero held work/timers, and no errors.

For q04 the retained intermediate view after late A release has actual `signalAbortedSlots:["A"]`, A response creation, only A/C arrivals, C still held at ordinal1 and one timer. The primary separately reports the native forwarded A Fetch rejection as `AbortError` identical to its signal reason, no response at target, and that actual C/D releases then completed. For q07 the B1 post-retirement snapshot records B retired at ordinal1/204 while B2 ordinal2 remains held with one timer; final view records B2 released, three arrivals, HTML-created A/B, B1 retirement 204, no held work/timers. Primary reports B2's ordinary request returned raw HTTP200, finally ran and resources restored. These status/body/DOM observations come from the operator's primary, not from the server JSON, which records attempts/arrivals and state rather than app response bodies. The q07 server full snapshot's attempt and arrival rows include both B requests with the same slot but separate run ordinal evidence in views.

The primary records visible PASS and expected result text in all seven pages. It also discloses one q07 first read-only trace wait used the wrong key (`currentSource`) and timed out; a direct read using the actual `hookSource` observed the already accepted B2 response/final restoration, then Validate was clicked once. The release was not repeated. Preserve that read-only extraction mistake and correction; it does not invalidate the server or response sequence, but the unavailable full native trace limits independent trace-level replay.

## RF02 listener evidence boundary

The actual q07 removal discriminator is strong: after real public swap removed A, A's late response/finally completed; the same A node was reattached under the same owner without reprocessing; its literal `htmx:abort` left held B1's signal false (the plain native witness increased exactly once). On B1, the wrong meta-adjusted event left B's signal false, while the literal event changed it to true and produced actual Fetch AbortError equal to the signal reason. B1 then received actual server retirement acknowledgment; B2 was held at ordinal2, then completed by ordinary release. This is native behavior, not an array-length proxy.

The primary also reports one filtered B abort-listener record at each ordinary B issuance and the same queue. The native reader only filters/counts `eventName` and `fromElt`; it did not compare handler function references pairwise. Source/marker/init-once plus the observed no-reprocess path supports the inference that ordinary reuse retained the existing listener; that handler-reference identity was not directly measured in this browser evidence. I have not weakened RF02 or invented a new witness. RF02 remains OPEN pending CDC disposition on whether literal native handler-function-reference equality is indispensable beyond the actual removal discriminator plus recorded per-issuance listener count and structural no-reprocess evidence.

## Limits

This is an offline reconciliation of root's primary and retained raw HTTP/state captures. I did not replay native actions, hit the server, rebuild, alter source, synthesize trace data or claim a full native trace archive. The browser primary and raw server snapshots corroborate different parts of the case. All eight S04 RF rows remain OPEN; no slice acceptance or Arc09 VC closure is claimed.

## Raw snapshot digest index

The receipt snapshot path hashes were independently recomputed from the retained files (the complete root/post-stop manifests also match):

| Case | health.json | view.json | full.json |
| --- | --- | --- | --- |
| q01 default-first | `f49902722dea0c21e63c5ca3e053f2de153f6003972f202fe8f0c5daba3d0d18c` | `e6c2495b5225a82bd67ef9c0e015833b0c3b8db40655a4fb064dd756722f4166` | `a936195ae58bdc1b0720a6d9243a753c5ef41573ad6f7a43c40e7210e72e89da` |
| q02 all-fifo | `c1908944d3e3089b3f5f178f78dd41b837482459d55318cb54c335fe08b343b7` | `ce6862ca0710d3e4381d4398c3a1d7accfa796aa7ddc84e734ca19f226639a4a` | `e02eae42ce89be0e2ca1028a08d250237024a9ed993d947bcce84231a6ed0ec1` |
| q03 last-drop | `ea679677195a6e5147d581cf062b43086c075ff3d1a98868c0f85e1e993efd90` | `0ec8ab329a70d628f819a6ef8a7163bf76f4d660d7c0ecb6c849926ca555ebe8` | `99e58f775c99cfe2c478649b0ff3dc9874b9a47a0ae2b790f9716d0e364602fb` |
| q04 replace-owner | `9ed550b57e9d669a805ce51b473622264ca6f710fd9ccf836c12db0799231ad4` | `78838b09167f8af50bc66b8bb7785beb3b00e6ac5ff805f94ee9b30a38230635` | `5d4dd1197a8e3cde6a8715917c9bb9dfa1606819a0d7553ce2767f3508fccaee` |
| q05 abortable-owner | `762b3c67668a97e106415a7c942dd3e03feb421f313783870c5a3dc66e1341a6` | `83c852f9b51d46a83df64a199957b74f19bd6870bed09762413f7de63d08f6a1` | `4dce1e14cb67b7c94cc80b7de6c3b919d972d04a0148ad2413378d07f29d34c3` |
| q06 independent-counts | `705816ea241881a0ce038bb7b22ae8b56be70b45d83613490a303319c5742640` | `05113e1c92382c549c0e5f842e35b81e62fd5b9e5874a1acc076b8dad7f0aae1` | `545b204f788df79383bc2ae8a4f698463d2547793693eda0c3628f2ceceaba29` |
| q07 cleanup-abort | `686c9ec097f33d23eb8b4404dbf1391ac95d58553a74354c8207c28e9d32652e` | `83ade3f58a198bee7a571bd26920e4a2d3fe0b006f91f319a54fb24b353b7703` | `51674d4411ef92286680806a2123bc003cef02d5b20c1ad3fdd07f02e9fc9c48` |

The final manifest has 197 entries and SHA256 `818ac70c6508d02f51077d1b28e51b77e0daa62df7596dfc721ce39d10163d04`.
