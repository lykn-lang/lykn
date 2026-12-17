# Iteration07 CRC — B/D source-readiness review

Date: 2026-12-16. Role: independently selected Luna/high CRC, separate from
both implementation contexts. Review only; no source fixes, server startup, or
browser access. Owned scratch: `/private/tmp/lykn-p09-v4-s02-iteration07-crc.20261216`.
Candidate: `/private/tmp/lykn-p09-v4-s02-bd.iteration07.20261216/source-workspace`.

## Governing intake and interpretation

Read in full: issued `cc-prompt-iteration07.md` (203 lines); current S02
`slice-plan.md` v1.15 (441 lines); current `ledger.md` (61 lines); linked
`v4-open-arc-handoff.md` (144 lines); and `v4-final-handoff-crc.md` (58 lines).
The exact candidate requirements are the four preserved handoff conditions,
under one explicitly authorized post-cap remediation pass, with HF/HB IDs,
prior failures, and acceptance unchanged. HF02/HF03/HB01 retain only their
previous qualified evidence subject to applicability; HF01/HF04/HB02/HB03 and
Arc01 remain open pending their distinct checks and composition.

Prompt contract readback: B needs an async native Response resolved-value
contract, emitted guard inspection, every-served-asset real status/type/body
SHA gate, document-level after-swap handling after a detached trigger, and the
original held-A/B/late-attempt/history native oracles. D needs one common
terminal predicate for clean zero actual Window errors and exactly one
same-origin, correctly ordered early SSE ReferenceError; separately controlled
real uncaught compiled-Lykn errors must preserve successful request/cleanup
facts but be terminally rejected before ACK/success paint. The prompt binds
native per-case event type/message/source/order/count evidence; no synthetic
errors, fake receipts, mocks, host emulation, generated edits, or Python.

Required prior evidence and source guidance were consulted. Lykn source guidance
was resolved at the required `release/0.6.x` commit `c12e0da7373079be16b7f06a6cf45687a486242c`
(not current source HEAD): `skills/lykn/SKILL.md` binding/function/error/async,
anti-pattern IDs 01, 07, 18–23, and async IDs 01–12, 16, 18, 23–27. Installed
collaboration-framework, engineering-methods prompt-authoring, work-verification,
testing, and JavaScript/Deno async/error guidance were also consulted. The
practical review checks were: emitted cell `.value` access, bound native methods,
resolved return contracts, event snapshots/order, cancellation/cleanup, and
real-substrate oracles rather than timer flags.

## Freeze and manifest evidence

Candidate record hashes: source/output manifest
`8cfb494a758011cc5d575e2b6798ce8ea550b8b6c72857b376409efa3eb067b2`
(120 entries); tree inventory
`891eef9511521229fba55e3a86f0bdd762b231a44feac820698356edb5e892fa`.
Manifest verification produced 120 `OK` rows with no mismatches. Full candidate
file inventory matched all 120 entries when normalized to the frozen record's
leading `./` format. CRC scratch copies are retained in `records/` as
`lykn-p09-v4-s02-iteration07-crc.20261216.hash-check.txt` and
`lykn-p09-v4-s02-iteration07-crc.20261216.actual-inventory.txt`; the candidate
was not modified. The direct `shasum -c` verification was run from the
candidate `source-workspace` directory so all 120 relative paths resolved.

Input comparison records show seven existing B/D Lykn sources changed plus one
new `fixture/delivery-error-stimulus.lykn`. Shared `receipt-body-reader.lykn`
and the three `lib/htmx` Lykn inputs are unchanged. All output comparison
records remain with the author. Baseline accepted evidence and unrelated files
were not edited.

## B source disposition — ready for dependent native gate

`fixture/racehistory-server.lykn:120–127` keeps `serve-file` async and declares
`:returns :object`, with the body returning the resolved `Response` after
`Deno:readTextFile`. Emitted
`target/lykn/build/htmx-fixture/racehistory-server.js:100–112` is an `async`
function that applies the generated object/non-null guard to the resolved
`Response`; it does not expect a Promise instance. The routed async handlers
await `serveFile` and return its `Response`. Candidate output SHA for the server
is `f55ba97f3c484c77c769ff8f8921c634d47840246ddfd661821af284552d1a5d`.

`fixture/racehistory-observer.lykn:16–17, 294–297` binds document listeners
with explicit native receivers; both `htmx:after:swap` callbacks are now on
document. Pinned upstream `src/htmx.js:1317–1325` moves a detached trigger to
the connected main-swap target before emitting `htmx:after:swap`; `__trigger`
bubbles by default (`:1513`), so document can observe the replacement path.
History update events are emitted from document at `:1713–1719`. Existing
history-update and before-restore listeners remain on document. Request
observations still inspect actual ctx/request identities and URL-parsed IDs;
server retains held A, one-time release after B DOM, actual late response
attempt/readback, and explicit abort/DOM discrimination. No transport disconnect
claim is inferred from abort/order.

Static source-readiness: PASS, pending the real asset GET oracle and native IAB
sequence. No native B result is inferred here.

## D source disposition — ready with an explicit native qualification

The frozen source/emission has one shared terminal gate in
`fixture/delivery-observer.lykn:67–192`; each of the classic, negative/recovery,
and ESM entrypoints invokes it after their existing request/cleanup finally
blocks, then records the terminal fields with the receipt. Clean policies require
zero error events. The expected early-SSE policy requires exactly one native
error with `ReferenceError`, exact `htmx is not defined`, exact same-origin SSE
filename, and an error sequence before the traced core-script load. Observer
disposal follows predicate evaluation and timer cleanup; receipts preserve the
real request result, cleanup, and terminal decision. The new source-Lykn
stimulus (`delivery-error-stimulus.lykn:1–8`) schedules a timer callback that
throws `new Error("delivery-unexpected-error-marker")`; server route
`delivery-server.lykn:90–99` serves that compiled source at the packet's exact
same-origin path. Page variants select the existing classic/negative/ESM
entrypoints, not alternate host implementations.

Explicit limitation, agreed with CDC before runtime: `wait-window-error`
(`delivery-observer.lykn:67–100`) resolves on the marker message and exact full
same-origin filename but does not itself filter `errorName === "Error"`. The
observer records the actual native `event.error.name`, and the common policy
rejects any added event in clean runs and any second event in expected-negative
runs. Per CDC/Operator-bound reading, this is nonblocking for source readiness
only because the stimulus genuinely throws an Error and root/CRC must
independently require actual raw `errorName === "Error"` for each variant,
plus exact marker/source/order/count. Wrong type must make the specimen fail;
helper capture alone is not acceptance. This is a protocol qualification, not a
change to the issued criterion and not a claim that source enforces class.

Static source-readiness: PASS WITH THIS NATIVE QUALIFICATION. Runtime must
retain and inspect the actual Window event fields, before any terminal ACK or
success interpretation. No D native result is inferred here.

## Native startup and exact routes

CRC did not start either server. Packet command needs isolated metadata, as
CDC noted. On CRC release, the server command must run from candidate source
root with external `DENO_DIR` under candidate records, explicit
`--lock=records/deno.lock`, pinned Deno 2.9.6, and only `--allow-net=127.0.0.1:8115`
plus `--allow-read=/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist,/private/tmp/lykn-p09-v4-s02-bd.iteration07.20261216/source-workspace/target/lykn/build/htmx-fixture`.
The fixture config has no import map or remote dependencies; generated server
imports are local, so no config override is needed. B script:
`target/lykn/build/htmx-fixture/racehistory-server.js`; D script:
`target/lykn/build/htmx-fixture/delivery-server.js`.

B required pre-IAB GETs: `/upstream/htmx.js`, `/upstream/htmx.esm.js`,
`/upstream/hx-sse.js`, `/browser/racehistory-observer.js`,
`/browser/racehistory-classic-entry.js`, `/browser/racehistory-esm-entry.js`.
Each requires actual status 200, JavaScript content type, body hash matching
both packet SHA and the served file. Then fresh classic and ESM B pages follow
the packet's unchanged A-held/readback/B/native-abort/late-A/pane/sibling/Back/
Forward sequence; no retries, wrong/missing ACK or timeout continues.

D order, one fresh page and one `#delivery-start` click each on one append-only
server: `/delivery/classic` (0 errors; pass),
`/delivery/classic-unexpected` (one exact actual injected Error; reject),
`/delivery/negative` (one correctly ordered ReferenceError; pass),
`/delivery/negative-unexpected` (expected ReferenceError plus one exact actual
injected Error; reject), `/delivery/esm` (0; pass),
`/delivery/esm-unexpected` (one exact injected Error; reject). Each page requires
one actual action and matching receipt; root must stop on any mismatch and record
full final receipts/logs. Per-page counts/fields and cumulative totals are
required, not aggregate-only.

## Current state

No server or browser started. No files in candidate or canonical planning were
changed. B/D source readiness is recorded above, with D's protocol qualification.
Await C freeze and root-owned exact raw runtime receipts before final composition;
then independently regenerate only the changed union in the CRC-owned root and
re-review applicable HF/HB evidence and open-handoff coverage.
