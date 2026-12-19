# Root static findings after the ordinary upstream ESM stop

Inputs are the exact a8b25218 source and `root-guard/06-host.body` as identified
in `parser-failure-iab-primary.md`. Upstream is the pinned 4.0.2 source
`b3ad39a947fe6ee48dd5e9958959e24964dac430`. This is a diagnosis-only read. The
parser aggregate defect was observed in the browser. The other findings below
come from static inspection and have no native execution in this run.

| Fixture area | Source lines | Served JS lines | Evidence and repair target |
| --- | --- | --- | --- |
| Parser loop | 822–906 | 876–972 | The all-45 aggregate, success record and real onTrigger install are inside the corpus loop. The primitive branch increments in the throw guard's `else`; its expected-primitive record is absent from emission. Keep each structured and exact primitive observation within its own loop branch. Put aggregate, install and pass prerequisites after the loop. |
| Finalizer, G4 | 1012–1221 | 1056–1285 | The G4 aggregate runs inside its native-click loop. The G4 branch also owns E1–E5, L3/L4 and the common terminal record/status, so other cases cannot reach PASS. Close the native-click loop before the G4 aggregate, close the G4 branch before E1, and retain the terminal failure barrier and one scalar result before visible PASS for all fourteen cases. |
| L1 guest count | 941, 1422, 1428, 1498 | 1008, 1441–1442, 1499 | Guest code sets and increments a number. Ready-record and finalizer read it as a function call. Keep both observations as numeric property reads. |
| G1 delegated submit | 86–87, 438–440, 977–978 | 87–88, 478–483, 1037 | The host writes native Map entries with `set`, but reads them as object brackets. Require the actual mapped boolean false and exact submitter ID. |
| L3 force cleanup | 1614–1620 | 638–648, 1628–1629 | The force handler unboxes a cell and then demands a `value` member on the plain cleanup record. Read the record's presence once and retain all identity/resource fields. |
| L4 A2 abort | 1741–1755 | 315–333, 631–637, 659–666, 1790–1800 | Success-response count waits on `after:request`, which pinned upstream emits only after a Fetch Response and body read (`src/htmx.js` 586–598), while abort-before-headers goes to catch/finally (620–638). The same response counter is also compared to its own current value as a failure condition. Require exact per-context real terminal finally count and independently observed restored resources while the success-response count stays unchanged through abort and retirement. Preserve actual AbortError, aborted signal, no response, B1 success, and ordinal A2 retirement. |

Before another in-app run, inspect the normal emission for every host case
dispatch branch, loop exit and shared terminal tail, then inspect native
Map/object/cell reads and provenance of each lifecycle count. Confirm the
retained fourteen-case table and all expected outcome/receipt counts, then run
the normal source and emitted quality gates. Those inspections cannot supply
any of the four-mode native evidence, which remains required after acceptance.
