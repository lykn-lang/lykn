# S05 iteration17 author receipt

Status: initial authorized iteration17 candidate, source and focused build gates
complete. Independent review, immutable served-graph validation and browser
execution remain CDC/CRC/root work.

## Binding source and exact ownership

- Planning prompt: `arc09-v4-core/slice05-triggered-activation/cc-prompt-iteration17.md`, planning commit `62b2109806c79227b16f2935e19b49836b372f22`.
- Source: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`, baseline `3c1bd9c1d904c55d940bf955ea144652cb0ca9f4`, tree `83f9a25487ce310e93786177b9ed7dedb720539f`, initially clean.
- Sole source paths: `examples/htmx-v4-host/fixture/trigger-timed-prelude.lykn` and `examples/htmx-v4-host/fixture/trigger-timed-host.lykn`.
- Source line counts at intake: prelude176, host879. Preimage SHA256: prelude `6670671997bea80207051158fa442b93474a81c207701522e7f3bb459d857e17`; host `5f43a41b6a28eeac1045ce9057a0adaad4b20f72d1e8489bf276f650ddf916c1`.
- The existing normal emitted host SHA256 in the prior CRC is `1724fb0c4d09e8e2cd8f6980838391e22b4951f42667b1ff2cbd3891144e439f`. The intake source worktree did not contain `target/lykn/build/htmx-v4-host/trigger-timed-host.js`; emitted checks are pending the normal example build.

## Intake extent

Planning branch `planning`, home `/Users/oubiwann/lab/lykn/lang/.worktrees/planning/project09-htmx-port`:

- Read the full iteration17 prompt, current slice plan (lines1–801), ledger (1–274), proposal (1–104), contract (full file, including14-row case table and exact later response/DOM/wire rules), iteration16 CRC (full file), startup capture addendum (full file), entry-chain coverage addendum (full file), and stopped handoff (full file).
- Prompt, proposal and contract agree on exactly two source files, fourteen existing programs and twenty-nine normal app admissions per mode. The prompt is the issued authority and has no extra source/native action.

Assigned source home:

- Read repo `AGENTS.md` lines1–197 and `skills/lykn/SKILL.md` full file.
- Read `docs/philosophy.md` lines1–465 and `docs/guides/09-anti-patterns.md` lines1–1129.
- Read the relevant identity and mutation portions of `04-values-references.md` (IDs02–05,20,24), async settlement/timer portions of `07-async-concurrency.md` (IDs15–26,31–32), and function/closure/lexical scope portions of `06-functions-closures.md` (IDs01–02,06–08,11–14). Also read installed collaboration-framework, testing, work-verification and JavaScript/Deno skills.
- Read the complete two owned source files. Read the fourteen active HTML templates in `trigger-timed-index.html` lines1–183, the three entry files, server case-plan/app/view/advance portions, protocol wire-plan/request/held-stage portions, controls-reader’s 5-second/65536-byte reader, and current runtime’s trigger/cleanup/process paths. Read pinned upstream `src/htmx.js` lines734–865,934–961,1007–1024 at the prompt’s clean b3ad39a9 checkout. Exact upstream path and source digest are retained in the prompt.

One read command initially targeted source-relative paths while still in the
planning cwd and reported the expected missing path. The same source ranges
were then read from the explicit assigned source cwd. It changed nothing and
does not supply evidence. No Python or alternative scripting/helper language
was used.

## Fourteen-row source → original event → wire map

The rows below reconcile the approved proposal with the actual helpers in
`trigger-timed-host.lykn`, HTML source IDs and server `case-plan`/protocol
`wire-plan`. Existing method, body, HX source/target and response tags remain
unchanged. Cumulative normal accepted apps follow the binding vector.

| Row / helper | Exact accepted original request event reference(s) | Existing exact wire event/source and apps (cumulative) |
|---|---|---|
| delay-reset / `run-delay-reset`171 | `request-C`; `changed-D-first`; `changed-E`. Guest statement refs `guest-C`, `changed-D-first-guest`, `changed-E-guest` stay in the separate `tt-delay-statement` and `tt-changed-statement` diagnostic lanes. | POST input: `form#tt-form` value=C/tag C; `form#tt-changed-form` value=D/tag D; same form value=E/tag E.3 (3) |
| throttle-tail / `run-throttle-tail`206 | `request-A`, `request-C`; separate guest refs `guest-A`,`guest-C`. | POST input `form#tt-form`, value A/tag A then value C/tag C.2 (5) |
| throttle-submit / `run-throttle-submit`227 | `input-A`, then `submit-S`. | POST input and submit, `form#tt-form`, values A and S/tags A and S.2 (7) |
| cross-default / `run-cross`244 | actual `submit-S`, then `input-R`; A is canceled and has no context. | POST submit value S/tag S, then input value R/tag R.2 (9) |
| cross-replace / `run-cross`244 | actual `submit-S`, then `input-R`; A is canceled and has no context. | Same source/event/body vector as cross-default, with literal `this:replace`.2 (11) |
| cross-filter / `run-cross-filter`259 | `input-A`; false-filtered `filtered-submit` must have no context. | POST input `form#tt-form`, value A/tag A.1 (12) |
| hx-on-independent / `run-hx-on-independent`275 | `request-A`; same-form `keyup-K` and six guest probe original refs are kept separate. | POST input `form#tt-form`, value A/tag A.1 (13) |
| every-preserves-delay / `run-every-delay`291 | first a real product every Event directly observed on `tt-form`, then `input-A`; the two refs remain distinct. | POST event every value A/tag every, then input value A/tag input.2 (15) |
| poll-adjacent-direct / `run-poll-adjacent`308 | three distinct directly observed product every Events from the same original `div#tt-poller`, in accepted context order. | GET empty/every `div#tt-poller`: poll1, poll2, restarted.3 (18) |
| poll-spaced-force / `run-poll-spaced`333 | two direct original-poller every refs, actual `spaced-click`, then one direct new-generation every ref. | GET empty/every poll1,poll2; empty/click click; empty/every restarted.4 (22) |
| poll-swap / `run-poll-swap`398 + `continue-poll-swap`411 | one direct every ref from original poller, then actual `replacement-click`. | GET empty/every `div#tt-poller`→`div#tt-region` poll1; actual `button#tt-replacement` click→result replacement.2 (24) |
| startup-load / `run-startup-load`425 | exact ctx-keyed product-created `load` refs for `tt-load-immediate` and `tt-load-delayed`, distinct from each other and from the third `tt-load-statement` guest diagnostic. Capture target/currentTarget null at first config. | GET empty/load each source, tags immediate/delayed, arrival order unrestricted.2 (26) |
| pending-force / `run-pending-force`438 | only new accepted request is actual `new-request-P`; old request-A has no context. `new-guest-P` remains separate. | POST input `form#tt-form`, value P/tag P.1 (27) |
| pending-cleanup / `run-pending-cleanup-start`455 + `run-pending-cleanup-release`471 | actual `cleanup-held-click`, then actual `cleanup-replacement-click`; old form-A and nonbubbling statement-A are negative timed refs. | GET empty/click `button#tt-cleanup-swap`→region held cleanup-held; `button#tt-cleanup-replacement`→result replacement.2 (29) |

All actual contexts are created from the product’s config `sourceEvent` and
saved by actual ctx identity. Scripted references resolve only from their
specific `state:stimuli` labels. Every references resolve only through the
direct pre-core event listener’s per-source actual Event arrays; their accepted
indices must increase and remain distinct. Startup uses its two narrow config
snapshots, never a generic stimulus/every membership fallback. No Event objects
are serialized. Wire tags and literal bodies remain the server’s existing
source/ordinal plan, not tags inferred from output.

## Required correction execution plan

1. In `run-cross` add the real first `app-settled(state,1)` after S before the paired 1/1 Q2200 quiet baseline and before R. Keep S signal un-aborted and S/R ordering.
2. At first actual config, prelude snapshots the original sourceEvent object, `type`, `target === null`, and `currentTarget === null` for only the two startup request IDs. Host checks exact source/context cardinality, distinct refs, load type/null scalars and later same-event phase identity. Preserve separate load-guest event.
3. Replace broad captured-event-union checks with the finite row-local map above. Assert exact reference/source/type and phase order for named scripted contexts; exact direct-array refs/source/ordered distinctness for product every contexts; startup’s narrow rule. Check delayed and throttle statement diagnostic original refs separately.
4. Poll retirement helper pairs live view counts and raw per-source every/context counts over measured ≥750ms and ≥3P intervals. Adjacent: wait detached opportunity, reinsert same node, open gate without process, prove raw/config/apps unchanged, then force-process same node for restarted positive. Spaced: after same-node removal/force, reopen gate and prove the still-connected old generation quiet before default click/restoration; retain exact spaced filter and restored positive; finally compare raw ticks at retirement. Swap: await held response settlement/finally and actual region removal before comparing original-poller every count/config/apps quiet; then replacement click.
5. Add bounded host cleanup observers before Start. Keep Event and `_htmx` refs private in Maps; serialize only IDs, timestamps, phase, raw-present/same-object and `data-htmx-powered` booleans. Record before/after target/order and `after:init` on same actual nodes. In cleanup release, stamp before each form-A and statement-A dispatch separately, require every nested parent/form/statement before/after pair in order and completed before both actual timer dues. For force, require old raw in after-cleanup, then same-node `after:init` with a different new raw and restored marker after process returns, plus existing P positive. The unpowered `tt-force-owner` wrapper is only a structural owner; only actual powered form and statement need raw/power transitions.

Targeted branch consequences retained from input: `quiet-view` must still pair
authoritative views and exact global prefixes; event map and tick/effect/config
domains stay independent; operator-held ordinal0 flows remain one at a time;
no timer handle destruction is claimed. Backend/protocol inputs are unchanged,
so final-HTML protocol receipt `f5ea04af049c66d01a1b1a03acc62159977251c94990e13694ff469e16a4aea7`
can be considered only after checking exact retained input hashes. CDC performs
the fresh served graph. Native and package gates remain pending.

## Implemented correction and emitted review

- `run-cross` awaits the actual first application settlement before the paired
  1/1 Q2200 quiet view and before R.
- Prelude snapshots startup load sourceEvent type plus target/currentTarget
  null booleans at first config only. Host checks the two unique request
  contexts, distinct original Events and separation from the actual load guest
  Event.
- The finite map checks each accepted ctx against its row's actual named
  stimulus or direct every listener record. Guest statement diagnostics check
  the original C/D/E, throttle A/C, keyup K, six modifier probe, startup guest,
  pending-force P and pending-cleanup zero refs.
- Poll-adjacent keeps one node across detach/reinsert/force. Both detached and
  reinserted-without-process phases pair actual view counters with raw every
  and config counts over 750ms. Its config observer closes on poller config 2
  and config 3. Poll-spaced uses an 800ms gate-off calibration, then a 750ms
  old-generation quiet before click and a 750ms retirement quiet. Poll-swap
  waits for the held app, finally and swap records before old-poller quiet.
- The host keeps actual cleanup target/raw refs in private Maps/arrays and
  records only scalar IDs, timestamps and powered-marker booleans. Force checks
  old raw through after-cleanup, deletion at the real form/statement init
  boundaries, then fresh raw/powered state on those same nodes. The structural
  owner is not required to be powered. Cleanup-release stamps the parent/form
  before form input and the statement immediately before its own input, then
  checks exact ordered pairs against each target's actual timer-arm stamp.
- Normal output inspection found the expected sibling functions and calls for
  the event map, cleanup, both polling quiet helpers and all case dispatches.
  The emitted prelude has no import/export statement. The emitted host preserves
  native Map iteration/get calls, Event ref comparisons, actual awaited
  settlement paths, and the exact count-2/count-3 poller gate close.

## Actual gates and retained failures

Pinned compiler: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn`, SHA256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.
Pinned Deno: `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno`, SHA256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
Build and Deno PATH: `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin`.
Owned cache: `DENO_DIR=/private/tmp/lykn-p09-s05-timed-cc17/deno-cache`.
Raw direct stdout/stderr files are under `/private/tmp/lykn-p09-s05-timed-cc17/gates/`.

1. `lykn check examples/htmx-v4-host/fixture/trigger-timed-prelude.lykn examples/htmx-v4-host/fixture/trigger-timed-host.lykn`, cwd source root. Final exit 0. Earlier preserved attempts 01–05 exited 1 while fixing the actual parser topology: unterminated at814:1, unterminated at705:3, unexpected `)` at191:7, unterminated at706:3, and unterminated at702:1. Attempt06 is the final source check.
2. `lykn lint fixture/trigger-timed-prelude.lykn fixture/trigger-timed-host.lykn`, cwd `.../examples/htmx-v4-host`. Exit0, no findings on2 files.
3. Normal `lykn build`, same example cwd and owned cache/PATH. First direct attempt exit1 because the sandbox denied writing ignored `target/lykn/build/htmx-v4-host/trigger-timed-host.js` (`Operation not permitted`). The identical command with narrow escalation exited0 and printed `@lykn/htmx-v4-host built in target/lykn/build/htmx-v4-host/`. Both attempts remain in `build-01.*` and `build-02.*`.
4. Fresh local Deno check on actual emitted server, protocol, prelude, host and unchanged controls-reader exited0. Fresh Deno lint on the seven affected emitted server/protocol/prelude/host/upstream-entry/candidate-entry/classic-entry modules exited0 (`Checked 7 files`). Logs are `deno-check-01.*` and `deno-lint-01.*`.
5. `git diff --check` on the exact two authorized source paths exited0.

Final source SHA256: prelude `4894f6f37a1cb175f323876346b16ccf1865fa8a3f3fc786bdc7f7f4af9a1008`; host `928e66e44548ad215e63419cc61c23a647f05a91eb33c7d445c6a39b211f2124`.
Final normal emitted SHA256: prelude `86431cbb075718c9c804919c0f5128c37c958387a08623a7770b145b315f4d51`; host `44115462a88a692b4701403ce40762aa1ca90431e0bcb137eae5f2d87104263a`.
Only the two assigned source paths were committed. Commit `c314f912df9847591bae2274f95727bbe48dbd3a`, parent `3c1bd9c1d904c55d940bf955ea144652cb0ca9f4`, resulting tree `92c1b5f3ba82c95ae25409dac946d3253f3526bc`. `git status --short` was empty immediately after commit. Commit trailers are adjacent and both required names/emails are present. Backend/server/index/reader were not changed. No server or browser was run by this author.

## Post-commit emitted audit note

After committing, I briefly changed the return expression in
`examples/htmx-v4-host/fixture/trigger-timed-host.lykn` at
`timed-node-raw` (line144 in this committed file) from
`(if node node:_htmx null))` to
`(if node (?? node:_htmx null) null))`, then restored it immediately with a
direct patch to the exact committed expression. No gate was run during that
transient edit. `git status --short` is empty, HEAD remains
`c314f912df9847591bae2274f95727bbe48dbd3a`, and direct rehashes confirm both
source files and their normal emitted outputs still match the hashes above.
The emitted force-boundary audit raises a possible mismatch: a deleted
`_htmx` JavaScript property evaluates to `undefined`, while
`verifyForceReinitBoundary` compares the captured value with `null`. This was
reported to the coordinator after restoration. No source correction or gate
rerun is authorized under this iteration’s no-extra-correction instruction.

## Exact invocations and raw output inventory

Commands used the pinned binary and the cwd indicated below. For source check:

```text
cwd=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x
/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn check examples/htmx-v4-host/fixture/trigger-timed-prelude.lykn examples/htmx-v4-host/fixture/trigger-timed-host.lykn
```

Final source lint:

```text
cwd=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host
/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn lint fixture/trigger-timed-prelude.lykn fixture/trigger-timed-host.lykn
```

Normal example build (same cwd, PATH and DENO_DIR):

```text
/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn build
```

Fresh emitted checks (same example cwd, PATH and DENO_DIR):

```text
/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno check target/lykn/build/htmx-v4-host/trigger-timed-server.js target/lykn/build/htmx-v4-host/trigger-timed-protocol.js target/lykn/build/htmx-v4-host/trigger-timed-prelude.js target/lykn/build/htmx-v4-host/trigger-timed-host.js target/lykn/build/htmx-v4-host/controls-reader.js
/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno lint target/lykn/build/htmx-v4-host/trigger-timed-server.js target/lykn/build/htmx-v4-host/trigger-timed-protocol.js target/lykn/build/htmx-v4-host/trigger-timed-prelude.js target/lykn/build/htmx-v4-host/trigger-timed-host.js target/lykn/build/htmx-v4-host/trigger-timed-upstream-esm-entry.js target/lykn/build/htmx-v4-host/trigger-timed-candidate-esm-entry.js target/lykn/build/htmx-v4-host/trigger-timed-classic-entry.js
```

The fresh source commands' stdout/stderr pairs are `check-06.*` and
`lint-01.*`. Failed parser attempts01–05 are retained separately and described
above. Build attempts are `build-01.*` and `build-02.*`; attempt02 was the
identical narrow escalated normal build. Fresh emitted outputs are
`deno-check-01.*` and `deno-lint-01.*`. All raw files are under
`/private/tmp/lykn-p09-s05-timed-cc17/gates/`. No tool exit was reconstructed
from the absence or presence of an output file.
