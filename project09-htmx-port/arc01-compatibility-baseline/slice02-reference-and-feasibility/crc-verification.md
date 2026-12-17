# Independent reference and feasibility verification

Luna/high reviewer `/root/htmx_baseline_review` reproduced the package and
failed-control checks in a separately copied workspace and reviewed Sol/high
coordinator browser receipts on 2026-12-13. Luna/high author
`/root/htmx_feasibility_cc` built the original fixture. The source pin was
Lykn release/0.6.x `2d0470ea3ecddfe63bad77eeb062815021bf7314`.

- HF-01 met. Inspected the in-app receipt for one native click, selected
  fragment, untouched sibling, zero decoys, the fixture message and terminal
  close after one physical connection. This is the coordinator's browser run.
- HF-02 met. Inspected the ESM and classic browser receipts and matching
  client hashes. Independently checked generated ESM and classic JavaScript,
  and confirmed that Deno rejects the prior invalid arrow callback. The
  original upstream/ESM server hash starts `846aee`. The later classic
  server hash starts `919fd2`. Evidence preserves both.
- HF-03 met for the Lykn/Deno staging path. Independent build/dist exited
  zero. The real staged Deno consumer resolved both entrypoints and the
  shared relative helper. Deno run on a separately staged package with a
  missing sibling failed with exit 1. Generated npm `package.json` exposes
  only root.
- HF-04 met. Independently reproduced resolver counts 1, 3 and 4 including
  the consumer, actual bundles, retained bodies and all three runtime outputs.

The arc browser gate initially remained open because the changed-expectation
check was missing from the submitted receipts. The reviewer then reran the
comparator and observed true/exit 0 for the recorded fragment and false/exit 1
when changing just its expected value. Browser actions were inspected from the
actual receipts. The changed-expectation, package and compiler checks were
independently reproduced.

The [closing report](closing-report.md) and [reproduction recipe](artifacts/reproduction.md)
carry the evidence to the arc with explicit boundaries on browser coverage and
distribution. The reviewer confirmed the observed mechanics are sufficient
for Arc02 under the existing source and package direction.
# CRC failed-review addendum: HF-02 native interop candidate

Review status: **HF-02 remains open; iteration01 candidate is not accepted.** This is a reviewer-owned record in isolated scratch, not a fixture change. Authority: S02 issued `cc-prompt-iteration01.md` at planning commit `b3c0bf3aeb40ef339deb06b8baa75f2c2d8d3cfc`; candidate source/generated/server packet: `/private/tmp/lykn-p09-v4-s02-cc.20261216`, native served freeze manifest `native-served-freeze-manifest.sha256` (31 paths; manifest SHA-256 `c10edcdbd0881eab87392867ee9e5512bde9f8a9fe238498984bd610931c4266`). Relevant current HF row is HF-02, native browser interop. No frozen candidate file was modified by this review.

## Discriminating runtime result

The real IAB run used a fresh visible Chrome 158 tab on macOS, clicked `Run references and mutation` once, and observed no trace; browser console reported `TypeError: "references" is not a function` at generated `native-interop.js:137:39` (`2026-12-16T15:53:37.547Z`). The actual `/interop/receipts` response was `{}`. The four top-level registration expressions generated malformed calls (`document.getElementById(("references")(), "addEventListener", ...)`, likewise callback/abort/stream), so none of the specimen controls registered and no specimen ran. This is a real candidate failure, not evidence for any behavior claim. The root-owned exact browser receipt/console packet is the primary artifact for this observation.

Frozen source `source-workspace/fixture/native-interop.lykn:163-174` supplies the bad registrations: each treats the literal ID as a zero-argument function and passes the remaining arguments to `document.getElementById`. Corrective direction for CC: bind each real button node using the source-supported `bind-node` form, then explicitly bind its native `addEventListener` method to that node with `js:bind`, following `test/fixtures/htmx-browser/process-esm.lykn:5`, `docs/guides/01-core-idioms.md:360-362`, and `test/surface/js-interop_test.lykn:21-28`. This is guidance only; CRC did not author or apply a fix.

## Contract gaps visible in the frozen source

- Abort path: `native-interop.lykn:83-119` gives only the held-entry polling loop a 10-second deadline. The pending fetch, abort observation, POST release, receipt fetch, and logging have no bounded completion path. Gate release occurs in success and timeout branches, not an outer `finally`; an exception before either branch's POST may strand the server gate.
- Stream path: `native-interop.lykn:130-161` awaits the fetch, each reader read, and first-chunk acknowledgement without deadlines. `server.lykn:3-4, 52-59, 70-88` creates held/stream promises resolved only by client POSTs and awaits them without a server-side timeout. The stream consumer records bytes but does not assert first chunk `[195]` before acknowledgement; `bodyLocked` is recorded only after `releaseLock`, so there is no before/after lock observation.
- Receipts: `server.lykn:1-4, 42-90` uses a fixed-key `Map` with sparse values and returns `Object.fromEntries`. It has no request identifiers, timestamps, or explicit sequence/order record; the abort receipt lacks status/trace linkage, and stream writes/ack lack IDs/timing. Insertion order is not a substitute for the prompt's explicit receipt fields. Strengthen the real receipt contract rather than infer timing/order from key order.
- Server launch record `native-server-run-record.md` shows the actual command omitted the fixture's original `--config ./project.json` and narrowed `--allow-read` to `target/lykn/build/htmx-fixture/native-interop.js`. Preserve this recipe deviation and use the intended explicit config plus only needed read paths on re-entry. Since this candidate has no imports, do not attribute the malformed registration or browser failure to the config omission.

The prompt requires bounded explicit waits and cleanup/release even on failure, plus receipts that can discriminate event order. These are independent re-entry obligations; the observed happy-path outcome is none because the page wiring failed first. No claim is made that browser visibility defaults or upstream htmx behavior were tested by this failed run.

## Re-entry required

Issue a corrected candidate and freeze its exact source/generated/server packet. Then independently verify compilation and the intended server invocation, and have root rerun the native controls in a fresh browser session. Require actual receipts for each specimen, with bounded waits, unconditional cleanup, and explicit request/event identity and order. Keep per-specimen outcomes separate; a control registration success alone does not close HF-02. Do not reuse `{}` or the failed console result as positive evidence.

## V4 iteration02 review and browser record

CDC transport note, 2026-12-16: the reviewer-owned addendum below is imported
verbatim from SHA-256
`b355aa2a9145941844c12c3ceba319d8b1bb517e4b727ec2dde66eb6215d9099`.
Its source paths name the original frozen scratch; durable source/config and
run records are in [iteration02 evidence](artifacts/v4-feasibility/iteration02/).
The [primary root IAB receipt](artifacts/v4-feasibility/iteration02/hf02-iteration02-candidate02-iab-receipt.md)
has SHA-256 `1468c3c9dc9bd007fefdc19caf5dae19bcc67c36426ae8ca7557d2389dbdb0bb`.
The separate [read-only qualification](artifacts/v4-feasibility/iteration02/hf02-read-only-reconciliation.md)
has SHA-256 `732b3fc4232c117a1e671f09b51f2858b432f91a15f463da64a8a04faf9d4a73`.
Both originals remain unchanged. Current verdict is HF-02 open; the fresh
[iteration03](cc-prompt-iteration03.md) addresses exact remaining gaps. The
initial source-readiness statement missed these two defects; CDC discovered
them and CRC independently confirmed them before stream execution/acceptance.

# CRC source review — HF-02 native candidate02

Review boundary: exact frozen candidate02, before browser handoff. Source root:
`/private/tmp/lykn-p09-v4-s02-cc.iteration02.20261216/source-workspace-candidate02`.
Manifest `native-candidate02-manifest.sha256` has SHA-256
`8f57fcc0a4c78536f9460785da9af05d5a4c74a55cacf233d7d86e8ab5c374f6` and all
35 paths independently verified `OK` from source root. It includes the native
source, configs, generated build/dist outputs, compiler and Deno executables.
CRC made no candidate changes.

The pinned Deno CLI independently checked the frozen generated server and
native module from the candidate root with the explicit workspace config and
remote/npm resolution disabled:

```text
DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc.20261216/deno-candidate02 \
  /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno check --config ./project.json \
  --no-npm --no-remote target/lykn/build/htmx-fixture/server.js \
  target/lykn/build/htmx-fixture/native-interop.js
exit 0
```

## Findings that address iteration01

- All four actual buttons are selected once and each `addEventListener` method
  is bound to its node; emitted registrations are valid. The ready marker is
  assigned last after all four listeners (`fixture/native-interop.lykn:1-7,
  540-548`; emitted `native-interop.js:373-381`).
- Client `bounded-await` and server `bounded-server-wait` race explicit native
  timers at 10 seconds, with timer cleanup. Client fetches/response bodies,
  entry polling/delay, abort observation, stream reads/ack/cancellation, and
  receipt reads use bounded paths. Server held/module/body/stream waits have
  explicit timeout outcomes (`fixture/native-interop.lykn:38-69, 183-217,
  219-319, 321-463`; `fixture/server.lykn:23-40, 92-159, 207-258`).
- Abort cleanup has an outer `finally`: abort controller, observe pending fetch
  settlement with a bound, release the request-ID gate, and record cleanup
  failures. The normal oracle order is `reject:AbortError`, `finally`,
  `after-await`; timeout/error is labeled inconclusive (`native-interop.lykn:
  219-319`; generated module `169-239`).
- Stream verifies first bytes exactly `[195]` before ACK, second `[169]`, actual
  decoded first empty string, second `é`/U+00E9, final empty flush, and locked
  state before acquisition / after acquisition / after release. Error cleanup
  cancels/aborts before the `finally` releaseLock and records cleanup failures
  (`native-interop.lykn:321-463`; generated module `240-327`).
- Server and client events carry request IDs, monotonic sequence counters and
  timestamps. Server request/response, withheld held entry, gate release/late
  attempt, first write, ACK, second write, and stream cancel are distinct
  events with method/route/status or byte details (`server.lykn:1-21, 79-304`).
  Receipts are actual event records rather than expected-value assertions.
- Callback uses one same handler value for add/remove, records first and
  post-removal click counts plus target/currentTarget, and removes wrapper in a
  `finally` (`native-interop.lykn:128-181`).
- The server run record includes `--config ./project.json`, scoped loopback
  network/read permissions and owned DENO_DIR. Historical denied and
  superseded attempts are disclosed as non-acceptance in
  `native-server-run-record.md`.

## Blocking emitted-code mismatch — do not run stream specimen

`fixture/native-interop.lykn:336-378` puts multiple sibling forms in the
`for-await-of` body. Its `(if first-chunk ...)` at line345 has the first-chunk
path as then and the second-chunk check at line367 as else. The trailing
`(swap! index ...)` at line378 is another sibling body argument. The language's
surface `for-await-of` form has one body expression (see source guidance
`docs/guides/07-async-concurrency.md:347-356` and
`docs/guides/00-lykn-surface-forms.md:1425`); the compiler emits only the
single `if` body here.

Inspection of actual frozen generated
`target/lykn/build/htmx-fixture/native-interop.js:256-284` confirms no increment
of `index.value`; it only initializes `index` to zero and reads it in
`firstChunk = index.value === 0` at line261. No other `index.value` write exists
in the generated module. Consequently every chunk is classified as first,
second `[169]` enters the first-chunk mismatch/cancel path, and the stream
success predicate cannot become true. This fails the required second-read
oracle. The frozen candidate must remain unchanged for review provenance; CC
needs a separate corrected source/build/dist candidate, and CRC must inspect
its emitted loop before root is authorized to run the stream specimen.

No browser success is claimed. Root may independently decide whether the
references/callback/abort buttons are useful to run while a corrected stream
candidate is prepared; HF-02 as a whole remains open pending the fixed emitted
loop and actual per-specimen browser receipts.

## Additional abort-boundary gap and root-owned partial observations

The issued native contract in iteration01 `cc-prompt-iteration01.md:206-215`
and unchanged iteration02 `cc-prompt-iteration02.md:91-98` requires the pending
fetch rejection/finalizer trace to complete, then the **caller** to record
`after-await`. Candidate02's `runAbort` puts `reject:AbortError` handling and the
`finally` trace around a direct `await pending` in the same async function; it
then appends `after-await` immediately after that same try/catch/finally. There
is no awaited child async operation whose finalizer completes before a distinct
caller continuation records the last event. The real trace establishes the
three-element order, but does not discriminate the specifically requested
caller/async-function boundary. CRC therefore treats the abort result as
partial evidence with a remaining exact-contract gap, not full source
compliance. This finding does not claim the observed AbortError/order is false.
A corrected candidate should isolate the pending-promise await/finally in an
async helper and have the caller append after-await only after awaiting that
helper, retaining bounded observation and outer gate cleanup.

CDC reports root-operated candidate02 IAB observations for the first three
controls: references identity/mutation and server receipt passed; callback
reported counts 1 before/after same-handler removal and removed nodes; abort
reported `reject:AbortError`, `finally`, `after-await`, with server held-entry,
poll, release and late-attempt events at sequences 9, 11, 13, 14 and
`clientDisconnected:false`. These remain root-owned browser evidence and are
partial for the exact abort-boundary reason above. The stream control was not
clicked due to the independent emitted index-increment defect. Cite the exact
root receipt once its durable path/hash is supplied; do not convert this
summary into a CRC-owned browser receipt or claim HF-02 close.

The root-owned primary receipt for the 21-event candidate02 packet is
`/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf02-iteration02-candidate02-iab-receipt.md`
(SHA-256 `1468c3c9dc9bd007fefdc19caf5dae19bcc67c36426ae8ca7557d2389dbdb0bb`).
It records the first-three outcomes above; this packet has no stream-control
click through event sequence 21. User steering notes that they also clicked
IAB buttons, so do not imply the whole later browser session remained
untouched. Root is inspecting the existing tab's read-only DOM/console state;
the server was stopped before that steering arrived and its later in-memory
HTTP events cannot be recovered. Treat only the receipt's exact capture
boundary as established; do not infer later activity or a later stream result.

The server event field `clientDisconnected` is sourced from
`request.signal.aborted`. Root reports the pinned Deno emitted a stop warning
that this legacy request signal can abort on successful completion as well;
therefore the captured `false` is only that signal's observed value and does
not establish whether transport disconnect occurred. Keep this limitation
separate from client-side `AbortError` and the server's actual held-late-response
attempt event.

Process note: CC's `candidate02-source-build-record.md` discloses a second
prohibited shell `for` loop after candidate freeze, used only to read stderr
records, with no mutation or acceptance claim. It does not invalidate the
independent 35-path freeze verification or CRC's direct CLI/Deno check, but it
is a recurring process deviation to preserve in the iteration record.

**Candidate02 disposition:** partial first-three browser evidence is retained;
HF-02 is not accepted. A corrected, separately frozen candidate must put the
stream loop index increment inside one emitted body expression, implement the
distinct awaited-child/caller abort boundary, and pass CRC emitted-code review
before stream handoff. Root then needs fresh exact-candidate browser evidence
for remaining specimens. Preserve candidate02 bytes and its failed/rejected
stream path as historical evidence.

## V4 iteration03 native acceptance

CDC transport note, 2026-12-16: source-readiness review below is imported
verbatim from SHA-256
`d2316ab2f4ab4b3948bbba2cf1c671151032e27992406675260ef3fac73adb06`,
followed by CRC's actual IAB reconciliation SHA-256
`6a9d0d4118e4da57960bd5b06ffa5f5263b03db88056048a65b7e6d2c157836c`.
HF-02 alone is accepted; the other three HF rows and Arc01 composition remain
open. Durable [native evidence](artifacts/v4-feasibility/iteration03/) includes
source/config, manifest and the [actual server argv/cache/lifecycle record](artifacts/v4-feasibility/iteration03/candidate03-server-run-record.md).
The root-owned [primary receipt](artifacts/v4-feasibility/iteration03/hf02-iteration03-candidate03-iab-receipt.md)
retains SHA-256 `cf86cb6b93246625e8caced5b8180ea93def922ce98d42269f65d524e816a650`.
Generated outputs are retained in owned target paths, identified by manifest.

# CRC source review — HF-02 native candidate03 Stage A

Review boundary: exact frozen candidate03 before browser handoff. Source root:
`/private/tmp/lykn-p09-v4-s02-cc.iteration03.20261216/source-workspace`.
Parent manifest `native-candidate03-manifest.sha256` SHA-256
`3dc132a761722f76e38c4c1c731f9a3b2820b582a2776951e65af98262f2163d`; all 38
entries independently returned `OK` from the candidate source root. This
includes source/config, generated workspace build/dist, the direct-compile
inspection output/repro, and pinned compiler/Deno executables. CRC did not
modify candidate files.

## Direct check reproduction

From the candidate source root, independent direct commands returned:

- `/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn check fixture/native-interop.lykn` — exit 0, 39 top-level expressions.
- Same pinned binary `check fixture/server.lykn` — exit 0, 15 top-level expressions.
- With owned CRC `DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc.20261216/deno-candidate03`, pinned Deno `check --config ./project.json --no-npm --no-remote target/lykn/build/htmx-fixture/server.js target/lykn/build/htmx-fixture/native-interop.js` — exit 0.

The frozen build outputs were inspected directly; these commands do not establish
browser runtime behavior.

## Corrected emitted loop

Source `fixture/native-interop.lykn:338-379` wraps the complete
`for-await-of` body in one `(do ...)`. Actual frozen JS
`target/lykn/build/htmx-fixture/native-interop.js:249-290` confirms one emitted
loop body block containing the read classification, decoder, guarded C3 ACK,
A9 classification, bounded cancellation/cleanup on mismatch, then
`index.value = ... + 1` at lines281-286 before the block and loop close. Thus
first chunk starts at index0 and later reads advance; the specific candidate02
missing-write finding is corrected in emitted output. Candidate02's old bytes
remain untouched. The earlier candidate03 minimal repro supports only its own
observed output; no broad compiler statement-position or `do` tail-effect bug
is claimed.

## Distinct abort helper/caller boundary

Source `native-interop.lykn:183-200` defines async `await-pending-fetch`, which
awaits the actual pending fetch through bounded observation, records the actual
AbortError or alternate error, and records one `finally`. Source
`run-abort:238-327` aborts after held-entry confirmation, awaits that helper,
then records `after-await`; its separate outer `finally` aborts/covers pending
cleanup and attempts unconditional gate release with cleanup events. Frozen
emitted JS lines147-158 and 181-231 confirms `async function
awaitPendingFetch`, its catch/finally, followed at line194 by
`await awaitPendingFetch(...)` and line195 caller `trace.push("after-await")`,
then outer cleanup-finally. This satisfies the explicit separate child/caller
structure that candidate02 lacked.

The prior native obligations are present in actual source/output: bounded
client/server waits and route cleanup; request ID/sequence/timestamp event
receipts; handler readiness after four correctly bound listeners; references
identity/value receipt; callback same-handler removal and node cleanup; exact
first-byte check `[195]` before ACK; lock before/acquire/release observations;
stream decoder checks for empty then `é`/U+00E9 then empty flush; and server
first-write/ACK/second-write event records. The pinned Deno legacy
`request.signal.aborted` caveat remains as scoped: it does not establish
transport disconnect. Actual server launch/permissions/owned cache are in
`candidate03-source-build-record.md`; no server was running at this review.

## Bounded timeout/error reporting question

One error-path clarity issue was sent to CDC before handoff. In emitted helper,
any non-`AbortError` rejection including `timeout:pending-fetch-abort` is
recorded as `reject:Error stage:pending-fetch-abort`, not with an explicit
`inconclusive:` label. Outer cleanup catches use event name
`cleanup:pending-fetch-settled` even when its `error` detail is a timeout
string. The actual stage/error detail is present; timeout cannot match the
expected `reject:AbortError` oracle or produce the intended trace. CRC has not
classified this as a blocking defect absent CDC direction; keep it visible for
explicit disposition and do not treat a timeout trace as a successful abort.

## Browser status

No browser actions or server launch were performed by CRC. Root must operate a
fresh tab against the exact candidate03 identity after the source-readiness
boundary is resolved. Source shape/checks are not specimen acceptance; all four
specimens still require actual receipts, with failed/inconclusive outcomes
retained separately.

CDC disposition of this bounded error-path concern: source is ready for the
actual four-probe native run against this frozen candidate03; no source change
or new iteration is required solely to rename labels. The required positive
trace predicate remains exactly `[reject:AbortError, finally, after-await]`.
Any timeout/other error produces a different stage/error trace, is a failed
bounded observation rather than success, and requires root to stop the affected
case; HF-02 cannot close on it. The `cleanup:pending-fetch-settled` event name
is only a cleanup-attempt label: retained timeout stage/error detail controls
classification and is not proof the raw pending fetch settled. No
positive-failure-path or raw-settlement claim is made by CRC.
# CRC HF-02 candidate03 IAB reconciliation

**Verdict: HF-02 accepted for the exact iteration03 candidate03 native four-specimen scope.** This does not close HF-01, HF-03, HF-04, S02, or Arc01 composition.

CRC independently verified all 38 paths of the frozen candidate manifest from
`/private/tmp/lykn-p09-v4-s02-cc.iteration03.20261216/source-workspace`:
`native-candidate03-manifest.sha256`, SHA-256
`3dc132a761722f76e38c4c1c731f9a3b2820b582a2776951e65af98262f2163d`.
The generated server and native module hashes match the exact browser handoff:
server `a03d300a690b095d823b623f4313407e8a3035e83d317d129ec8891f246ba71e`,
module `2751d63923e97f0e98ead609160bd162def593435b7838b224a7f149fe2304cd`.
Independent source check/Deno check results and emitted loop/helper findings are
recorded in `native-candidate03-review.md` (SHA-256
`d2316ab2f4ab4b3948bbba2cf1c671151032e27992406675260ef3fac73adb06`). The
frozen generated stream loop advances its index after both chunk branches; the
pending-fetch finalizer is an awaited child helper and the caller records
`after-await` only after that await.

Primary browser evidence is root-operated and remains immutable:
`/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf02-iteration03-candidate03-iab-receipt.md`,
SHA-256 `cf86cb6b93246625e8caced5b8180ea93def922ce98d42269f65d524e816a650`.
It records the same manifest/module/server identities, a fresh visible tab with
`iteration03 handlers-ready`, browser/visibility identity, four controls
invoked once in order, and receipt IDs correlated to actual server events.

| Native specimen | Independently reconciled observation | Result |
| --- | --- | --- |
| Mutable Headers/FormData | Same references returned; client values became `changed`; actual POST `/interop/references` receipt contained `X-Interop=changed`, `probe=changed`, status 200. | Pass |
| Bound callback/removal | One call before removal and still one after the second child click; same handler removed; wrapper and child removed; no cleanup errors. | Pass |
| Pending Fetch abort | Held request had no response headers before abort; actual trace exactly `reject:AbortError`, `finally`, `after-await`; source uses distinct async helper/caller; gate release followed trace and server recorded the later response attempt. | Pass |
| Split UTF-8 stream | Actual reads `[195]`, `[169]`; decode outputs `""`, U+00E9 (`é`, 233), final flush `""`; lock observed false→true→false; no cleanup errors. Server event sequence: first write 21, ACK 23, second write 24; direct receipts read 30. | Pass |

The receipt's `clientDisconnected=false` comes from legacy `request.signal` and
is only that observed signal value. No transport-disconnect or late-response
delivery-to-browser claim is made. The exact root receipt event packet ends at
its direct receipt read. No subsequent unrecorded activity or server state is
inferred.

The prior iteration02 source-readiness failure and partial browser observations
remain preserved in their separate review/receipt. Candidate03 is the first
native candidate whose exact source and root-operated four-specimen receipts
jointly satisfy this HF-02 scope. Broader upstream htmx/SSE behavior, final
full-workspace delivery, declaration/package limitations and composition
remain with their open owners and gates.

## V4 iteration03 Stage B rejection, 2026-12-16

CDC transport note: independent CRC returned the findings below after CDC
stopped a changed freeze. No Stage B server or browser ran. Known first and
revised manifest identifiers are not acceptance freezes; first complete bytes
were not separately retained. The author deviation record and current rejected
surface/config snapshot are preserved in `artifacts/v4-feasibility/iteration04/`.
HF-02 candidate03 remains accepted separately; HF-01/03/04 stay open. This
addendum preserves the preceding 26605 bytes unchanged.

# CRC findings-only review — Stage B candidate01

**Disposition: no Stage B candidate is accepted or ready for browser acceptance.** CDC ordered a stop after CC overwrote the candidate/manifest path post-freeze. The original manifest 546c9ce888a2c53e7f962199a7e8cb30ff1a8be05bad9695889d2a7c6be3b1cd and revised manifest bb75cc8abb2080350b0aace46d966154d18dc07989a9a93769bffb6069fb3868 are both historical identifiers only, not valid acceptance freezes after that overwrite. No Stage B server or browser run occurred in CRC. Stage A candidate03 and its accepted HF-02 evidence remain separate and unchanged.

CRC inspected the first generated observer emission, reported its malformed detail/DOM field access, then inspected the revised bb75 snapshot after CC said it had corrected that defect. The revised snapshot fixed the request/source/target/detail bindings and actual DOM textContent reads, but other independent source blockers remained in that inspected state. No further candidate files were read after CDC's stop order.

## Blocking source/emission findings in the inspected revised snapshot

1. **Observer cannot initialize.** Generated target/lykn/build/htmx-fixture/browser-observer.js lines 49 and 84 contain unresolved calls each(eventName, ...). No each binding/import exists in that browser module. The first call occurs before setReady(), so normal browser module evaluation would throw ReferenceError before listener registration, observer readiness, and the release-A click handler. The classic and ESM pages both load this compiled observer. This is static emitted-output evidence; CRC did not execute it in a browser.

2. **Handwritten JavaScript in the ESM document.** The source fixture/server.lykn embeds an inline module script in the HTML string with static import, window assignment, dynamic await import, and htmx.process(document.body). This authored JavaScript violates the active surface-Lykn-only logic policy and makes ESM activation a handwritten-JS path, not a Lykn-compiled observer/loader result. The classic page instead loads the pinned external scripts.

3. **Observer receipts are not acknowledged or bounded.** browser-observer.lykn snapshot calls fetch without await, timeout, or rejection handling. Generated JS uses a plain-object header ContentType rather than Content-Type. The server parses raw text with JSON.parse, so missing JSON content type does not by itself prove the receipt route fails; however the browser cannot establish that every event POST completed before later steps or receipt reads. Asynchronous unhandled rejection and missing receipt remain unclassified.

4. **Request oracle lacks body/parameter mutation and fragment discriminator.** The request probe is a bare button with hx-post and no form/input/body source. The Lykn observer mutates only X-Lykn-Probe in htmx:config:request; no actual request body/parameter value is mutated before encoding. The response is a full wrapper selected-target div and the before-response listener retargets to mutated-target; no selected-fragment plus decoy proves the requested selection boundary. The cancelled request and 418 route are present in source, but no runtime receipts exist.

5. **Race/history recipes do not establish the full intended witnesses.** Race uses fixed request IDs A and B, a 10-second server gate, and a separate manual Release A button; the in-page observer does not automatically release after a recorded B response. This requires operator pause/order and does not provide unique run correlation for repeat attempts. The two history endpoints return only targeted history-content div fragments; they do not establish a full-resource refetch or a server-confirmed native Back/Forward history restore. No browser action exercised these routes.

6. **Upstream asset scope is separate from the 35-path workspace manifest.** The server source names the external pinned upstream checkout and the readiness prose records classic/ESM/SSE asset digests, but the Stage B workspace manifest lists source/config/build/dist paths only. Runtime copies actually served remain unobserved. Any later browser claim needs the exact upstream asset identities joined to the same candidate/source-server record.

The first snapshot's generated observer had additional mis-emitted request/source/target fields and passed an extra textContent argument to document.getElementById; the revised snapshot did correct those. Do not roll the corrected fields back into a candidate success claim: the revised snapshot was overwritten after its manifest was reported, so its identity is not frozen.

## Remaining scope

This Stage B candidate includes request/cancel/error, race and history routes but no runtime SSE probe. No browser/runtime outcome is claimed for classic or ESM activation, event order, actual cancellation absence, real error behavior, request/body mutation, retarget/swap outcome, race replacement/abort, history refetch or browser receipts. HF-01/HF-04 remain open, and HF-03 still needs CRC reproduction of the final full workspace. Any corrected work must live in a new CDC-issued owned root and arrive as an immutable source/output/upstream manifest before CRC review or root browser handoff. No fixes were made by CRC.

## V4 iteration04 independent cold-import limitation

CRC independently compiled a surface-Lykn default import/version read against
an exact copied upstream ESM asset, using the verified real CC compiler and
Deno2.9.6 without globals or shims. Compilation exited0; actual Deno import
exited1 with ReferenceError window is not defined at upstream initializer136,
before the version read. The first wrong relative-path attempt was separately
preserved and is not the cold-import observation. This does not contradict the
passing marker-package cold import or prove browser ESM failure.

The unchanged [reviewer report](artifacts/v4-feasibility/iteration04/cold-upstream-esm/cold-esm-source-home-check.md)
(SHA-256 77a6cbd97c98dedb9ab8df08f44f6821d7c76c95cfe6923ae3f2654dac112b99)
contains exact source/tool/asset IDs, cwd/commands and actual error. Surface
sources, both actual stderr/exit pairs, corrected compile exit and original
scratch manifest are retained beside it. The manifest describes its original
scratch context, not a portable canonical bundle; generated JS, copied asset,
empty stdout and version files remain there. CDC independently verified all
23 listed manifest entries. HF-04 stays open for browser/package cells; this
observed cold-upstream limit is owned by Arc05 delivery design/re-entry with
unshimmed actual package proof, not an upstream or compiler fix assignment.

## V4 iteration04 failed stream freeze, correction05

CDC transport note, 2026-12-16: the following consolidated independent review
(SHA-256 1d2a23ca3278a348a9666efca65dacba3e0031da3e5c8087199e7a61d8609ed3)
blocks the exact 54-entry stream freeze before runtime. The preceding 33821 bytes
are preserved unchanged. Exact first surface/config, original manifest and
review are retained under `artifacts/v4-feasibility/iteration04/streams-candidate01/`.
HF-01 Sentinel C is affected; accepted HF-02 native candidate03 is separate.
CDC's stale draft brace-HCON claim was checked/retracted, not a candidate defect.
Same-model iteration05 corrects consolidated findings in a new root, retaining
all criteria/counts. No stream server/browser ran and no HF/HB row closes.

# Stream candidate static review

Disposition: blocked before server/browser handoff. Do not run the frozen
candidate as a completion probe until CDC issues a corrected candidate.

## Identity and independent check

- Candidate root: `/private/tmp/lykn-p09-v4-s02-streams.iteration04.20261216`
- Source workspace: `source-workspace`
- Manifest SHA-256: `2ffe99c50913da72977b7f9b0828a7394ff4c13924b1444f4305b6e9d3e36239`
- `shasum -a 256 -c ../streams-candidate-manifest.sha256` from the source
  workspace: all 54 rows `OK`, exit 0.
- Read-only inspection covered `server-streams.lykn`, `streams-observer.lykn`,
  the classic/ESM entrypoints, generated `server-streams.js`,
  `streams-observer.js` and `streams-esm-entry.js`, and the pinned upstream SSE
  source/output. No files were edited; no build, server or browser was run.

## Blocking finding: close event misclassified as unnamed data

`streams-observer.lykn` `persistent-message` special-cases only the
`named-check` event. Every other `htmx:sse:after:message` increments
`reconnect-count`, emits a `persistent-unnamed-swap` receipt and throws once
the count is greater than three. The emitted JavaScript preserves that path.
The source witnesses are `fixture/streams-observer.lykn:193-240` and its
generated output `target/lykn/build/htmx-fixture/streams-observer.js:147-185`.

The candidate's persistent attempt 5 sends `event: close-me`. The pinned
`upstream/dist/ext/hx-sse.js` dispatches `htmx:sse:after:message` for a named
event before it checks `hx-sse:close` and dispatches `htmx:sse:close`
(generated asset lines 289–303; exact asset is manifest-listed). The server
emission is `fixture/server-streams.lykn:220-227`, retained in generated
output at `target/lykn/build/htmx-fixture/server-streams.js:237-241`. Thus
`close-me` reaches the unnamed-message branch,
increments the count from three to four, and records `unexpected extra
unnamed event` before the close event resolves `close-promise`. The handler's
tracked failure is drained by `close-stream`, which then throws
`async-failures`; the final `streams-complete` receipt cannot be reached as a
successful completion. This blocks the required controlled close/removal
completion for HF-01 Sentinel C.

This blocks the controlled close/removal path for the HF-01 Sentinel C stream
specimen. It is separate from HF-02, whose native candidate03 remains accepted.

## Additional contract gaps in the frozen source

- `close-stream` removes `persistent-button` before it awaits the native
  `close-promise` (`fixture/streams-observer.lykn:243-255`; generated
  `target/lykn/build/htmx-fixture/streams-observer.js:187-199`). Since the
  pinned extension cleans up on element removal, an early click can make the
  observed close reason `removed` instead of the required server message. The
  UI does not gate this action on the `message` close already being observed.
  Root must not click until the actual server close receipt is present; the
  fixture itself does not guard premature removal.
- The finite request-finally handler only acts when state is
  `first-swapped` (`fixture/streams-observer.lykn:173-190`; generated output
  `streams-observer.js:133-145`). It does not count or retain all
  finite-source finally events, nor assert exactly one through EOF. The
  separate `terminal-close-count` is for `htmx:sse:close`, so it does not prove
  the required request-finally cardinality.
- The server records `Last-Event-ID` but not actual `Accept` for persistent
  requests (`fixture/server-streams.lykn:310-323`); finite request records
  method/path only (`fixture/server-streams.lykn:233-239`). Generic dispatch
  records method/path/Last-Event-ID and omits `Accept`
  (`fixture/server-streams.lykn:395-411`). The required actual Accept
  observation is absent from these server receipts.

The persistent stream records the actual UTF-8 byte array produced for each
frame in `enqueue-frame` (`fixture/server-streams.lykn:147-156`); the NUL
frame is authored at `fixture/server-streams.lykn:208-217` and compiled as a
string containing U+0000. This is source/emission evidence only. This
candidate has no `café` split-byte message or client decoder-boundary oracle,
so it does not establish that requested UTF-8 split-read case. The client uses
server gates and awaited receipts for ordering, but does not call htmx's
`waitUntil` API; there is no independent waitUntil-specific observation in
this candidate.

## Other reviewed gate properties and limits

The intended finite and persistent checkpoints are ACKed by browser code after
it observes actual DOM/state, rather than requiring the operator to release a
gate manually. Server gates have 12-second bounds; browser receipt/ACK calls
have 10-second bounds. The persistent close button can be activated after the
server's close event; no cursor checkpoint depends on an operator pause. The
button still permits premature removal as described above. These source-level
properties do not establish runtime behavior. The persistent page's exact
`hx-config` uses dotted HCON syntax, supported by the pinned parser; the
stale brace-JSON concern does not apply to this candidate.

There was no server/browser run, so no actual stream receipt, gate progression,
cursor header, close event, or cleanup outcome is accepted. The CC's build,
dist and Deno results remain attestation until independent replay. HF-03 final
full-workspace applicability and HF-04 remain open; no HF/HB row is closed by
this static review.

## V4 iteration04 request activation runtime and HB discriminator

CDC transport note, 2026-12-16: preceding 40084 bytes remain unchanged. CRC's
unchanged runtime reconciliation below is SHA-256
8398c997ce3a6a064680436df4c9f5be609be985062c6997ddcdb79d649c0dfd.
The source guard, root-owned classic/ESM IAB receipts, exact subsequent raw HTTP
captures and actual CDC server/graph/stop record are in
[the retained native packet](artifacts/v4-feasibility/iteration04/request-activation-candidate01/native-run/request-candidate01-run-record.md).
Root's exact cutoffs 14/26 and later native reads 15/27 remain separate. All 29
frozen entries matched after owned server exit 130; no case replay or byte change.

Only A request/activation is accepted at this bounded scope. Explicit cross-
event ctx/request identity and native htmx:after:settle were not observed here;
no identity is inferred from IDs. HF-01 B/C, final HF-03/HF-04 and all HB rows
stay open. Planned B retains real objects for strict equality observations.

CRC's actual-receipt predicate was also directly replayed by CDC, unchanged
source/output/input, in an owned DENO_DIR: expected value accepted/exit 0,
changed-only expected rejected/exit 1. Native before/after hash inventories were
identical. The script's printed receiptSha256 is a fixed input identity label,
not a computed hash; actual native checks provide that evidence. Exact outputs,
surface source and
[CDC replay qualification](artifacts/v4-feasibility/iteration04/request-activation-candidate01/native-run/hb-cdc-replay-record.md)
are retained. This is a one-field discriminator, not a general validator or
inherited arc completion. Original helper paths identify its historical cwd.

# Request/activation runtime reconciliation and HB replay

## HF-01 request/activation evidence

The exact 29-row candidate manifest remained unchanged at SHA-256
`e120d8e9c68916a4d3556c7b9ab2e9a0633c08c9250bfe988627b3f43a13f9d5`.
Root's IAB records are:

- Classic: `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf01-iteration04-classic-request-iab-receipt.md`, SHA-256
  `84f635a06382a221daba96777247d7e44ebea1c0cf93eb40c9349021d8fb0c2f`.
- ESM: `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf01-iteration04-esm-request-iab-receipt.md`, SHA-256
  `152053a3ce36357419cd776564c741b28963873492b8acf6ff622e1fb7d93fe3`.
- Independent raw server captures: classic cutoff15 JSON SHA-256
  `87872eeeeee38d07e22dea52f8aa9c8a475b47229f37de4f40da7f0b2e41cc74`;
  final ESM cutoff27 JSON SHA-256
  `3028b5b7bc3902e206826010598b238a3e9b1f97b71f572aeef8239f2683db57`.

Both browser runs observed actual classic/ESM activation and three distinct
native controls once each. The server records show the actual POST body
`probe=changed-by-config-event` and matching `X-Lykn-Probe` header, actual
URL-encoded content type, request source/current URL/target/request type,
`Accept: text/html, text/event-stream`, and absent `HX-Select`/`HX-Boosted`.
The `/probe` response selected `selected-response`, removed the decoy, and
retained the same sibling. `Response.bodyUsed` was false before response-body
consumption and true after. Browser receipts retain source/context-derived
fields and ordered config-request, request, response, swap and finally events.
The real cancellation was `defaultPrevented=true`, with no correlated `/cancel`
through the respective server cutoff. The error control reached actual HTTP
418, emitted `htmx:response:error`, swapped `actual-418-error`, retained the
sibling and completed the later control/indicator release. The browser
console/error queries were empty in the recorded runs.

This is adequate evidence for HF-01's bounded request-context mutation and
effect on the actual network request. The fixture did not record a direct
object-reference equality boolean for `ctx` or `ctx.request`; consequently,
this report makes no same-reference identity claim beyond the witnessed
mutation of the event's actual request object reaching the server. Both modes
record a later fixture `probe:settled` observation after a zero-delay task;
neither packet contains an observed `htmx:after:settle` event. The actual
post-finally enabled/hidden state is supported; no after-settle event claim is
made.

This closes only the request/activation portion of the HF-01 A witness. HF-01
still needs race/history and Sentinel C stream evidence. HF-04 and final HF-03
remain open.

## HB same-receipt discriminating replay

The comparator is one small surface-Lykn predicate over the immutable ESM
server receipt packet above. It selects `probeRequests[1]` (run ID
`23c597d9-150b-45be-a847-d3bc9811219b`) and tests only whether the actual
`probe` field equals the supplied expected value. The same compiled comparator
and same receipt bytes were used both times; the only changed input was the
expected string.

Comparator source SHA-256:
`2344de46f199a1da4a54810c0ee90ce9a0e74c62f3da6a1e0229f75cd40c5b92`.
Generated JS SHA-256:
`7e76e627e94b5f2ad095ccd46b0ce278bcc16c4aa11087a0c7725b01d7f889bf`.
Receipt SHA-256 for both runs:
`3028b5b7bc3902e206826010598b238a3e9b1f97b71f572aeef8239f2683db57`.
Compiler binary SHA-256:
`0691ccafa38fbfdd188d7b1f70c8a7f76f9d0ec5ff3a379d06d2542b317d3dbc`.
Deno binary SHA-256:
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.

Compile command, cwd `/private/tmp/lykn-p09-v4-s02-crc.20261216`:

```text
/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn compile hb-request-receipt-comparator.lykn -o target/hb-request-receipt-comparator.js
```

It exited 0. The two direct native Deno invocations from that same cwd were:

```text
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --allow-read=/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/request-candidate01/esm-receipts-cutoff27.json target/hb-request-receipt-comparator.js changed-by-config-event
```

Output: actual and expected were both `changed-by-config-event`, accepted
`true`, exit 0.

```text
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --allow-read=/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/request-candidate01/esm-receipts-cutoff27.json target/hb-request-receipt-comparator.js intentionally-different-expected-value
```

Output: receipt hash and actual value were identical; only expected changed,
accepted `false`, exit 1. This demonstrates a discriminating predicate over
the same actual receipt; it is not a general validator and does not close HB
composition or other HB rows.

## V4 iteration05 whole-stream guard and finite-only observation

CDC transport note, 2026-12-16: the preceding 46526 bytes remain unchanged.
The exact C05 source/config/manifest/command record and independent reports are
retained in [the C05 packet](artifacts/v4-feasibility/iteration05/streams-candidate01/README.md).
Whole-C05 guard SHA-256 4b87ee8e697ab1af8f09acf3ff6a08f8762612070a051ae95fd94b6c5bdcdbd1
remains blocked by native named-event and pre-arm close validation gaps.

A separate source-isolation release (SHA-256
35c68b11e152de186de2252927f30a2a04cf8b7b8f01e6d0003ab9b1d9b11ebb)
allowed root ONLY one finite POST per fresh mode, never persistent or Drain.
The two actual IAB runs and raw later snapshots are independently reconciled
below; that supports only finite release/swaps/finalization/terminal cleanup.
Native DOM hx:release dispatch, café/persistent/cursors, full client drain and
whole-C/HF/HB completion were not observed or closed.

All 56 named hashes matched after owned server stop, but not the entire tree
inventory: CDC's actual HTTP graph checks generated unmanifested Deno lock
outputs in A and C05 after source freeze. Exact generated metadata is retained
separately, original manifests are unchanged, and no predeclared source/served
byte changed. The loaded servers and browser asset bytes are qualified in the
run/reconciliation records. B's later manifest explicitly includes its inherited
A lock. Future runs require explicit isolated lock/output paths and before/after
complete inventory as well as known-file hashes. This was a CDC execution
error; do not attribute it to the CC or infer runtime facts from lock metadata.

### Independent whole-C05 static report

# Streams iteration05 — CRC source/output review

Disposition: **blocked before a positive runtime acceptance run**. The
iteration05 source repairs several iteration04 gaps, but two required native
oracles still lack guards/observations. No server or browser was run.

## Identity and independent checks

- Exact dated root: `/private/tmp/lykn-p09-v4-s02-streams.iteration05.20261216`
- Source workspace: `/private/tmp/lykn-p09-v4-s02-streams.iteration05.20261216/source-workspace`
- Manifest SHA-256: `37c82cc9f4f2ee3cc9b33a25a59c86db400727c080fd5344f16fefd1e1deeef4`.
- Command/source record SHA-256: `84c34162fb44b5250a4366d117d26585b467866cd8ad796e7e331cb868e52fa3`.
- From the source workspace, `shasum -a 256 -c ../streams-candidate-manifest.sha256`
  verified all 56 rows, exit 0.
- Read-only inspection covered the stream/server Lykn sources, generated
  server/observer/browser entrypoints, pinned upstream assets and command
  record. No source/output was edited, built, served or run by CRC.

## Confirmed source/output improvements

The finite route writes the first unnamed frame and waits for the actual
first-swap ACK; writes `event: hx:release` with its blank terminator; waits for
the actual `htmx:finally:request` settlement ACK; writes the second unnamed
frame on the same response; waits for its observed swap; and only then records
EOF and closes. The observer checks source/held-control/indicator state,
retains and compares the same connection, counts finite-source final events,
and requires exactly one before completion. Server records actual `Accept`
for both finite and persistent requests and actual `Last-Event-ID` for
persistent requests.

Persistent reconnect attempts are ordered as normal ID plus named-check,
unnamed ID inheritance, id-only update, NUL-containing ID followed by an
unnamed frame, empty-ID reset, and named close-me. The server encodes the
`café` frame as four separate byte writes: prefix ending in `caf`, byte C3,
byte A9, and suffix. It records the actual byte arrays. The browser checks and
records rendered `café`; no source or command record claims that the browser
Fetch reader exposed C3 and A9 as distinct reads, so split-read decoder
coverage remains unproved. The command record explicitly retains this
boundary limitation.

The finish button begins disabled. The close route receipt is awaited,
`closeStream` waits for persistent and finite close promises, then removes the
persistent button, drains pending receipt promises and checks close reason,
abort signal, finite terminal-close count, exactly-one source-finally count
and second-swap state. Receipt POSTs and gate ACKs are acknowledged; observer
operations have 10-second bounds and server gates have 12-second bounds. The
server request-JSON helper is bounded. The persistent page uses valid dotted
HCON configuration with `sse.pauseOnBackground:false`. No source reliance on
an operator releasing cursor or frame gates within a short window was found.

## Blocking gap: native named-event dispatch is not observed

The observer only listens to generic `htmx:sse:after:message`
(`fixture/streams-observer.lykn:373-385`; generated output lines 272-274).
Its `persistent-message` branch inspects the SSE metadata field
`event.detail.message.event === "named-check"` and records that same metadata
(`streams-observer.lykn:230-257`; generated output lines 176-191). It does not
install a listener for the actual DOM `named-check` event and records no
actual custom-event target, `detail.data`, ID, or order. Thus a generic
after-message metadata record could pass without independently showing the
required native named event dispatch. The pinned extension source does call
`htmx.trigger(element, detail.message.event, {data, id})` before its generic
after-message notification, but the fixture does not observe that event as a
runtime fact. The required named-dispatch/no-swap witness is incomplete.

## Blocking gap: finish is armed before close predicates are checked

`persistent-close-observed` posts a receipt containing actual `reason` and
`aborted`, then unconditionally resolves the close promise, enables the button
and writes the literal text `finish-armed persistent-close=message`
(`fixture/streams-observer.lykn:285-298`; generated output lines 226-230).
It does not verify `reason == "message"`, `aborted == true`, or a
single-close count before enabling the control. `closeStream` checks reason
and abort only after the user clicks the now-enabled button (generated output
lines 232-247); the persistent connection has no close-event counter. The
literal readiness marker can therefore announce an expected result without
the actual event satisfying it. Completion must be armed only after the
receipt's native close reason/abort/count predicates pass.

## Other bounded evidence limits

The final clean `build`, `dist`, Lykn checks/lint and generated Deno checks are
CC-reported in the hashed command record, not independently reproduced by CRC.
Generated local Deno checks of the browser ESM entry fail on the expected
`file:///assets/htmx.esm.js`; the server maps `/assets/htmx.esm.js` to the
exact pinned asset, but a real HTTP/browser module-graph check remains due.
No runtime cursor header, named DOM event, finite release sequence, close
reason, rendered café or cleanup result is accepted here. The existing
split-byte writes do not prove distinct reader chunks. There is no
waitUntil-specific observation in this candidate. Final full-workspace HF-03,
HF-04 and HB composition remain open.

### Independent finite-only native reconciliation

# Iteration 05 finite-only reconciliation (CRC)

## Scope and disposition

This note reconciles the two finite-only browser receipts with the later raw server snapshots. It supports only one explicitly clicked finite-stream run in each mode. Neither run exercised `/streams/persistent` or Drain. This is a bounded positive behavior observation, not acceptance of Sentinel C, HF01, the whole streams candidate, or any HF/HB row.

The whole C05 candidate remains blocked by the source review in `streams-iteration05-review.md` (missing an actual `named-check` DOM-event witness and arming finish before validating the real persistent close reason/abort/count). The finite-only run does not cover those paths. In particular, the generic `hx:release` frame and the finite source `finally` receipt do not prove observation of an `hx:release` DOM event. Café decoding/split-read behavior belongs to the unrun persistent path, not this finite-only evidence.

## Browser and raw server evidence

- Classic browser receipt: `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf01-iteration05-classic-finite-iab-receipt.md`, SHA-256 `1f58a145286f66ae74a24980c9c8ae84d8f6b55e223674219a26d8cfda3621c6`, run `f9cee9ad-efd3-423c-aebd-ea3c906cc801`, cutoff sequence 42.
- Classic subsequent raw server snapshot: `/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/streams05-finite-only/classic-finite-after-cutoff42.json`, SHA-256 `3b9a9ff77ddbaa4d8854479508b056c5303a1524b648094af61ac5cab5d4315f`. It contains the same run through sequence 42 plus sequence 43, with no persistent-stream request. The ordered receipts show one finite POST with `Accept: text/html, text/event-stream`; first frame; acknowledged `finite-first-swap`; literal `hx:release` frame; one `finite-source-finally`; acknowledged `finite-release-observed`; second frame and acknowledged `finite-second-swap` with `sameConnection: true`; EOF; terminal close with reason `ended`, `aborted: true`, `terminalCount: 1`, and `sourceFinallyCount: 1`. The receipt cutoff's direct GET is sequence 42; later raw read is sequence 43.
- ESM browser receipt: `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf01-iteration05-esm-finite-iab-receipt.md`, SHA-256 `a27f593a1d27889fd1dbfd8d660efba1f87e90a273a7e91e0834739b273f70ba`, run `2904ee9f-74b3-432a-9ea2-7b4bc10b8ae9`, cutoff sequence 79.
- ESM subsequent raw server snapshot: `/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/streams05-finite-only/esm-finite-after-cutoff79.json`, SHA-256 `5704167401be88eedc5d204414362c3cdef0760a176b5084966a14c0f380665d`. This server-wide snapshot includes earlier classic activity, then the distinct ESM run through sequence 79 plus sequence 80. Filtering by the ESM run ID, its ordered sequence 56–79 is the same finite-only progression described above: one finite POST with the SSE `Accept`, acknowledged first swap, release frame, one finite `finally`, acknowledged release-observed state, second same-connection swap, EOF and one terminal close with `reason: ended`, `aborted: true`, `terminalCount: 1`, `sourceFinallyCount: 1`. No persistent route is requested for this ESM run. The cutoff read is sequence 79; the subsequent raw read is sequence 80.

Across both modes, the receipts show `handlers-ready` with visible document state and the recorded Chrome UA, actual browser gate ACKs marked `found: true`, and a single finite click per mode. At the first held swap, the source remained enabled, the held control was disabled, and the request indicator was active. After the release frame/finally, the held control was enabled and request indicator cleared before the second frame. These observations support finite-only behavior for these two captured runs; they do not establish the whole Sentinel C contract.

## Post-freeze metadata qualification

The request candidate fixture's generated `fixture/deno.lock` hashes to `ff846e102d1e9367b3f92274981d5535aa770aaca11a9b2bd48fb181db5f8eb8`. The streams C05 root's generated `deno.lock` hashes to `ba1e6aa9ac847902bc148e2f29811f6e3c3d851fc0498e697aa2dfa441ec0447`. These were created by the real HTTP graph Deno checks after the respective source freezes; they are unmanifested generated metadata for the original request/C05 manifests, and are preserved as-is. The checks loaded the programs before creating lock metadata. The CDC record says the generated locks list the three served module digests and that no manifest-listed source or served bytes changed. Thus prior manifest-listed byte verification remains applicable to those listed files, but neither candidate should be described as wholly unchanged since freeze.

The race/history B manifest explicitly includes the inherited request fixture lock (`fixture/deno.lock`, same SHA above). That makes the lock part of B's frozen input set; it does not retroactively make it part of the earlier request candidate's 29-row manifest. Future HTTP graph checks must use the supported explicit `--lock` option with a CDC-owned lock path, as CDC directed; this CRC did not run another graph check.

## Limits

No persistent connection, named-check event, named close, Drain action, or café payload was observed in either finite-only run. No negative startup/cancellation guarantee is inferred. The C05 manifest-listed bytes were reportedly rechecked after these runs; post-freeze lock metadata is the stated exception. Final full-workspace build/dist and remaining HF03/HF04/HB composition evidence are still separate gates.

## v4 iteration04 initial race/history guard

The distinct independent CRC reviewed the unrun B source/output candidate.
Its original 26-entry manifest SHA-256 is
`07bcf955e648e83bd90d397fbd14dcfc470c29f45035ff0e6f5dadf1a2058fdb`.
The retained source/configuration packet and original review are in
[the B evidence directory](artifacts/v4-feasibility/iteration04/racehistory-candidate01/README.md).
The verbatim review below is transported from the CRC report SHA-256
`278319c2664df0c12133e143f9d761a6d851f78986fec2d9ca2b91e4a1509743`.
There was no server start or browser action for this blocked candidate.

# Race/history candidate01 — CRC source/output review

Disposition: **not ready for a positive race acceptance run**. The frozen
candidate has a source-level ordering gap in the final race discriminator. The
history source shape is ready for released runtime observation. This review
does not authorize server startup.

## Identity and check

- Exact dated root: `/private/tmp/lykn-p09-v4-s02-cc.iteration04-racehistory.20261216`
- Candidate source workspace is the root itself.
- Manifest SHA-256: `07bcf955e648e83bd90d397fbd14dcfc470c29f45035ff0e6f5dadf1a2058fdb`.
- Freeze record SHA-256: `bafb7964f2e07c8feffb98f0eb296f089296e427fab183354f04971c7bf7555d`.
- From this root, `shasum -a 256 -c racehistory-candidate01-manifest.sha256`
  verified all 26 rows, exit 0.
- Read-only inspection covered race/history Lykn sources and generated server,
  observer and entrypoints, the exact pinned upstream assets and freeze
  record. No files were changed; no commands rebuilt, served or exercised the
  candidate.

## Source/output guard findings

The served routes map the generated classic/ESM entries and observer, plus
the exact upstream core/ESM/SSE files listed in the manifest. The ESM entry's
`/upstream/htmx.esm.js` is explicitly served from the pinned asset; the local
file-URL Deno-check failure is disclosed in the freeze record and does not
exercise this browser-origin graph. A real HTTP/browser check remains due.

The race page has two enabled buttons with distinct request IDs that both set
`hx-sync="#race:replace"` and target the same result node
(`fixture/racehistory-server.lykn:53-65`; generated server output line 92).
The server holds A behind an eight-second bounded gate and records an A-entered
event. The observer retains the actual context and request objects from
request events, checks they are non-null objects, and emits actual `===`
equality comparisons across phases (`fixture/racehistory-observer.lykn:32-58`,
generated observer lines 32-58). After actual B DOM becomes `B-response`, the
observer waits for B's finally event and posts a real release for A. No driver
calls History APIs or substitutes behavior.

The history response is a full HTML document containing `hx-history-elt`;
controls, observer and sibling are outside its pane
(`fixture/racehistory-server.lykn:18-48`). Navigation uses actual GET
controls with `hx-target`, `hx-select`, and `hx-push-url="true"`; the observer
contains no programmatic `history.back`, `history.forward`, or state mutation.
Server receipts capture actual request path/query, method, `Accept`, HX
headers, request type and response status. The observer captures current URL,
pane text and retained sibling identity. The pinned upstream restore path uses
real `ajax` with `HX-History-Restore-Request: true`; root must use native
Back/Forward and verify actual refetches and the resulting headers/status/DOM.

## Blocking race ordering gap

In `fixture/racehistory-observer.lykn:80-105` (generated output lines 67-103),
the final `race:final-discriminator` is recorded after awaiting the A-final
promise, but it does not wait for the server's `A-late-response-attempt` event.
The A-final promise is resolved by the ordinary `htmx:finally:request`
listener (`racehistory-observer.lykn:50-58`), which can already have resolved
when B replaces A. The `/racehistory/release-a` route immediately resolves A
and returns its ACK; the A handler records the late attempt only after that
resolution (`fixture/racehistory-server.lykn:173-203` and `:212-220`; generated
output `racehistory-server.js:156-175` and `:185-194`). There is no server
acknowledgment that the late attempt has
occurred before the browser samples `race-result`.

Therefore the fixture's final DOM sample can precede the actual late A
response attempt. A later direct `/receipts` read may show that the server
attempted A, but the candidate has no timestamp/order link proving the already
captured DOM discriminator came after that attempt. The required “late A
attempt, then retained B DOM” oracle is not established by this source path.

There is a separate bounded-wait emission defect: `bounded-await` is authored
as a plain `(func ...)` with return annotation `:promise`, rather than an async
function returning the awaited value (`fixture/racehistory-observer.lykn:111-122`).
Generated output is ordinary `function boundedAwait` at lines 98-127, contains
`await Promise.race` at line 109, and applies a Promise return-value guard to
the awaited result at lines 130-131. The freeze record's Deno check exit 0 is
not runtime evidence for invoking this function. The browser callback uses it
immediately after B's DOM swap before posting A's release
(`fixture/racehistory-observer.lykn:84-90`), so this output cannot establish
the automatic bounded release path. This finding is limited to the exact
source/output mismatch; CRC did not run browser code or claim a particular
browser exception.

The race gate is also single-use per server process: `held-a` and its resolver
are allocated once at module startup (`fixture/racehistory-server.lykn:5-10`)
and are not recreated per `flowId`. A second race in the same server process
will observe the already-settled promise. If the released review runs race
coverage in both classic and ESM modes, the second mode cannot be treated as a
fresh hold with this candidate. This does not affect a single-run specimen.

## Boundedness and remaining evidence

Client-side receipt and event waits are bounded and have cleanup, but the
server receipt route awaits `request.json()` directly without a deadline
(`fixture/racehistory-server.lykn:222-230`; generated output
`racehistory-server.js:196-204`). A timed-out/aborted client post does not
itself establish that this server-side body read has settled. This conflicts
with the issued directive's bound on receipt/read waits.

History request/status/restore behavior has not run. The ESM browser-origin
graph has not run. The freeze record reports no full package build or dist;
final full-workspace build/dist remains open for HF-03. No HF-01 or HF-04
acceptance follows from source presence or generation, and no HB row closes.

No additional generated startup-binding, inline-code, fake-host, route-map,
history-driver or equality-emission defect was found in this bounded static
review.

## v4 original delivery native reconciliation

The initial original HF04 delivery batch has mixed disposition, with all
source/output and native evidence preserved in
[its packet](artifacts/v4-feasibility/delivery-initial/README.md).
The independent source guard SHA-256 was
`8b7ebd47c276cb6b9fb6dc88ab77d6644a6db43aeb4c17d24a24dd987a52b98a`.
The verbatim independent native reconciliation below is SHA-256
`48f44e9257a8caaf57ef6f3a0b65a1a99ecb8d0c9ec3cd8849190f862f51e8d3`.
Whole ESM failed cleanup after a premature receipt/label; no HF/HB row closes.

# Delivery batch initial native reconciliation (CRC)

## Scope and disposition

This is a read-only reconciliation of the three root-owned native runs against the original frozen delivery candidate. Classic and negative/recovery produced bounded positive observations for their scoped criteria. ESM produced the intended partial identity/request observations, then an actual post-receipt cleanup TypeError. The ESM case and the complete delivery batch do not pass. No retry, source change, server start, or browser action was performed by CRC. This does not close HF04, any HB row, or full composition.

## Exact records and observations

The source candidate manifest is `6768711c3797f90723a8ebf057048906dd4cd08294f601e1b79d726dba25d35c` (119 entries). Root reported verifying all entries before and after the browser runs, and that complete source-workspace inventory comparisons were identical. The runs used an owned DENO_DIR and explicit fixture lock; these are the original frozen inputs.

- Classic browser receipt: `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf04-delivery-initial-classic-iab-receipt.md`, SHA-256 `943c5e4cda23155c6dea10456f962f4a8f5f511c26c60b8adb8785a69d6980cd`. Matching raw readback: `/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/delivery-initial/classic-after-root-read.json`, SHA-256 `a452567ee65fe81880b0f2cb31c7cde89777893a65ab559864c5e51ea72f9f8a`. One fresh visible Chrome tab/run, one click, no browser errors. Actual registration on classic 4.0.2 host returned `undefined` then `false`; target changed before real `htmx:finally:request`; server recorded one real GET with `Accept: text/html, text/event-stream`, HX headers and matching run ID; one acknowledged receipt.
- Negative/recovery browser receipt: `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf04-delivery-initial-negative-iab-receipt.md`, SHA-256 `c5fa1913a88e5c56f530f651e51d58f3d17a6498676dfa9c210361a643e5c6d0`. Matching raw readback: `/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/delivery-initial/negative-after-root-read.json`, SHA-256 `0a05536e3a30f169accc8b20b9149ac854fd28c8469582eb63edd75fef1c183c`. On a fresh no-core page, the actual early SSE script produced `Uncaught ReferenceError: htmx is not defined` in a real Window ErrorEvent while the script still reported native `load`. The core then loaded, SSE recovery registered on the actual classic host with `undefined`, and one real request changed the target before `htmx:finally:request`; server recorded the actual SSE `Accept` and HX fields. One acknowledged receipt; no other browser errors/warnings were reported.
- ESM browser receipt: `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf04-delivery-initial-esm-iab-receipt.md`, SHA-256 `0cc2328a7ff6ad8b11ab2a346b1e6d41850e6569c62d4d6fc4308501f0c2b309`. Matching raw readback: `/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/delivery-initial/esm-after-root-read.json`, SHA-256 `4295f90dd576ff5b3abf71108d1b94970e58fe6005df881501d386d6215194f4`. The actual bridge references compared strictly equal; both equaled the natural pre-assignment `window.htmx`. After classic core load, the retained ESM object and new classic global were distinct. Two actual SSE registrations on the new global returned `undefined` then `false`. A fresh processed classic button produced a genuine `htmx:finally:request`, changed target and one server-observed GET with the SSE `Accept` and matching HX fields. The server accepted one receipt containing the seven-row trace. **After the UI had set `esm/classic identity complete` and after that receipt, the browser logged `TypeError: dynamicRequestButton.remove is not a function` at generated `delivery-esm-entry.js:64:55`.** The actual transient `#delivery-request-classic` remained in the DOM (count one). The receipt precedes the failing `finally` and therefore does not record that cleanup error. This confirms a cleanup defect in this frozen source/output; it is not an inference about the bridge or registration behavior.

The exact emitted source at generated ESM entry line 64 is `dynamicRequestButton.value ? dynamicRequestButton.remove() : null;`; the binding is a Lykn cell wrapper `{ value: null }`, assigned the real button at line 35. It calls `.remove()` on the wrapper rather than dereferencing `.value`. This directly explains the observed TypeError and remaining element for this candidate. The positive identity/request evidence remains useful partial evidence only; the displayed completion label is premature because it is written before `finally` runs.

## Receipt-body bound

The browser receipt helper bounds its `fetch` and response-body read, aborts its client controller, and requires successful status plus acknowledgement before setting the completion label. Separately, generated server handler `delivery-server.js` lines 36–43 directly awaits `request.json()` with no independent server body-read deadline. Client timeout/abort does not establish a server-side deadline. The issued wording bounds the observer's client POST/ack path; no server read bound is claimed. If the acceptance contract requires an independent server deadline, retain that as a scoped gap for the final correction. The two successful finite JSON cases do not establish behavior for a stalled or partial request body.

## Process and limits

Root reports the owned Deno server process was stopped with Ctrl-C and exited 1 (expected interrupt status). All evidence above is limited to these three exact runs. The Deno ESM entry/bridge `file:///upstream/htmx.esm.js` TS2307 check limitation remains as recorded; the browser did resolve the served URL in this run. No broader mixed-runtime safety claim is made. Any corrected candidate requires its own freeze and fresh runtime evidence; this initial ESM receipt cannot be counted as a clean completed case.

## v4 iteration06 stream guard and scoped native eligibility

The final C06 stream candidate is retained in
[its exact packet](artifacts/v4-feasibility/iteration06/streams-candidate/README.md).
CRC independently verified61 manifest entries and49 inventory files. Its initial
no-release draft e564856a and final consolidated scoped-positive report5cb8b909
remain separate retained versions. Source/output did not change between reviews.
Full C remains blocked at the cap by server JSON body-reader timeout cleanup;
no repairs are authorized. The final report below explicitly permits finite-JSON
positive native specimens only; it does not close any HF/HB row or Arc01.
Verbatim independent report SHA-256:
`5cb8b909ff0ed49f625a72cb5208722757b8a07004cedccd430d1f855efe738a`.

# C06 streams independent source/output guard (CRC)

## Disposition

C06 is **not acceptable for closure** under the final iteration06 criteria. One definite blocking gap remains in the server JSON body-reader deadline/cleanup: emitted `boundedJson` races `request.json()` against a timer, throws on the timeout sentinel, and clears the timer, but it never obtains or cancels/releases a `ReadableStream` reader. This leaves an in-flight body read without the explicitly required reader cleanup. The same helper serves `/streams/receipt` and `/streams/ack`. This timeout-path defect does not itself block a narrowly scoped positive native observation using the fixture's ordinary finite JSON receipt/ACK bodies. Based on the source/output review, the root operator may run the finite specimen and the persistent-plus-Finish specimen as positive observations, stopping on any timeout/error/mismatch; the full C criterion remains blocked and no timeout/cancellation behavior may be claimed. No repair or further refinement is authorized; return the unresolved C06 finding for CDC disposition at the five-refinement cap.

The rest of the scoped C06 event/order/close/cursor/cleanup paths inspected as source and emitted output match the final criteria. This positive static assessment does not waive the body-reader blocker or establish runtime behavior.

## Scoped native eligibility

- **Finite-only specimen:** source paths for finite frame one, native `hx:release` DOM dispatch, release-before-second-frame, same-response second swap, EOF/finally/terminal counts, and actual finite receipt/ACK sequencing are bounded and have no further static blocker. Root may run this specimen with the documented one-click procedure and ordinary finite JSON payloads. A successful run supports only those finite-path observations; it does not establish timeout body-reader cleanup, persistent behavior, or whole C acceptance.
- **Persistent plus Finish specimen:** the named-check/native no-swap path, unnamed swap/UTF-8 render path, six server-recorded cursor requests, persistent close-before-arm, actual Finish click, receipt drain, seven explicit listener removals, source disconnection check, and final acknowledged completion are source/output coherent and gated without operator-timing dependence. Root may run this specimen under the documented flow, again stopping at the first failure. It can provide positive-path evidence only; the same server `boundedJson` timeout cancellation gap remains open for all POST receipt/ACK routes.
- CRC does not start the server or operate IAB. The author command record is an attestation, not independent command-output reproduction. Full merged build/dist remains a later gate.

## Frozen identity and inventory

- Workspace: `/private/tmp/lykn-p09-v4-s02-streams.iteration06.20261216/source-workspace`.
- Candidate manifest: parent `manifest.sha256`, SHA-256 `1d10a3baa92a56fd34a7e26911e039d83c064bbd0cf74e9ce41723c218aafd34` (61 entries including named external inputs/evidence). `shasum -a 256 -c ../manifest.sha256` from the exact source-workspace succeeded for all listed entries.
- Workspace inventory: parent `inventory.txt`, SHA-256 `cd079065352c2f97e8dfce63d23585cb0aaf62c66bbf4de0ba9198865fe1e250`; it lists 49 workspace files. A sorted native `find . -type f` inventory comparison from the workspace matched exactly. The 49 files comprise 12 source/config inputs and 37 generated build/dist files. No candidate lock/cache is in this workspace; the command record names an external lock path.
- Command record: parent `command-record.txt`, SHA-256 `6e8d9bca490b9d1b56278700ca3136dcd738f6b406e0c742ab6eb976b35d28f5`. It attests real fmt/check/lint/build/dist and Deno results. The packet retains no separate raw stdout/stderr/exit captures for those commands; therefore these are author-recorded results, not independently reproduced CLI evidence or complete raw transcripts. No generation was run by CRC.
- Comparing C05 to C06: among source fixture files only `fixture/streams-observer.lykn` differs. The generated build/dist `streams-observer.js` and the expected package build stamps differ; other compared build/dist contents are unchanged. The C05 post-freeze `source-workspace/deno.lock` remains in its old root and was not copied into C06; C06 uses its recorded external lock path. This scoped comparison does not claim the C05 root was unmodified or the final merged workspace was built.

## Source/emission checks

- The emitted `boundedAwait` is an actual async function and returns/throws the resolved timeout race value correctly, without a Promise-instance check on an awaited value. Server gate sentinels are checked and converted to stream errors. The earlier `releaseAfterOrder` cell dereference is now emitted as `releaseAfterOrder.value`.
- Finite release path installs an actual `hx:release` DOM listener on the finite source. Its synchronous body captures actual target/detail/order and count before its first async receipt; the generic SSE after-message path then requires one matching native event, the same actual data/ID, empty finite payload fields, and native DOM event order before acknowledging generic release. Finite request-finally requires one source-finally and one matching release witness, unsettled first state, then waits for controls/indicator to settle, marks released, and ACKs before server emits the second frame on the same response. EOF and terminal close have separate counts.
- Persistent named path installs a native `named-check` event listener on the original persistent button. Its observation captures actual target, detail data/id, order, text and original-node identity. Generic after-message requires that actual witness and count, `named` data, `base` id, unchanged target text/node, and ACKs the no-swap named event. Named `close-me` remains a separate named close and does not increment the unnamed counter.
- Persistent cursor readback selects actual server `persistent-request` receipts for the run, requires exactly six, preserves attempts 0–5, checks actual `Accept` contains `text/event-stream`, and validates Last-Event-ID progression `null`, `base`, `base`, `only-2`, `only-2`, `null`. This includes the server's actual `id: only-2`, NUL-containing `id: bad\\u0000id` frame and empty-ID reset paths. Server code records actual request headers and ordered sequence; emitted frame encoder receives the NUL-bearing JavaScript string and records bytes from `TextEncoder`.
- Café is written as UTF-8 prefix, byte `195`, byte `169`, and suffix; the client checks rendered `café` on the second unnamed persistent swap. This tests split server writes and rendered text only, not a guarantee about browser network read boundaries or decoder behavior.
- Persistent close listener validates actual source target, reason `message`, aborted signal and exactly one close. It drains earlier pending receipts, checks failures, fetches/validates six cursor records, obtains the persistent-close receipt ACK, and only then sets `finishArmed` and enables the Finish button with a marker derived from the observed reason/abort/count/cursor values. The finish path waits on close and finite-terminal promises, checks reason/count/state, drains all tracked promises, checks failures, removes seven owned listeners, removes the persistent node and checks `isConnected === false`, ACKs cleanup, then sends/awaits the final receipt before showing completion.
- `track` excludes only `close-stream` from its own pending array, avoiding self-drain; close observation snapshots pending before it tracks itself. Bounded waits clear timers. The server uses exact method/path route keys and explicit 404 behavior. The emitted JS contains async functions for awaited observer/server helpers and the route handlers reviewed.

## Definite blocker: body reader cleanup

The issued final C criterion calls for an independent bounded server receipt body-read helper with actual timeout rejection **and timer/reader cleanup**. In source, `bounded-json` invokes `(request:json)` inside `Promise:race`; on timeout it throws the sentinel as an `Error` and runs `clearTimeout`, but retains no `request.body` reader and calls neither reader cancellation nor release. Emitted `server-streams.js::boundedJson` confirms:

```js
const value = await Promise.race([request.json(), timeout]);
if (value === `timeout:${stage}`) throw new Error(value);
...
finally { clearTimeout(timer.value); }
```

Thus timeout rejection and timer cleanup are present, but server body-reader cleanup is absent. A client-side abort is not a substitute for server cancellation. This affects both JSON POST routes that use this helper. It is a source criterion gap even though no stalled body was exercised and the happy-path receipt payloads are finite.

## Verification limits and remaining work

The recorded local Deno checks for generated ESM entry files fail with TS2307 because the browser-root `/assets/htmx.esm.js` is resolved as `file:///assets/htmx.esm.js`. This is a real local check failure and remains a browser HTTP graph question; no mirror or rewrite was used. The command record reports clean Lykn checks/build/dist and generated classic/server checks, but raw command output/exit files are absent, so preserve that as attestation. No server/browser run exists for C06. Actual runtime evidence, full-workspace/package reproduction, and separate Arc01 composition/HB review remain necessary; this report does not close HF01/03/04 or HB.

## v4 iteration06 classic stream runtime — finite positive, persistent failed

Primary root receipt SHA-256
`6365c96a59535df67e8494ed056a6c77b70acce258514a326d1dc4a789f3567a`
and the later raw snapshot6036f229 are retained in the
[C06 native packet](artifacts/v4-feasibility/iteration06/streams-candidate/native-run/cdc-run-record.md).
The original independent reconciliation585f69b2 and its separately issued timing
qualification528f156f are transported verbatim below. Both must be read together:
native/generic initial named snapshots showed persistent-initial; a later
unnamed reader changed the target before the async comparison. No named-event
swap or unique registration cause is inferred. No Drain/ESM/retry or source
repair occurred. C/HF01/HB02/Arc01 remain open at the final refinement cap.

# C06 classic native runtime reconciliation (CRC)

## Disposition

This is the one root-owned classic-mode run against frozen C06. It confirms the finite specimen's scoped native behavior, then fails the persistent specimen. The C06 persistent flow is not accepted, the native receipt/cursor sequence is not valid, and no Drain/Finish observation occurred. No source was changed and no rerun was performed. Preserve the prior C06 static review (`streams-iteration06-review.md`, SHA-256 `5cb8b909ff0ed49f625a72cb5208722757b8a07004cedccd430d1f855efe738a`): the independent server JSON body-reader timeout/cancellation cleanup gap remains open even though this run used ordinary finite bodies. No HF/HB or Arc01 closure follows.

## Exact records

- Frozen candidate manifest: SHA-256 `1d10a3baa92a56fd34a7e26911e039d83c064bbd0cf74e9ce41723c218aafd34` (61 entries). Root reports post-run hashes and full 49-file inventory were unchanged.
- Root IAB receipt: `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf01-iteration06-classic-streams-iab-receipt.md`, SHA-256 `6365c96a59535df67e8494ed056a6c77b70acce258514a326d1dc4a789f3567a`; tab 125; run `8ef356c5-2eec-4d34-ad04-5b53cba65aa0`.
- Server readback: `/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/streams06-positive/classic-after-cutoff76.json`, SHA-256 `6036f229dba78310dee03dbbbcb253b126aa357719401cd7055124831201f21c`. This saved readback includes events after the receipt page's sequence-76 cutoff; those later retry requests are separated below. Root reports the owned server was stopped by Ctrl-C with exit 1.

## Finite specimen: scoped positive observation

One finite click produced actual `finite-one` while the held control was disabled and request indicator active. The actual native `hx:release` event was targeted at the finite source with empty data/id at event order 2, before its matching generic SSE event at order 3. Request-finally count was one while held; controls/indicator settled before `finite-two` on the same response; EOF and terminal close were each observed once (`reason: ended`, `aborted: true`). Server sequence 13 opened the POST; release frame was sequence 20; receipt rows 23/25/27 recorded native release, correlated generic event and source-finally; release-observed ACK was 31; second frame 32; EOF 37; terminal close 39. No errors were recorded at the finite check. This run supports only the finite-path observation, not C as a whole or timeout/reader cleanup behavior.

## Persistent specimen: blocking failure

After one visible Connect click, server sequence 41 recorded persistent attempt 0 with `Accept: text/html, text/event-stream` and null Last-Event-ID. It wrote `id: base` (42) and `event: named-check` (43). Before any browser named-check receipt, a second persistent GET arrived: sequence 45, attempt 1, same Accept and null Last-Event-ID. That connection wrote the café prefix/C3/A9/suffix in 46–49. The browser then recorded the actual named-check DOM event against the original persistent source with `data: named`, `id: base`, and event order 5, but its native no-swap assertion failed because the target had already changed from `persistent-initial` to `café`; async failure was recorded at receipt 51. Generic named observation and café rendering receipts followed, but the named no-swap/original target criterion had already failed.

At the sequence-76 readback, seven persistent requests were present with attempt/Last-Event-ID pairs:

`0/null, 1/null, 2/base, 3/null, 4/only-2, 5/null, 6/null`.

Attempt 6 was already recorded as unexpected at sequence 75. Later entries in this same raw readback show further automatic requests, attempts 7–9 (sequences 78/81/84), all unexpected with null IDs. Those were subsequent server retries without another user stimulus, not part of the cutoff-76 receipt. Root later observed café mismatch, named-target-changed and async-failures-before-finish records; two SSE network errors followed. No Drain or ESM action occurred. Consequently this run does not establish the required six-connection cursor sequence, named no-swap, café behavior in the composed persistent case, or Finish/cleanup completion. The `[195]`/`[169]` server writes and rendered café do not prove browser read splitting or decoder behavior.

## Source-supported causal inference (not an independent runtime fact)

The runtime fact is two immediate attempt-0/attempt-1 GETs from one Connect click, both with null Last-Event-ID, before the first named receipt. A source-supported explanation is duplicate SSE trigger registration before the first response establishes an active SSE connection:

1. Pinned core constructor `src/htmx.js:176–180` registers `initialize()` for `DOMContentLoaded` while the document is loading; `initialize()` calls `process(document.body)` at `1250–1265`.
2. The classic fixture's body includes the synchronous core/SSE scripts followed by its module entry (`fixture/server-streams.lykn:82–85`). The observer module itself calls `htmx:process document:body` during `initialize` (`fixture/streams-observer.lykn:685`), before returning from the top-level awaited initialization in the classic entry. Thus there is a module-triggered process scan in addition to core's later DOMContentLoaded scan.
3. Pinned SSE code `dist/ext/hx-sse.js:400–406` rescans the root and descendants on every `htmx:after:process`. Its `processElement` (`336–345`) prevents adding a new trigger only when `element._htmx?.sse` already exists; that property is set inside response handling at line 145, after a request receives an SSE response. Before the first click/response, two process scans can therefore attach two trigger callbacks. Both callbacks can observe no active connection and issue a GET before either response assigns the SSE connection.

This causal chain is an inference from those exact source paths and is consistent with the two observed GETs and null cursor IDs. The receipt directly proves the duplicate requests; it does not by itself prove which of the two processing scans caused the duplicate callback registration.

## Limits and acceptance consequence

The persistent run stopped at its first named-target mismatch; no repair, retry, or Finish attempt is authorized by this evidence. Preserve the valid finite-only positive observation and the persistent failure separately. The final refinement cap remains in force: the duplicate-start behavior and the previously reported server body-reader cleanup gap return to CDC for explicit disposition. This report contains no independent CLI rerun, source edit, server action, or browser operation by CRC.
# C06 named-target timing qualification (CRC addendum)

This addendum qualifies the wording in `streams-iteration06-classic-runtime-reconciliation.md` (SHA-256 `585f69b2ac8d604404696419d03ee762eb0fb1ec557435e31d008547121615df`) without changing that preserved record.

The actual native `named-check` DOM event observation did **not** see or cause a target change. The raw server readback shows its browser receipt (`persistent-named-dom-event`, server receipt sequence 51) captured `text: "persistent-initial"`, `eventTargetIsSource: true`, data `named`, ID `base`, event order 5, and `targetIsOriginal: true`. The generic `persistent-named-no-swap` receipt at sequence 53 also captured `persistent-initial` and the same original node. The subsequent unnamed café observation at sequence 55 captured `text: "café"` with the same node. The recorded async `named-check DOM dispatch witness mismatch` occurred later when the generic handler resumed after its receipt await and compared the stored native snapshot text with the then-current target text. It must be described as a late generic comparison failure after the intervening café swap, not a native named-event snapshot mismatch.

This timing qualification does not change the persistent failure or acceptance consequence: two initial GETs (attempts 0 and 1) with null Last-Event-ID preceded the named receipts; the second stream's café frame changed the shared target before the generic named handler completed its discriminator. The observed six-cursor sequence remained invalid and later retries were unexpected. The source-based duplicate-trigger explanation remains an inference consistent with these events; receipt arrival timestamps alone do not prove the native DOM callback execution time.

Evidence: IAB receipt `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf01-iteration06-classic-streams-iab-receipt.md`, SHA-256 `6365c96a59535df67e8494ed056a6c77b70acce258514a326d1dc4a789f3567a`; raw snapshot `/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/streams06-positive/classic-after-cutoff76.json`, SHA-256 `6036f229dba78310dee03dbbbcb253b126aa357719401cd7055124831201f21c`.

## v4 iteration06 B/D source guard and scoped D native observations

The [exact final B/D packet](artifacts/v4-feasibility/iteration06/bd-candidate/README.md)
retains source/build/dist hashes, raw author commands, full archive and native
receipts. CRC source guard e06606e5 blocks B asset serving because its awaited
Response is checked as Promise. D source terminal ErrorEvent predicates remain
incomplete; only independently guarded positive observations were released.
No B server/browser action or post-freeze source repair occurred.

Original aggregate D operator receipt SHA-256
`1f6e7b79f14dd8547227cdda9741878b207146bcb87fe329c2f2361b6f78ab8e`
and three actual server snapshots support classic, expected negative/recovery
and ESM-plus-classic positives, with real cleanup before ACK and exact extra
error/console gates. Candidate99 and record45 hashes and full inventory remain
unchanged. Those positives do not repair D's terminal predicate or close HF04.
The independent source report e06606e5 and separate runtime report d238ba31 are
transported verbatim below. B/C/D acceptance gaps and the cap remain explicit;
original full-workspace/package proof continues separately without fixes.

# B/D iteration06 independent source/output guard (CRC)

## Frozen identity

- Candidate: /private/tmp/lykn-p09-v4-s02-bd.iteration06.20261216/source-workspace.
- Source/build/dist manifest: records/bd06-freeze-manifest.sha256, SHA-256 d51d1f9cdf9e5afc395f024bbbb762e0cefbe7346abb27670d92a156cfb009e9, 99 entries. Verified successfully from the candidate root.
- Sorted inventory: records/bd06-file-inventory.txt, SHA-256 99aed9431aa9e53756309b0a23e99d4e16cca9e06985949e9c471301009f6543, 99 files. find . -type f | sort matched the inventory exactly from the candidate root.
- Freeze packet: records/bd06-freeze-packet.md, SHA-256 dbb2836b099bdff61e825a3908ce41bbeaf53e19398721674284417a6fa94137.
- Captured command/evidence records: records/bd06-records-manifest.sha256, SHA-256 d7d58f449c3ab1fe4afba50b14bb0488b91777c6724dae1428ec4bf26e86edf4; its entries verify. This batch contains actual captured stdout/stderr/exit records. CRC did not rerun generation or Deno commands.
- No server or browser run occurred in this frozen B/D root before this review.

## B: blocker, no native release

A definite emitted return-type guard prevents B's asset routes from working:

- fixture/racehistory-server.lykn:120–125 declares serve-file as async with :returns :promise, but its body resolves Deno:readTextFile and constructs/returns a Response.
- Emitted target/lykn/build/htmx-fixture/racehistory-server.js has async function serveFile(...); after constructing that Response, it checks that the resolved value is instanceof Promise. The response is an object, so the helper throws serveFile: return value expected promise, got object.
- The route asset branches await serveFile for the pinned upstream scripts and generated B entry/observer modules. Both classic and ESM race/history pages require these routes; the B entry cannot load the core/SSE code and its module graph cannot become active. The recorded Deno check does not catch this runtime return guard.

Therefore B is not eligible for native release from this frozen candidate. Its authored A/B event, retained context/request identity, late-attempt gate, history selectors and server receipt paths are otherwise source/output coherent, but they cannot be credited without served modules. No server/browser action is authorized for B; the browser-origin ESM TS2307 check remains a separate documented local-Deno limitation.

If a separately authorized future run is ever performed on a valid candidate, the A/B clicks must be issued back-to-back in one browser automation batch, with no tool wait or human pause between them. The server holds A for only 8 seconds. Wait for the actual B DOM event and the correlated server late-attempt ACK/readback afterward; a client-side release request alone is not the late-attempt witness. This is operational guidance, not permission to retry this freeze.

## D: terminal native ErrorEvent gap and scoped observation eligibility

The D source/emitted paths correctly implement the actual registration wrapper (receiver-bound Reflect.apply with unchanged original arguments/result), same-URL ESM bridges and natural pre-assignment global comparison, later distinct classic host, real processed request/target/server headers, and cleanup after the mode outcome. The shared bounded-json-body is emitted as an actual body reader with a 5-second reader.read() deadline, bounded 1-second cancel settlement, timer clear and releaseLock() cleanup. D's server maps timeout/malformed receipt bodies to negative ACK responses. All three entry modes separate resultCell/failureCell, run cleanupDelivery in finally, append cleanup evidence before the final receipt, wait for receipt ACK, and only then set a terminal status. ESM resolves the cell to the actual button and binds its native .remove() receiver; classic/negative/ESM remove the exact request listener and restore the original registration method.

One source-level terminal predicate gap remains: errorEvents is populated by a real global window ErrorEvent listener and included in the final receipt, but classic and ESM completion conditions do not require errorEvents.length === 0. loadScript resolves load on a native script load event even if that script also raised a runtime ErrorEvent. Thus an unhandled native runtime error can be recorded while the source still displays classic complete or esm/classic identity complete if the later request and cleanup predicates pass. Negative mode checks only that the first captured native event has errorName === ReferenceError; it does not require that it is the genuine early /upstream/hx-sse.js htmx is not defined event, exactly one expected pre-recovery error, or no subsequent native errors. Its failureCell catches thrown fixture errors, not unhandled native Window ErrorEvents. This leaves the issued keep the genuine early SSE ReferenceError separate from unexpected errors terminal criterion incomplete.

This does not prevent a scoped root-owned observational run of D from producing useful actual browser evidence, but it cannot close D by source terminal status alone. The root operator must independently require all of the following from actual receipts, DOM and console before crediting a mode:

- Classic and ESM: errorEvents is empty and there are no unexpected browser console errors, in addition to actual registration/identity/request/header/target checks and all cleanup flags/errors.
- Negative: exactly one genuine native early ReferenceError from the upstream SSE script before core recovery, with the actual htmx is not defined source/message correlation; no further native ErrorEvents or unexpected console errors after that; actual recovery/request checks and all cleanup flags/errors.
- Every mode: cleanup completed without errors, final receipt was acknowledged after cleanup, and the page's complete marker agrees with the receipt. If any criterion differs, the mode fails even if the page displays completion. No retry on this frozen candidate.

Those manual checks are a bounded evidence-protection condition for an observation, not a claim that the source terminal predicate is correct. Full D acceptance/closure remains open at the final refinement cap.

## Shared reader and package/local-check limits

The emitted shared reader's successful and timeout branches were inspected: reader acquisition, read() deadline race, cancellation bounded to 1 second, timer clear and reader lock release occur; cleanup failures are preserved and rethrown. This closes the earlier client-timeout-versus-server-body-read gap for source shape, but CRC has not exercised a stalled/malformed HTTP body.

Local Deno checks of both browser ESM entry graphs retain the recorded TS2307 file-URL failure for /upstream/htmx.esm.js; no generated mirror/rewrite was used. This is not evidence that the browser HTTP graph fails. Actual browser module routing remains unobserved. The full merged workspace build/dist, root-owned runtime receipts, and separate Arc01 composition/HB review remain mandatory. The unrelated C06 classic persistent failure and C06 body-reader cleanup blocker are not B/D evidence and remain separately recorded.
# D06 native runtime reconciliation — bounded observations

Review scope: independently reconcile the three iteration 06 delivery-mode browser/server observations against the immutable D06 candidate and the scoped source guard. This is a runtime reconciliation only; it does not revise the source guard or close D/HF04/Arc01.

## Frozen and observed evidence

- Candidate: `/private/tmp/lykn-p09-v4-s02-bd.iteration06.20261216/source-workspace`, 99-path manifest SHA-256 `d51d1f9cdf9e5afc395f024bbbb762e0cefbe7346abb27670d92a156cfb009e9`.
- Independent scoped source guard: `/private/tmp/lykn-p09-v4-s02-crc.20261216/bd-iteration06-review.md`, SHA-256 `e06606e52eaaf9c344fca6eaad688c388f2deab2e9206a71733fdcaa201b679b`.
- Operator aggregate: `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf04-iteration06-delivery-iab-receipt.md`, SHA-256 `1f6e7b79f14dd8547227cdda9741878b207146bcb87fe329c2f2361b6f78ab8e`.
- Independent server readbacks and their verified SHA-256 values:
  - `delivery06-positive/classic-after-root-read.json` — `4215ffd198f9380a0ae70a1eb8634cd8c8c192f492db102ffc86c5b5da08ba0b`.
  - `delivery06-positive/negative-after-root-read.json` — `6f74766da6d76833b4e79971c99d793c7a355b6d4aa7d3a77c5459652a6a3dfd`.
  - `delivery06-positive/esm-after-root-read.json` — `a71c88b1e978e2e7e971e7bfe0f8c64ad96c845b7ec46d95e8a1647c26cb984d`.

The three readbacks preserve cumulative server records: classic action sequence 1, negative/recovery action sequence 2, and ESM/classic action sequence 3. Each action is a real `GET /delivery/action`, with `Accept: text/html, text/event-stream`, `HX-Request: true`, `HX-Target: div#delivery-result`, the corresponding page's `HX-Current-URL`, and the expected mode-specific `HX-Source`. Run IDs in the browser receipts match the corresponding actual server records.

## Mode outcomes

- **Classic, tab 127 / run `73cc35c5-84f3-4ddd-9665-a0600bfcb9cf`:** one actual classic-host registration returned `undefined`; the repeated registration returned `false`. The browser recorded `htmx:finally:request` for `delivery-request` and read the changed target text `real-htmx-request-complete`. Native window errors and console warnings/errors were empty. The four emitted-fixture cleanup fields were true, cleanup errors were empty, and the receipt records cleanup before acknowledgement.
- **Negative and recovery, tab 129 / run `342c3ad0-2dec-4b14-8a6e-dd368a6d75ad`:** the captured native error was exactly `ReferenceError: htmx is not defined` from `/upstream/hx-sse.js:370:5`, before that script's `load` and before core `load`. The same single error was captured in the browser console. A later real registration returned `undefined`, SSE loaded, and the actual request reached `htmx:finally:request` and the expected changed target. No later native or console errors were present. Cleanup flags were true with no cleanup errors before ACK.
- **ESM plus classic, tab 131 / run `8a2c344a-2fab-4077-9f56-11a8ce083f80`:** actual bridge references were strictly equal to each other and to natural `window.htmx` before classic assignment. Loading classic created a different current global; both registrations then targeted that real current classic global and returned `undefined` then `false`, distinct from the retained ESM object. The actual `delivery-request-classic` request reached `htmx:finally:request` and changed target text. The transient control count was zero after removal; native and console error collections were empty. Cleanup flags were true with no cleanup errors before ACK.

These observations agree with the receipt's fresh visible Chrome 158 tabs, one Start click per mode, and independent direct receipt reads after ACK. The three runs are positive bounded observations on the exact frozen candidate, not independent proof of every source predicate.

## Verdict and limits

The observed classic and ESM runs had no unexpected native or console errors; the negative run had the one expected early `ReferenceError` and no subsequent errors. Thus, these three actual runs satisfy the stricter error checks imposed by the operator for these individual observations.

The source-level terminal ErrorEvent predicate gap in the independent guard remains: the fixture records/receipts errors, but the classic and ESM completion predicates do not require an empty terminal error collection, and the negative predicate does not enforce exactly one expected error with zero later/unexpected errors. The successful captures do not repair that missing source predicate. D/HF04/Arc01 therefore remain open.

The runs exercised finite request payloads. They do not establish stalled or malformed request-body timeout, reader cancellation, or reader-release behavior at runtime. The browser-origin ESM graph did run in the browser in this bounded observation; the separate local Deno TS2307/file-URL check remains a distinct limitation. This evidence does not close the independent full-workspace package/build/dist reproduction. B had no browser run because of its separate static asset-serving blocker; C's failed stream observation is separate and is not contradicted by these D06 delivery observations.

The operator reports the server was stopped with Ctrl-C (exit 1), and all 99 candidate plus 45 record hashes and the 99-file workspace inventory were rechecked without change; I did not operate that server or browser. These are attributed to the aggregate receipt, not independently rerun here.

## v4 final workspace and package reproduction

HF03 is independently reproduced/done for the exact composed candidate, with
[the complete retained packet](artifacts/v4-feasibility/workspace-composition/README.md)
and [distinct CRC review](artifacts/v4-feasibility/workspace-composition/independent/independent-package-review.md).
CRC used its independently source-built compiler, fresh29-input/25-Lykn
workspace and fresh consumers. Full gates passed, all29 build files match,
and57 dist files differ only in two generated stamps. Real graphs, retained
IIFEs, actual missing-sibling failures and narrow checkJs positive/negative
controls are reproduced. Exact A/HF02/C/D module applicability is explicit.
This does not close HF01/HF04, HB rows or Arc01. No source repair or sixth
refinement occurred. The verbatim independent report below has SHA-256
`9e9a36aabccd60023542868b0c406917b30e5f792f16f0231471236a360e99ef`.

# Independent final workspace and package reproduction

Status: independently reproduced exact HF-03 gates for the frozen 2026-12-16 composed candidate. This is a CRC disposition of the HF-03 evidence, not an HF-01/HF-04/HB/Arc01 close and not a source repair, runtime acceptance, or combined-server claim.

## Intake, identity, and method

I read the exact composition issue at planning commit `510d8dc16c04bd0d34b883842633f9d7c03f290f`, the consumer-input clarification `f424bafca9a890c6771da2649ce4d01102e75444`, current S02 ledger/slice plan, and Arc01 scope decision `ca111dcf970d7f513dc2b91471b56dabed1a7587`. The scope says one real same-origin server per isolated specimen; full build/dist does not prove an unexecuted combined router. The B/D descriptor (`./server-stageb.js`) is the selected fixture descriptor; other server modules remain separate entrypoints.

I used a new empty CRC-owned root, `/private/tmp/lykn-p09-v4-s02-crc-final-replay.20261216`. Before copying, the original B/D 99-entry freeze manifest verified 99/99 at its own frozen root and the C06 manifest verified 61/61 at its own frozen root. I copied only the 29 source/config/lock inputs listed in the final packet, with no prior `target` or cache. Fresh fixture and library source directories and `project.json` compare byte-for-byte with the final assembled source inputs. The copy is 25 `.lykn` programs (21 B/D + 4 C06) and four configuration/lock inputs. The source/config choice and consumer inputs are explicitly retained in `records/`.

The independently source-built Lykn 0.6.0 binary is `/private/tmp/lykn-p09-v4-s02-crc.20261216/target/lykn/compiler-c12e0da/debug/lykn`, SHA-256 `c96002eb61adcb5aa70a0760a0d9c4895a2df924fdbe4c9265e6672b8301425f`. Its prior CRC provenance record establishes the exact `c12e0da7373079be16b7f06a6cf45687a486242c` source archive and locked offline build; this review does not assert binary reproducibility. Pinned Deno 2.9.6 SHA-256 is `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`. The copied esbuild 0.25.5 executable reports `0.25.5` and hashes `58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`. Deno operations used an owned external DENO_DIR and explicit external lock `records/deno.lock` (SHA-256 `ff846e102d1e9367b3f92274981d5535aa770aaca11a9b2bd48fb181db5f8eb8`); no install, network resolution, npm, Python, handwritten JS/TS, mock, helper program, shell loop, or generated source edit was used.

## Full workspace generation

From the fresh source workspace I directly ran:

- `lykn fmt --check fixture/*.lykn lib/htmx/*.lykn` — exit 0.
- `lykn check fixture/*.lykn lib/htmx/*.lykn` — exit 0 for all 25 inputs.
- `lykn lint .` — exit 0, no findings.
- `lykn build` — exit 0 for both workspace members.
- `lykn dist` — exit 0 for both workspace members.

Each command used the independent binary; build/dist used the external DENO_DIR. Exact stdout, stderr and exit files for each run are retained at `records/full-{fmt,check,lint,build,dist}.{stdout,stderr,exit}`. No stderr warnings were present for fmt/check/lint; build/dist retained their package-completion output. The full generated denominator is 29 build files plus 57 dist files, including hidden stamps. The all-workspace manifest covers 115 files: 29 inputs + 29 build + 57 dist. Its SHA-256 is recorded in `records/source-workspace-manifest.sha256`; all 115 entries verify against the accompanying manifest-check output. Build output compares byte-for-byte with the exact assembled candidate. Dist differs only at the two generated `.build-stamp` files; I left those values intact. No prior outputs or stamps were restored.

## Fresh good consumer and broken control

The original V4 `none.lykn`, `root.lykn`, `root-sse.lykn`, and good `deno.json` were copied unchanged (their expected hashes are in `records/consumer-inputs.sha256`). I staged the newly generated `htmx-feasibility` dist into the consumer for every mode. The pinned real compiler compiled all three consumer programs from that consumer cwd; each compile exited 0. For every mode, actual pinned Deno `info --json`, `run`, and direct `bundle --platform browser --format iife --sourcemap external` exited 0 with the consumer config, external lock, owned cache, `--no-remote`, and `--no-npm`.

The actual resolver graphs contain 1 / 3 / 4 total modules for none / root / root+SSE, with package-subtree counts 0 / 2 / 3. The actual runtime outputs are `consumer:none`, `htmx-feasibility-root:real-sibling-helper`, and the root marker plus `htmx-feasibility-sse:real-sibling-helper`. I inspected each complete generated IIFE body: 72 bytes (none), 266 bytes (root), and 400 bytes (root+SSE), with separate source maps. The bodies include the expected reachable helper and export modules. Raw command triplets, compiled programs, bundles, and map files are retained in the new consumer tree/records.

I independently rebuilt and staged the exact original broken sibling source/config, compiled the unchanged real `main.lykn`, and ran Deno info, runtime, and browser IIFE. Build, dist and compile exited 0. `info --json` exited 0 with a concrete `missing.js` error node. Runtime and IIFE exited 1 on the actual missing module. This is the real broken-wiring control and preserves the phase distinction; it is not a fake package or second resolver.

## Declarations, package contents, and local ESM checks

The freshly staged package has Deno exports `.` and `./sse`, but generated npm `package.json` exports only `.`. Its three declarations are one-line `export *` stubs. All three declaration hashes exactly match the previously reviewed CRC package. I copied the original CRC-owned `checkjs.deno.json` and surface-Lykn `bad-call.lykn` as the explicitly permitted declaration discriminator. With the same package/workspace mapping and `compilerOptions.checkJs: true`, actual Deno checks of freshly compiled root and root+SSE consumers exited 0. The bad-call consumer compiled with Lykn, then real Deno exited 1 with TS2349: imported root marker is a `String` and has no call signatures. This proves only narrow inferred string typing; it does not prove useful htmx API types or typed SSE event declarations.

No README, LICENSE, or NOTICE file exists in the staged marker package. Upstream license/readme inputs remain external and unmodified; no legal or publication conclusion follows. The missing npm SSE subpath, richer declarations, typed SSE events, and notice distribution remain explicit delivery/Arc05-owned gaps, not silently credited as complete by this narrow package feasibility result.

Pinned Deno `check` on the 19 supported generated module roots (three marker modules plus 16 supported fixture modules) exited 0. A separate direct check of the four browser-root ESM entrypoints exited 1 with TS2307 for `file:///upstream/htmx.esm.js` and `file:///assets/htmx.esm.js`. An additional exploratory 21-root check adding the two delivery ESM bridge modules also exited 1 on the browser-origin `/upstream/htmx.esm.js` import. These are local Deno resolution diagnostics for browser route URLs; no mirror, shimming, or generated edit was used, and they do not imply browser graph failure. The separately retained actual browser ESM observation remains separately bounded.

## Native byte applicability and open rows

The rebuilt source/build bytes are exact; this is applicability, not behavioral inference. The accepted candidate03 HF-02 `native-interop.lykn`, `server.lykn`, and generated `native-interop.js`/`server.js` compare byte-for-byte with the accepted source/output. The HF-01 A request/activation server-stageb, observer, classic and ESM source/build modules match their original frozen candidate01 bytes. All four C06 source/build stream modules match C06. D06 is byte-identical to the final B/D freeze. The full generated build tree is also byte-identical to the assembled candidate, establishing exact receipt-to-module applicability without combining server entrypoints.

- **HF-03:** independently reproduced against this exact composed candidate. The real source member builds and stages; fresh root/SSE-shaped consumers resolve the real sibling helper; the actual broken-sibling consumer fails at its real resolver/runtime/bundle phase. The locked compiler identity is independently established. This is a CRC “reproduced/done” disposition for HF-03's stated technical gate; it does not close the S02 ledger or a larger HF/HB/Arc row automatically.
- **HF-01:** remains open. A request/activation receipts are bounded positives. B has no native run and the unchanged emitted `serve-file` Promise guard prevents its asset path from serving. C06's single persistent click produced two initial null-cursor GETs and invalid cursor progression; no Drain/ESM completion is inherited. The finite-only C result is separate.
- **HF-02:** remains accepted only for exact candidate03's four bounded specimens; byte applicability is confirmed. This replay did not rerun native behavior or expand the accepted claim.
- **HF-04:** remains open. The fresh graph/runtime/IIFE and broken-control facts are reproduced, and D06 native observations apply to unchanged source. The source-level terminal ErrorEvent predicate gap remains in the independent guard; the actual D06 runs happened to satisfy the operator's strict per-run error scans, but those outcomes do not supply the missing source predicate. C/B gaps, cold-import limits, package-form/declaration/notice limits, and browser-route Deno diagnostics remain explicit. No stalled-body timeout runtime proof was performed.
- **HB01–HB03 / Arc01:** this package replay does not close them. There is no combined router execution. A separate Arc CRC owns the actual receipt discriminator and composition/open-handoff disposition.

The exact mapping of independent generated modules to routes and retained native receipts is in the unchanged author mapping `records/native-applicability-map.md` (author packet SHA-256 `e0b941101954cbb856b43369394e7e9f187a015d470851f537652d7ab5451bf1`). The relevant native receipt hashes are HF-02 `cf86cb6b93246625e8caced5b8180ea93def922ce98d42269f65d524e816a650`, A classic `84f635a06382a221daba96777247d7e44ebea1c0cf93eb40c9349021d8fb0c2f`, A ESM `152053a3ce36357419cd776564c741b28963873492b8acf6ff622e1fb7d93fe3`, C06 failed persistent `6365c96a59535df67e8494ed056a6c77b70acce258514a326d1dc4a789f3567a`, and D06 aggregate `1f6e7b79f14dd8547227cdda9741878b207146bcb87fe329c2f2361b6f78ab8e`. Their exact bounded limits remain in the independent/native records; no new server or browser was started.

## Recordkeeping qualifications

All actual command outputs/exits are retained in `records/`; complete source and consumer inventories/manifests are in the same directory. The source manifest SHA-256 is `95d4de3ddff4aa5eccd25fc7e47832ba1d700d2ef6b3870d5f0badfa5a43c85a`; the consumer/source-broken output manifest SHA-256 is `2dbbbbc9e340a66906b98465d18473d812279ddb242e6306db9de2a0d39d1473`. I attempted one first consumer compile with an incorrect relative log-redirection path; Bash rejected the redirections before the compiler ran. The corrected direct compile then exited 0 and is the retained acceptance invocation; the path error did not change source or output. I also retained an exploratory broad Deno check that added browser ESM bridges and failed on their browser URL; it is not counted as the 19-root supported-module check.

## V4 iteration07 final acceptance

2026-12-16. Independent reviewer `/root/htmx_v4_cdc/v4_iteration07_crc`,
explicit GPT-6 Luna/high, separate from both CCs, accepted all four bounded HF
rows. Source/runtime/generation/correction reports are retained under
[iteration07 independent records](artifacts/v4-feasibility/iteration07/independent/records/).
The exact final128-file candidate is identified by manifest
fa9c36adade61e8b12bd3dd04a818b7735d20cb06b026ce1a056d929b210a0f5.
Prior evidence is retained only where the reviewer established byte/dependency
applicability; unrun parity and downstream gates remain owned. Original v2 and
failed iteration records above remain unchanged. The authoritative row and
close-review records follow verbatim; their original hashes identify the
standalone artifacts, not this appended record.

# Iteration07 CRC — disposition and record corrections

Date: 2026-12-16. This is a distinct addendum to the immutable CRC records. It does not alter a candidate, a prior receipt, or `final-union-generation-review.md` (SHA-256 `465403a0ae557f2e4d2c0e06e5216cd996c506c920ed6cb51395351a4cc8119d`).

## Corrections to prior CRC wording

1. `bd-source-readiness.md` (SHA-256 `52f80fedbf2ed34ed891f5e43a7476c6d314cde4ed031f3ecc947843db4664a7`) is strictly the B/D source-readiness report. It contains no B classic runtime reconciliation. The distinct B classic primary receipt is `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf01-iteration07-b-classic-iab-receipt.md`, SHA-256 `1658db8f7db718b5a37b5f4e04e9c7aa5390c867de0c476ac3d477bf3a9504e2`; its distinct raw direct receipt cutoff is `/private/tmp/lykn-p09-v4-s02-cdc-runs.iteration07.20261216/b-classic/receipts-after-root-cutoff36.json`, SHA-256 `80791eaf2f30cf359202c2d716586d698530129e8775bf2120a9065be0a13dd1`. CRC independently verified both hashes and reviewed the records. They show the A request held at cutoff 13 before the single B action, native A abort/no response and B 200 completion, followed by one History link, Open two, Open one, Back and Forward with separate actual restore headers. The late A row is only a server response attempt, not client delivery. The selector timeout after Open two is disclosed in the primary receipt; the action and its receipt had already completed and were not repeated.
2. The first CRC tool calls returned a merged output field, so their stdout/stderr distinction was not recorded. A later correctly scoped invocation in my scratch captured stdout/stderr/exit separately: build exit 0, stdout empty, stderr contained its two package-completion lines; dist exit 0, stdout empty, stderr contained its two package-completion lines. Those captures are in `final-union/records/{build,dist}.{stdout,stderr,exit}`. The earlier claim that stderr was empty is withdrawn. This does not change either command's observed exit 0 or the generated byte comparison.

## Invocation incident, preserved without cleanup

A second `lykn dist` invocation was accidentally issued without an explicit `workdir` while trying to capture streams. Its full command was:

`wc -c /private/tmp/lykn-p09-v4-s02-iteration07-crc.20261216/final-union/records/build.stdout /private/tmp/lykn-p09-v4-s02-iteration07-crc.20261216/final-union/records/build.stderr && env DENO_DIR=/private/tmp/lykn-p09-v4-s02-iteration07-crc.20261216/final-union/deno-cache /private/tmp/lykn-p09-v4-s02-crc.20261216/target/lykn/compiler-c12e0da/debug/lykn dist > /private/tmp/lykn-p09-v4-s02-iteration07-crc.20261216/final-union/records/dist.stdout 2> /private/tmp/lykn-p09-v4-s02-iteration07-crc.20261216/final-union/records/dist.stderr; printf '%s\n' "$?" > /private/tmp/lykn-p09-v4-s02-iteration07-crc.20261216/final-union/records/dist.exit`

Because `workdir` was omitted, the `lykn dist` process used the environment's default cwd `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/lykn-11-source-module-imports/lang`; `DENO_DIR` was the CRC scratch path above. No `--lock` option was supplied. The wrapper completed in about 0.2 seconds and the captured underlying dist exit was 0. Its stderr named `@lykn/lang`, `@lykn/browser`, and `@lykn/testing`; stdout was empty. This is an out-of-scope generated-output side effect in the canonical checkout's ignored `target/lykn/dist/` area. I did not inspect, clean, restore, or otherwise touch that target, and did not change tracked/source files. The accidental stdout/stderr/exit were preserved as `final-union/records/accidental-canonical-cwd-dist.{stdout,stderr,exit}`. The earlier valid independent build and dist commands had both used the CRC scratch source workspace; after the mistake I recaptured only the valid scratch dist with explicit correct cwd. No more command was run outside the CRC scratch root.

## HF row disposition

| Row | Independent CRC disposition | Retention and boundary |
| --- | --- | --- |
| HF-01 | **Satisfied for the iteration07 bounded gate.** B classic and ESM each pass the race/history actions with actual held-A cutoff, A abort/B 200, ordinary history clicks and native Back/Forward. C classic and ESM each pass finite POST controls and persistent GET/cursor/event/UTF-8/targeted-close/drain/cleanup. Both actual C stalled-body routes record real deadline, cancellation settlement, unlock and cleanup diagnostics. | Preserve B and each C mode as separate fresh-server specimens. Preserve C protocol's actual HTTP 500 response and bounded read timeout; do not infer native EOF/disconnect. Preserve the B late-A server-attempt-only limit and the C no-browser-read-boundary limit. No reset or extra specimen is inferred.
| HF-02 | **Retain prior done status at exact candidate03 scope.** | No HF-02 input/dependency changed: exact native source and served modules remain byte-applicable. No native re-run or expansion is claimed.
| HF-03 | **Retain prior independently reproduced done status; iteration07 final-union build/dist independently reproduced.** | The exact marker library source/build remain byte-identical and staged dist differs only by generated stamp(s). Existing fresh good/broken consumer and narrow typing evidence remains attached to its original package/input scope; this pass did not rerun consumers or assert broader declarations/publication quality.
| HF-04 | **Satisfied for the iteration07 bounded delivery gate with the explicit external native type/order guard.** D's six raw cases have exact 0/1/1/2/0/1 actual Window errors, real early `ReferenceError` before core load, real new `Error` marker at the exact same-origin stimulus URL, clean success cases, and rejection of each unexpected-error variant while retaining the successful request result and cleanup. | The source waiter itself filters marker plus exact full URL, not `errorName`. That limitation stays documented and receives no source-enforcement credit. The immutable compiled Lykn stimulus actually throws a new `Error`; the root receipt and this CRC independently type-checked every raw native event and order. Explicit Arc05-owned package/API/declaration/notice gaps remain owned and are not called complete by this delivery pass.

HF-02/HF-03 retention follows exact-byte/dependency applicability, not adjacent source presence. The prior marker package consumer proof is not broadened. The previously accepted HB01 disposition remains static composition only; HB02/HB03 and Arc01 closure belong to the fresh Arc CRC. The authoritative one-service-per-specimen scope applies; this addendum does not invent a combined-router gate.

### Independent doer-close verification

# CRC review of proposed S02 v4 close

Date: 2026-12-16. Reviewed the proposed close at `/private/tmp/lykn-p09-v4-s02-close-proposal.20261216/proposed-v4-closing-addendum.md`; its SHA-256 is `1f87a7dcac91417cb9036a93ce24a5617c97371a725e6ca0784fa1d1cb33e838`. Reviewed against the four current HF ledger rows, the immutable CRC disposition `final-disposition-addendum.md` (SHA-256 `786e0d264918ff626175313da381830aff4802816eb6c7b3889ecf9c74f2cc4b`), and the separate source/runtime/provenance records.

## Disposition

**I independently accept the S02 v4 close at the bounded HF-01–HF-04 criteria stated in the proposal.** This is an independent review of the close proposal, not canonical transport. The final planning copy/append and canonical close remain pending root/Arc CRC action; no canonical file was edited here. The Arc CRC separately owns HB and Arc closure.

## Reconciliation

- The final union output manifest verifies at 128 entries with SHA-256 `fa9c36adade61e8b12bd3dd04a818b7735d20cb06b026ce1a056d929b210a0f5`; its complete inventory is 128 lines, SHA-256 `d55c70f2d85d3381cb517dfc0cf3c3d41e90583b004c0d3c9589668adf585930`; the 32-entry input manifest is SHA-256 `6ec78cab933a49299114d461d51d22eb207b561d2842061013fa23546e59bf47`. Independent fresh-union build/dist and changed-byte findings are documented in `final-union-generation-review.md`. Dist stamp variation and the accidental canonical-cwd dist invocation are explicitly corrected and preserved in the CRC incident records; neither changes the generated-code comparison or an HF criterion. Parent-reported branch status confirms no tracked source change. Prior target byte provenance remains unknown; no cleanup or restoration is claimed.
- I rechecked the primary browser receipt and direct raw JSON hashes for B classic/ESM, C classic/ESM, and D six-case. All ten hashes match the proposal and CRC source reports. The C protocol stdout and actual server JSON hashes also match. This review preserves fresh-process/per-specimen scope, no B late-response delivery inference, no browser read-boundary inference, and no native EOF/disconnect claim from C's bounded timeout.
- **HF-01:** accepted for the exact B/C iteration07 browser and protocol gates: race/history, separate finite and persistent paths, both C modes, and actual stalled-reader cleanup on both routes. Wire HTTP 500 and bounded read timeout remain reported as observed.
- **HF-02:** retain its accepted candidate03 status at exact source/dependency scope; no new native claim.
- **HF-03:** retain its independently reproduced original package/consumer status; the final-union generation is independently reproduced and marker code remains applicable. Original consumer counts/bodies remain historical original-package results and were not rerun.
- **HF-04:** accepted for the six D cases under the explicit raw-native class/order oracle. The source waiter limitation is disclosed and receives no source-enforcement credit; actual Window error classes, exact URLs, counts, order, rejection, and recovery result were independently reviewed.
- The proposal correctly retains HB01 at static-composition strength, leaves HB02/HB03 and Arc closure to the assigned Arc CRC, preserves the one-service-per-specimen scope, and does not create an unnecessary combined-router criterion. It keeps v2 close/history and iterations01–06 intact and does not authorize iteration08 or integration/publication.

I found no acceptance or provenance discrepancy requiring a correction to the proposal. The canonical transport step remains pending and must preserve the historical close and original evidence.
