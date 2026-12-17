# Arc09 Slice01 CRC intake and early oracle review

Date: 2026-12-17
Reviewer context: `/root/htmx_v4_cdc/v4_a09_s01_crc`
Directive: `/Users/oubiwann/lab/lykn/lang/.worktrees/planning/project09-htmx-port/arc09-v4-core/cdc-directive01.md`
Planning commit: `98efd797d457737ce36a84c8e76683083d3fa75c`

## Acknowledgement and source-cited contract readback

I acknowledge and accept the exact initial CDC directive above. My assigned role is independent Slice01 review and reproduction only: I do not author implementation or fixes, do not mutate the CC source worktree, do not write canonical planning, and do not operate a browser. I will review the exact returned candidate and preserve independent evidence in this scratch home.

The governing plan is `project09-htmx-port/arc09-v4-core/slice01-fetch-request-and-swap/slice-plan.md`, issued at planning commit `98efd797d457737ce36a84c8e76683083d3fa75c`. Its source candidate is the dedicated `codex/project09-arc09-core` worktree at initial `c1b83f6447b218b747432f16ab1e0fb44c5e91d0`. Slice01 replaces the source's existing v2 XHR route with native Fetch and a mutable v4 context/request, retaining the public default/named exports and cold ESM boundary. Its bounded capability includes basic verbs/action/method and forms, explicit inherited target/select semantics, phase-sensitive cancellation, real response-body lifecycle, default error response swap and 204 no-swap, selected innerHTML/none swapping with process/listener lifecycle, and staged ESM/classic consumer paths. It does not close full configuration, forms, triggers, sync, all swap styles, history, extensions, or full package parity; those remain owned by later Arc09 slices. The stated evidence contract requires actual staged candidate bytes and actual upstream `b3ad39a947fe6ee48dd5e9958959e24964dac430`, real HTTP/browser observations by root, and source-built CLI/tool identities. No mock or second implementation, handwritten JS helper, Python, generated-file edit, source fix by reviewer, or browser operation is permitted.

## Intake state and inspected pins

- Planning branch/worktree: `planning`, `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, HEAD `98efd797d457737ce36a84c8e76683083d3fa75c`.
- Candidate source home observed clean before CC work: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`, HEAD `c1b83f6447b218b747432f16ab1e0fb44c5e91d0`.
- Frozen upstream checkout: `/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream`, detached HEAD `b3ad39a947fe6ee48dd5e9958959e24964dac430`, clean at inspection.
- Inspected exact directive, arc plan/ledger, slice plan/ledger, full issued CC prompt, source AGENTS.md, candidate-base `lib/htmx/{runtime,browser,mod}.lykn`, and upstream `src/htmx.js` request context, core headers, request/fetch/finalization sections, plus event declaration lines in `src/htmx.d.ts`.
- No candidate commit or verification run has been received/performed yet. This is an intake/readiness note, not a closure record.

## Early source-grounded prompt/oracle finding

The initial prompt's §C.4 requires building `HX-Trigger`, `HX-Trigger-Name`, and `HX-Target` from the target ID, and tests expect these alongside the v4 request. The frozen source's `src/htmx.js:436–446` instead defines core request headers as `HX-Request: true`, `HX-Source: <tag#id>`, `HX-Current-URL`, and `Accept: text/html`; when a target exists, `src/htmx.js:418–421` adds `HX-Target` as `<tag#id>`. `HX-Request-Type` is set later after final target/select at `src/htmx.js:584–587`. The inspected v4 core request-shape witness does not show `HX-Trigger` or `HX-Trigger-Name`. The prompt's purported exact v4 header oracle therefore prescribes a different shape (including old v2 headers) from its frozen authority and cannot be accepted as written. CDC was notified to preserve and issue a prompt refinement before this becomes an RF01 claim. The original prompt must remain unmodified and the five-refinement budget applies.

Evidence strength: direct static inspection of exact pinned upstream source; it establishes the source's header recipe, not browser/server runtime behavior. No runtime claim is made.

## Correction to early finding (same date)

The preceding header finding was an erroneous reading of the issued prompt. CDC requested verification against canonical prompt lines 127–137, so I re-read those exact lines and searched the full prompt. It says to “add exact core HX/Accept fields” and final `HX-Request-Type`; it does not name or require `HX-Trigger` or `HX-Trigger-Name` anywhere. The incorrect wording I attributed to the prompt was my own conflation with the observed v2 runtime implementation at the source base. The pinned upstream evidence remains accurate, but it agrees with the prompt's exact-core-fields requirement and does not establish a prompt defect. I withdraw the finding and the request for a refinement. Do not treat the earlier paragraph as an actionable finding or use it to direct CC. No prompt refinement is presently warranted from this observation.

## Frozen helper source readiness review

Reviewed bounded helper source at `/private/tmp/lykn-p09-s01-example-helper-20261217/examples/htmx-v4/` after CDC directive02 (planning commit reported as `670cc2b9`, role/source record reported as `e1d0c79c`). This is a read-only readiness review, not a browser run or RF acceptance. The helper folder contains the 11 enumerated source/config/README files. Its copied source snapshot has no `.git` metadata or generated `target/` JS output, so this inspection covers Lykn source only; standalone compilation and route 200 checks remain helper-attested and are not independently reproduced here.

### Material ACK oracle gap: actual method, query, body, and headers

`fixture/observer.lykn:155–257` computes a terminal witness from event counts, references, status, DOM, and cleanup. `ref-snapshot` records the request method, URL, and `X-Probe` at lines 326–328, but the positive-path predicate does not assert those recorded values. `post-ack` at lines 352–366 sends `expectedHttp`, the event's `method`, URL, response status, and observer predicate. The server's `/ack` matching logic in `fixture/main.lykn:159–180` accepts a positive action when one same-run record has the same path, method equal to the posted candidate context method, and status equal to the posted candidate response status. This does not establish that actual server method equals the method expected for the control, nor that GET query has the expected repeated `tag=a,b,c` and empty body, POST has mutated/repeated body values, or the config-mutated `X-Probe` reached the server. Those fields are recorded at `main.lykn:223–240`, but no ACK predicate checks them. A wrong method/body/header can therefore produce a green terminal ACK if the route still returns the expected response and the page's other lifecycle/DOM witnesses hold. Root's mandated manual inspection of actual `/receipts` might catch it, but the UI ACK itself overstates this portion of its witness.

Evidence: source inspection of helper SHA-256 `observer.lykn=f28fd17e76d428ddd874a27e92d172adce9e824ead11aef75fb6060c94f3f665` and `main.lykn=f585aa0d90eea5759f19e8d89eaf7e30eff59cda105508580811f2413ed61f7a`. This is a readiness finding affecting the helper's claimed ACK strength, not a product source finding.

### Material cancellation ACK gap: zero actions is path-scoped

For expected no-HTTP actions, `/ack` at `main.lykn:174–181` accepts when the same-run/path `matching-count` is zero. It does not require zero `/request/*` records for the run overall. A mistakenly issued action request routed to a different path from the event snapshot URL can evade the counter. The plan requires a genuine no-request result for config cancellation and before-request cancellation. This should be checked against a run-wide or action/control-specific total in the ACK.

Evidence: same `main.lykn` hash above. No HTTP request was issued by this reviewer; this is a static counter-predicate finding.
