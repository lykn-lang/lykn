# S05 iteration19 CC author return (candidate, pending CRC binding)

## Authority and exact paths

- Planning: `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch
  `planning`, HEAD `87b78498c53f16036d534313ab1c022678dca1e9`.
- Prompt: `arc09-v4-core/slice05-triggered-activation/cc-prompt-iteration19.md`,
  SHA-256 `2c45f2f43ea24e6211a9d3059b9de24b29b0974b44169f71fb0548df3be91a70`.
- Assigned source worktree:
  `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`,
  branch `codex/project09-arc09-core`, baseline HEAD
  `256e3599672d53e5084a5dfca39818e5f193ebc4`, baseline tree
  `a2b4482888df9a32945ddbe9b8a3d4d91166311e`.
- Only changed path:
  `examples/htmx-v4-host/fixture/trigger-timed-host.lykn`.
  Current source SHA-256 `d2c23adbe07fb12a1cfabbbe43293d0cb62d944c9c85ff0fdab701dbcf9febf3`.
  No commit has been made yet; exact-byte independent review is pending.
- Actual normal output:
  `examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-host.js`,
  SHA-256 `5b82c4b84668aec22d5ffcc0c7b42189a552dbc2475c74a40e50866618c59048`,
  1606 lines. This is the timed host output, not ordinary `trigger-host.js`.
- `git status --short --branch` showed only the authorized host file modified.
  `git diff --check -- examples/htmx-v4-host/fixture/trigger-timed-host.lykn`
  exited 0. No other tracked file changed.

## Input identity

Hashes were captured after the final normal build. These source and output
inputs stayed unchanged through the final Deno check/lint:

| Input | SHA-256 |
| --- | --- |
| timed prelude Lykn | `4894f6f37a1cb175f323876346b16ccf1865fa8a3f3fc786bdc7f7f4af9a1008` |
| timed server Lykn | `80c6c193a7e3681b22ac297a5a7fde90f88cc9b976ea0e02ae16837675bc5ab7` |
| timed protocol Lykn | `4c017c4fecd4f3e5422a46be38bf576119471f9c7c7abe128c96535edb0c58d9` |
| timed HTML | `e9a79d595da2de789989ed04660386be1d804a6d7d53f323e0f5eda7a8d8d566` |
| controls reader Lykn | `d892ed7f0d7e96a59b103a5346f9b407605f5486fc7458ae66d08b3e64370cf6` |
| upstream ESM entry Lykn | `d744d74d75981710777687799e1d66cbe4563fc9f6f5662312c3d49d2cfb751d` |
| candidate ESM entry Lykn | `bf099e9454c8c317e3eb438a0a8f64c66a5c56155815d84a6824f83adab55af4` |
| classic entry Lykn | `083cacb16c213d34f269f926bc39976183cff580afdf15096e6323c8bcf783ec` |
| timed prelude JS | `86431cbb075718c9c804919f0c5128c37c958387a08623a7770b145b315f4d51` |
| timed server JS | `78c5acb8703c7ff1f8f36d7fe19b43abde282b36a225d03ac7558cfa83e16487` |
| timed protocol JS | `c495689cb97820f96603b99bd954d2cc940c4c4b55a70b6cc2ef82b863528aed` |
| controls reader JS | `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554` |
| upstream ESM entry JS | `486c4b0934ab96d972b55a9ac007bde2e23f7203ca00f1529f3f07bbd1665de5` |
| candidate ESM entry JS | `7f4b9389e74f2ede5793365ceaa355e7dbd7af446fa055c6d8b1a1bfd7574b3f` |
| classic entry JS | `9e5c0f217741fc434a8f49d2b84a810d19c20dc843b491f618f4f27974939451` |

Pinned compiler is `target/release/lykn`, SHA-256
`ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.
Pinned Deno is `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno`,
SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
PATH was
`/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin`.
DENO_DIR was `/private/tmp/lykn-p09-s05-timed-cc19/deno-cache`.

## Actual gates

Raw stdout, stderr and numeric exit files are retained in
`/private/tmp/lykn-p09-s05-timed-cc19/gates/`. Earlier successful focused
source checks/lints are retained as `check-01` through `check-04` and
`lint-01` through `lint-04`; no CC19 gate returned nonzero. The final affected
source and emitted-byte receipts are:

| Gate | Actual argv | CWD | Exit |
| --- | --- | --- | --- |
| source check 05 | `target/release/lykn check examples/htmx-v4-host/fixture/trigger-timed-host.lykn` | assigned source root | 0, `61 top-level expressions` |
| source lint 05 | `target/release/lykn lint examples/htmx-v4-host/fixture/trigger-timed-host.lykn` | assigned source root | 0, no lint findings |
| normal build 04 | `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn build` | assigned `examples/htmx-v4-host` | 0 |
| Deno check 04 | `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno check target/lykn/build/htmx-v4-host/trigger-timed-server.js target/lykn/build/htmx-v4-host/trigger-timed-protocol.js target/lykn/build/htmx-v4-host/trigger-timed-prelude.js target/lykn/build/htmx-v4-host/trigger-timed-host.js target/lykn/build/htmx-v4-host/controls-reader.js` | assigned `examples/htmx-v4-host` | 0 |
| Deno lint 04 | `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno lint target/lykn/build/htmx-v4-host/trigger-timed-server.js target/lykn/build/htmx-v4-host/trigger-timed-protocol.js target/lykn/build/htmx-v4-host/trigger-timed-prelude.js target/lykn/build/htmx-v4-host/trigger-timed-host.js target/lykn/build/htmx-v4-host/trigger-timed-upstream-esm-entry.js target/lykn/build/htmx-v4-host/trigger-timed-candidate-esm-entry.js target/lykn/build/htmx-v4-host/trigger-timed-classic-entry.js` | assigned `examples/htmx-v4-host` | 0, `Checked 7 files` |

The first 79e3/251582 candidate was superseded by additional await guards.
No output or gate from that earlier pair is claimed for current bytes. The
latest commands above bind the current d2c2/5b82 pair. No browser, server,
backend protocol, full suite, or native matrix was run by CC.

## Source and emission readback

At `activate-timed` entry, the selected template is appended and its actual
connected `tt-result`, `tt-outside`, `tt-root`, stage and optional `tt-region`
are checked before host awaits. The exact result/outside/region references are
stored in prestate and private host state. The initial baseline records stage
containment, initial text, no prior swap, initially disabled Start, and root
powered/raw state. `record` renders the unread record slice into one DOM write,
preserving the prelude's existing scalar records without re-pushing them.

The internal extension API reference is retained once in private state,
separately from selected public `htmx`. The callable internal
`parseTriggerSpecs`/`onTrigger`, public `process`/`trigger`, distinct identity
and exactly one init record are checked at readiness and in the common
finalizer. No API object or DOM reference is serialized.

The final emitted module keeps the existing 14 programs and 29 normal app
requests. Source/event map and finalizer counts are:

| Row | Apps and ordered tags | Source/event proof |
| --- | --- | --- |
| delay-reset | 3: C, D, E | form/input C; changed-form/input D then E; exact original C/D/E event refs and same passive GET due bracket |
| throttle-tail | 2: A, C | form/input A and C original events |
| throttle-submit | 2: A, S | form/input and actual submit event |
| cross-default | 2: S, R | form submit and input; original submit ctx/request/source/Event/signal across five phases and quiet cutoffs |
| cross-replace | 2: S, R | same five-phase native signal identity and R sequence |
| cross-filter | 1: A | filtered submit has a paired zero quiet before A |
| hx-on-independent | 1: A | form/input plus keyup diagnostic on actual `tt-form`, six guest modifier witnesses |
| every-preserves-delay | 2: every, input | direct every-event identity/order plus actual input |
| poll-adjacent-direct | 3: poll1, poll2, restarted | three direct every Events and retired/force-reprocessed poller phases |
| poll-spaced-force | 4: poll1, poll2, click, restarted | direct every/click identities across removed trigger and forced reprocess |
| poll-swap | 2: poll1, replacement | held ordinal 0, exact `release-poll`, swap and replacement click |
| startup-load | 2: immediate, delayed | distinct native load Events and the separate guest load Event |
| pending-force | 1: P | retained original form input P; old/new raw and marker generation proof |
| pending-cleanup | 2: cleanup-held, replacement | held ordinal 0, exact `release-cleanup`, detached original nodes then replacement click |

Common finalizer checks scoped/global attempts and arrivals, slots and tags,
exact config and source Event maps, all five lifecycle phase counts and
original context/request/Event/raw identity, response/swap targets and stable
outside node, guest/statement identities, extension API references, zero
Window errors/unhandled rejections, no held ordinal/waiter/timer, and final DOM.
The two cross rows additionally retain one actual native AbortSignal through
the ordered phases and quiet cutoffs. Pending-force observes cleanup while old
raw is still present, `undefined` own-property absence at the correct init
hooks, and the same retained nodes with distinct new raw objects afterward.
Pending-cleanup captures parent/form/statement before removal and has a direct
observer on the retained detached statement.

`run-delay-reset` records A/C dispatch bounds, probe start, and the actual
validated return time from the existing passive GET before asserting the
zero-arrival bracket: A dispatch-end +1025 ms lower bound and C dispatch-start
+975 ms upper bound. Existing A/B/C and D=1000, P=150, Q=2200, 25 ms tolerance
and wait sequence remain unchanged.

All normal row continuations now check local failure immediately after
existing awaited pauses/app-settled/quiet/retirement/held actions before their
next normal effect. `read-view` checks local and returned authoritative
`failed`/`retired` values; finalization rechecks after its awaited view and
before `case-passed`. Failure closes and consumes Release, disables controls,
neutralizes only startup's owned load guest before real force processing, and
uses the existing failure-retirement request.

## Pending exact-byte disposition

The final baseline assertion now verifies Start is absent in startup-load and
present, connected, and disabled in the other 13 cases. Release is present,
connected, hidden, and disabled only in poll-swap and pending-cleanup, and is
absent in the other cases. The emitted assertion was inspected. CRC must still
confirm this exact source/output pair before commit or freeze.

No Python or substitute script was run. No browser, fixture server, or protocol
was launched. No package, docs, configuration, lock, generated source, or
product code was edited.
