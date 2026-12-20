# S05 iteration18 author return

Status: the authorized host-only correction is implemented, source gates pass,
and the exact timed host emission has been inspected. This is the author
candidate for independent CRC and root validation. It does not claim browser
execution or native acceptance.

## Source binding and ownership

- Prompt: `arc09-v4-core/slice05-triggered-activation/cc-prompt-iteration18.md`, planning commit `71b055d30d7b597ecfcb39c97a779668dfb9020d`.
- Source home: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`.
- Intake baseline: `c314f912df9847591bae2274f95727bbe48dbd3a`, tree `92c1b5f3ba82c95ae25409dac946d3253f3526bc`, clean before the authorized one-file change.
- Exact owned source path: `examples/htmx-v4-host/fixture/trigger-timed-host.lykn`.
- Final source SHA256: `795ba89271abf3ded66361b33d384d97d6525b31be1be0676b41dc1e3439cebd`.
- Final normal compiler output SHA256: `examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-host.js` = `ab29763103df9c40b523b08afa969521be2db73a5d54c3985c2fc544efb4f92c` (1408 lines).
- One earlier inspection mistakenly hashed/read the ordinary `trigger-host.js` (SHA `c110a0d01c343800c15cbdae3a59165ad6ad3d3c535ae04e52ceb30a66ba3693`). That ordinary output is unrelated to iteration18 and is explicitly excluded from this return. The full contiguous review below covers the actual `trigger-timed-host.js`.
- No other source or generated path was changed. No backend or protocol rerun was performed.

## Required source and lifecycle readback

The prompt, slice plan, ledger, approved proposal, proposal CRC, timed-load
contract, and stopped iteration17 handoff were read at the required extent.
The assigned source guidance and relevant native/cell/identity,
async/ordering/failure, and lexical/native-receiver guide sections were read.
The owned host, prelude, applicable HTML, candidate runtime request/config,
cleanup/process, and pinned upstream request/process/cleanup source ranges were
read.

Both candidate and pinned upstream create the request controller and native
signal before config. The observed request phase sequence is config,
before:request, before:response, after:request, finally:request. The same
actual ctx/request is retained while body/form fields are prepared in place.
The host saves the first exact submit-S config tuple and compares each later
phase against that same ctx, request, source, Event, and signal. It requires a
native `AbortSignal` and `aborted === false` at each phase and at both paired
quiet boundaries. The input-R request remains distinct.

Forced processing is synchronous. For the retained powered form and hx-on-only
statement, the host retains real connected node refs before the operation. The
expected captured order is form before/after cleanup, statement before/after
cleanup, statement before:on:init, then form before:init. after:cleanup still
sees the old own raw object while the powered marker has been removed. At the
actual init hooks, `_htmx` is absent, the value is native `undefined`, and the
powered marker is absent. After `process(owner, true)` returns, the same form
and statement nodes have distinct new raw objects and powered markers. The
structural owner is recorded separately and is not required to be powered.

Pending-cleanup saves parent/form/statement node refs and arm times while the
nodes are connected. A passive direct listener is attached to the retained
statement before its non-bubbling statement stimulus and held advance. It
keeps actual diagnostic/Event refs privately and emits scalar trace fields.
After the actual swap, the retained statement must be detached with zero direct
late diagnostics; the document diagnostic map must also have zero entries.
Document lookup is used only to establish absence, never to reconstruct the
retained nodes.

## Materialized 14-row map

The app vector remains `3,2,2,2,2,1,1,2,3,4,2,2,1,2` (29 normal apps per
mode). The correction changes only the observer details in cross-default,
cross-replace, pending-force, and pending-cleanup.

| Row | Actual event/source and wire order | Apps |
|---|---|---:|
| delay-reset | request-C, changed-D-first, changed-E; POST `form#tt-form` C then `form#tt-changed-form` D/E | 3 |
| throttle-tail | request-A then request-C; POST `form#tt-form` A/C | 2 |
| throttle-submit | input-A then submit-S; POST `form#tt-form` A/S | 2 |
| cross-default | submit-S then input-R; POST submit S then input R; S phases and two live-signal quiet witnesses | 2 |
| cross-replace | submit-S then input-R; POST submit S then input R with `this:replace`; same S signal proof | 2 |
| cross-filter | input-A; POST `form#tt-form` A | 1 |
| hx-on-independent | request-A plus same-form keyup-K and six distinct modifier guest Events; POST A | 1 |
| every-preserves-delay | directly observed product every Event then input-A; POST every then input | 2 |
| poll-adjacent-direct | same poller every poll1, poll2, restarted; GET every | 3 |
| poll-spaced-force | poll1, poll2, click, restarted from the same poller; GET every, click, every | 4 |
| poll-swap | held poll1, then replacement-click; GET poller then replacement button | 2 |
| startup-load | distinct actual immediate/delayed load request Events plus separate guest load diagnostic | 2 |
| pending-force | old request-A is negative; same retained form/statement force generation, then new-request-P and new-guest-P | 1 |
| pending-cleanup | held cleanup-held-click, retained parent/form/statement cleanup and detached statement negative, then cleanup-replacement-click | 2 |

## Implemented host correction

- Cross rows record the first submit-S ctx/request/source/Event/signal once in a
  private Map keyed by ctx. Five ordered phase observations and S/final quiet
  checks compare against that original tuple. Serialized trace values are
  scalars only.
- Force observation is enabled only around the real synchronous force call.
  A private ordered vector retains original node/raw refs; the trace exposes
  event sequence, target IDs, own-property booleans, raw type, powered marker,
  and timestamps. Per-node cleanup/init records remain separate and are
  checked against cutoffs and expected refs.
- Cleanup-pair verification uses saved node objects instead of a post-removal
  ID lookup. It checks exact before/after targets, old raw identity, powered
  removal, and each actual arm-relative timestamp. The after-cleanup old raw
  remains present; absence is asserted only at reinit.
- Pending-cleanup uses a direct, passive retained-node observer for its
  non-bubbling statement event. Direct and document diagnostic counts remain
  separate and must both be zero after detachment.

## Actual gates and raw evidence

Compiler: assigned `target/release/lykn`, SHA256
`ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.
Deno: `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno`, SHA256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
Pinned PATH was
`/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin`.
Owned Deno cache was
`/private/tmp/lykn-p09-s05-timed-cc18/deno-cache`.

- Focused Lykn check on `examples/htmx-v4-host/fixture/trigger-timed-host.lykn`:
  exit 0; `gates/check-final-04.stdout` and `.stderr`.
- Focused Lykn lint on `fixture/trigger-timed-host.lykn`: exit 0, no findings;
  `gates/lint-final-04.stdout` and `.stderr`.
- Normal `lykn build` from the example directory: exit 0, output says
  `@lykn/htmx-v4-host built in target/lykn/build/htmx-v4-host/`;
  `gates/build-04.stdout` and `.stderr`.
- Fresh pinned Deno check of actual timed server, protocol, prelude, host and
  unchanged controls-reader: exit 0. Exact argv:
  `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno check target/lykn/build/htmx-v4-host/trigger-timed-server.js target/lykn/build/htmx-v4-host/trigger-timed-protocol.js target/lykn/build/htmx-v4-host/trigger-timed-prelude.js target/lykn/build/htmx-v4-host/trigger-timed-host.js target/lykn/build/htmx-v4-host/controls-reader.js`.
  Cwd was the assigned `examples/htmx-v4-host`. Raw files:
  `gates/deno-check-timed-final.stdout` and `.stderr`.
- Fresh pinned Deno lint of the actual seven timed modules (server, protocol,
  prelude, host, upstream ESM entry, candidate ESM entry, classic entry): exit
  0, `Checked 7 files`. Exact argv:
  `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno lint target/lykn/build/htmx-v4-host/trigger-timed-server.js target/lykn/build/htmx-v4-host/trigger-timed-protocol.js target/lykn/build/htmx-v4-host/trigger-timed-prelude.js target/lykn/build/htmx-v4-host/trigger-timed-host.js target/lykn/build/htmx-v4-host/trigger-timed-upstream-esm-entry.js target/lykn/build/htmx-v4-host/trigger-timed-candidate-esm-entry.js target/lykn/build/htmx-v4-host/trigger-timed-classic-entry.js`.
  Cwd was the assigned `examples/htmx-v4-host`. Raw files are
  `gates/deno-lint-timed-final.stdout` and `.stderr`.
- `git diff --check -- examples/htmx-v4-host/fixture/trigger-timed-host.lykn`
  exited 0.

Raw files are under `/private/tmp/lykn-p09-s05-timed-cc18/gates/`. Earlier
intermediate parser/build/check/lint attempts remain retained there with their
original names and are not substituted for the final04/fresh-timed gates.
There was one mistaken read/hash of the ordinary host output, corrected by
inspecting the actual timed host in contiguous ranges 1–190, 190–390,
390–610, 610–830, 830–1045, 1045–1255, and 1255–1410. No generated file was
edited. The timed host export, all helpers, case branches, terminal return,
and listener registrations are present in normal output.

Unchanged applicability inputs rehashed at return: timed prelude source
`4894f6f37a1cb175f323876346b16ccf1865fa8a3f3fc786bdc7f7f4af9a1008`, normal
output `86431cbb075718c9c804919c0f5128c37c958387a08623a7770b145b315f4d51`;
server source/output `80c6c193a7e3681b22ac297a5a7fde90f88cc9b976ea0e02ae16837675bc5ab7` /
`78c5acb8703c7ff1f8f36d7fe19b43abde282b36a225d03ac7558cfa83e16487`;
protocol source/output `4c017c4fecd4f3e5422a46be38bf576119471f9c7c7abe128c96535edb0c58d9` /
`c495689cb97820f96603b99bd954d2cc940c4c4b55a70b6cc2ef82b863528aed`;
HTML `e9a79d595da2de789989ed04660386be1d804a6d7d53f323e0f5eda7a8d8d566`;
reader source/output `d892ed7f0d7e96a59b103a5346f9b407605f5486fc7458ae66d08b3e64370cf6` /
`ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554`.
The accepted exact-HTML backend protocol was not replayed because these inputs
are byte-identical. Browser modes, server, package, full suite, and native IAB
were not run by this author.

## Frozen source return

- Commit: `256e3599672d53e5084a5dfca39818e5f193ebc4`.
- Parent: `c314f912df9847591bae2274f95727bbe48dbd3a`.
- Resulting tree: `a2b4482888df9a32945ddbe9b8a3d4d91166311e`.
- Commit scope: exactly `examples/htmx-v4-host/fixture/trigger-timed-host.lykn`.
- `git status --short` after commit was empty. The two required adjacent
  trailers are present in the commit message.
- The committed source and normal timed emission rehash to the source/output
  SHA256 values recorded above. No server, browser, package or full-suite gate
  was run by this author.
