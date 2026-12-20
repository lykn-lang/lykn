# Iteration 13 native stop — upstream ESM

Operator observation, 2026-12-20. Source commit `82eb5c2f980b84b47c85ca4801a0cb6b8f1ba927`.
Arc09 Slice05, upstream htmx 4.0.2 ESM, root07, nonce `s05-ordinary-uesm13`.

R01 through R11 reached the case terminal PASS in the in-app browser. Absolute
app attempts and arrivals at their individual original cutoffs were both
0, 1, 2, 5, 6, 8, 11, 12, 16, 18, and 23 respectively. R11 delivered three
checkbox and two radio activations, with both trusted radio clicks producing
real GET 200 responses against the newly exact `e3-radio=yes` route.
Original R11 view and full receipts are in `r11/`.

R12 used a fresh ordinary document, `s05-uesm-r12`. The visible fixture reached
Ready. The three controls were clicked once each, in order, with trusted
native events. Times below are the page's performance-clock milliseconds,
rounded to one decimal.

| Time | Native input or fixture outcome |
| ---: | --- |
| 184.4 | `e4-first-loser`, source `e4-first`, no request configuration |
| 469.8 | First winner initiated the sole request configuration, GET `e4-once` |
| 471.6 | `e4-first-winner`, source `e4-first` |
| 478.6–481.2 | HTTP 200 response, request completion, swap, finally |
| 550.4 | `e4-second-winner`, source `e4-second`, no new request configuration |
| 834.3 | Clicked Validate once |
| 845.9 | `FAILED: Error: E4 requires losing guard, first winner capture order, and a later source after once removal` |
| 847.7 | Terminal-failure retirement recorded once |

The visible result was `e4-once-capture:/trigger/app/e4-once`. Browser console
readback was empty. The six private phase records are not printed by this
fixture, and the UI operator did not inspect them through a private scope.
The original `r12/` receipts record mode totals 24 attempted / 24 accepted,
51 control attempts, 12 runs, and exactly one accepted ordinal `0` for R12.
R12 was failed with one failure retirement, no active timers, and no server
view errors. The pinned prefix checker verified 23→24 for both app totals.

Static comparison of tracked fixture source and exact served host shows the
mismatch. The first peer records `e4-first` for its capture listener
(`trigger-host.lykn:328`) and `e4-first-bubble` for its bubble listener
(line 349). The finalizer expects `e4-first` for the phase-3 peer-bubble row
(line 1163). The observed DOM/HTTP behavior and that contradictory label are
separate evidence. This report is an operator observation and static reading.

Stopped after the R12 failure. R13, R14, upstream classic, candidate ESM, and
candidate classic were unrun. No repeat browser actions followed Validate.
