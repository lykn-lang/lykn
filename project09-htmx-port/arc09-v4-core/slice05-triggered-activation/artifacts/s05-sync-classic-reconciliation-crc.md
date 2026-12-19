# S05 sync-classic regression reconciliation

## Frozen run and sources

The current native primary is
`/private/tmp/lykn-p09-s05-sync-run.m3W4sdZF/queue-classic-iab-primary.md`,
SHA-256 `78a72bd08f2ec9a708058424cd8dbfcfdd496459fa5aeb1d4defe467fcbdf66e`.
It reports seven fresh candidate-classic documents on one process, the c7
IIFE and unchanged accepted S04 fixture/backend inputs. The actual 199-file
root manifest passed before and after. The browser primary, raw endpoint JSON
and views have separate evidence roles.

## Wire totals and per-case cutoffs

Final health SHA-256 is
`686c9ec097f33d23eb8b4404dbf1391ac95d58553a74354c8207c28e9d32652e`;
it reports18 attempts,18 arrivals and7 runs. Final full receipts SHA-256 is
`b45399af32baa4ee5806bbc6942d93765c7b066c28f356caeb7b995bd104e09f`.
All18 rows are ordered POST `/sync/request` arrivals; attempts and arrivals
match. The rows preserve each q01–q07 run ID, case, slot, nonce in current URL,
form source, target, `probe=prepared`, `Accept: text/html`, partial-request
headers and `sync-v4` marker. The observed slots and cumulative totals are:

| Case | Slots in actual arrival order | Cumulative attempts / arrivals |
| --- | --- | --- |
| q01 default-first | A, B | 2 / 2 |
| q02 all-fifo | A, B, C | 5 / 5 |
| q03 last-drop | A, C | 7 / 7 |
| q04 replace-owner | A, C, D | 10 / 10 |
| q05 abortable-owner | A, C | 12 / 12 |
| q06 independent-counts | A, B, C | 15 / 15 |
| q07 cleanup-abort | A, B, B | 18 / 18 |

The final view SHA-256 is
`acb81c99b4751ef56f7b5f604981313bfaffde517c5daba4b1ee2a84c4f7cc7a`.
It echoes q07 mode/run/nonce and slots A,B,B; B ordinal1 was retired with
HTTP204 and ordinal2 then released normally. Final held ordinals are empty,
active timer count0, `failed:false`, errors empty. All six retained adjacent
full-array prefix reader invocations printed the expected increasing counts
and parent reports numeric exit0 for each.

Q4's saved late-A-while-C-held view SHA-256 is
`3dbc86341812301cf8c12bee95cd9c4813d3e15075cd8bf51f50cd5f5f352e17`; it
shows attempts2/arrivals2, slots A,C, C ordinal1 held, no D, one active timer
and A's actual signal abort. Q7 held-B1 SHA-256 is
`34f275694fb8e223d6d0b6efd0c716e2aee40ced3b2408db24d8ab0a30652b3a` and
held-B2 is
`8494d00ea416cd519f620de414075342d07edd20347be6d6d0e18324ce6f0f54`.
B1 captures `heldOrdinals.B=1`; B2 captures B1 retirement response `{ordinal:1,
status:204}` while `heldOrdinals.B=2`. These views preserve the ordinal-bound
stale-retirement discriminator instead of treating the repeated slot name as
one undifferentiated request.

## Browser and ownership limits

The primary separately records native A cleanup/finally on `document` with
the saved context/request and disconnected original source, stale reattached-A
literal dispatch leaving B's signal false, then B's literal abort. It records
one filtered listener record per B issuance and two retained listener records
after cleanup. Those actual listener counts plus the source's guarded
single-allocation marker support the structural same-handler account; there
was no direct native pairwise function-reference equality measurement.
The stable target/text and late-write TypeError are browser observations;
server retirement and ordinal fields are separate backend observations.

The seven profile totals, resource transitions and queue/abort results are a
bounded classic regression. They do not cover the separate new timed, viewport
or force/process families and close no S05 acceptance row. The run process
exited130, port8150 is absent, and the post-stop 199-file manifest check
passed.

## Factual corrections to the issued receipt

The wire rows' `hxSource` values are `button#sync-a`, `button#sync-b`,
`button#sync-c`, or `button#sync-d`; the phrase “form source” above should be
read as the issuing button source. The final sentence's reference to a “late-
write TypeError” was an incorrect carryover from the separate controls/SSE
lane. No such late-write claim belongs to this queue run. In Q4, the separate
saved late-A-while-C-held server view records a real created response attempt
for A while C ordinal1 remained held, with no D; the browser primary separately
records the client target still reading “No response received”. Q7's genuine
late source operation is the bound Fetch AbortError and B ordinal1 HTTP204
retirement, not a late stream write.
