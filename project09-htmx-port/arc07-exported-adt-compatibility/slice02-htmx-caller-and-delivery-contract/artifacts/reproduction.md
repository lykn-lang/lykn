# Slice02 reproduction and intake record

## Assignment, authority and state

Current assignment: `cc-prompt-iteration02.md`, which refines iteration01 but
does not replace the reference/readiness scope of `cc-prompt.md`. The initial
prompt remains binding for the contract and two-case recipe. No Arc02 implementation,
product adoption/no-op, product branch, package candidate, merge, commit, push,
publication or release is authorized. CDC owns plans, ledger/status and Git;
CC owns only this slice's `artifacts/` and a fresh scratch `target/`.

The actual contributor dispatch was accepted by the collaboration tool with
`model: gpt-6-luna`, `reasoning_effort: high`, `fork_turns: none`. Backend
self-report is unavailable in this context and remains unknown; I do not infer
or claim a different model. No substitution was made.

Planning worktree: `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch
`planning`, HEAD `ec795333a69fd96f1e89ecd63aa0bef4a0dd5c45` at initial preflight. The
current `slice-plan.md` has a later CDC-owned working-tree change recording
iteration01; I read it after the handoff. The initial task directory was
untracked before CDC's kickoff commit; parent and arc records have their
separate CDC-owned history. No change was made to the plan, ledger, index or
Git state by CC. The selected source worktree is
`/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc07-slice01`, branch
`codex/project09-arc07-slice01-adt-witness`, exact HEAD
`72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830`; `git status --short --branch`
showed a clean source checkout.

The pinned htmx Git worktree at
`/private/tmp/lykn-htmx-baseline.nAtBUK1S/upstream-core` is a detached exact
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1` checkout with many unrelated
sparse/deleted paths (`git status` begins `D .github/FUNDING.yml`, `D
CHANGELOG.md`, and other omitted paths). That status is not treated as a clean
full checkout. Required source was loaded with `git show <pin>:<path>` from the
immutable object. The pinned `src/htmx.js` digest observed directly was
`30612ca7e3d3baf407481f1798281c4481dcb93390a9722d328ce07290250426`; the
pinned minified runtime digest was
`d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.
Both match the Arc01 inventory. No upstream test was executed.

A preliminary default-sandbox `test -w` reported the artifacts directory as
not writable. Per iteration01, a narrowly scoped escalation ran `touch` and
`rm` against only `artifacts/.slice02-write-probe`; exit 0, and the probe was
removed. This is the supported scoped write path, not a rejection or a scope
change. A first attempt to open the inventory manifest used an incorrect path
and returned “No such file”; the corrected path was read completely below.
The initial combined skill/source read was truncated by the output limit and
recovered in bounded reads. The first intake note incorrectly claimed source
`AGENTS.md` complete through line 124. CDC established the actual 197-line
extent; the source was re-read in contiguous chunks 1–120 and 121–197 through
EOF. Preserve the incorrect claim and correction as an intake error, not as
accepted evidence.

## Required reading coverage

All text extents below refer to visible bounded command output; headings,
counts and hashes were not used as substitutes for the text. The original
combined reads that truncated are not counted as complete until the recovery
reads named here.

| Required item | Source state and loaded extent | Coverage / note |
|---|---|---|
| Active initial `cc-prompt.md` | Slice02 at planning HEAD `ec795333`; full file, start through EOF | Read in full. Scope, source recipe, handoff and no-Python/no-fake constraints. |
| Active `cc-prompt-iteration01.md` | Slice02 working tree after CDC handoff; full file, start through EOF | Read in full. Current correction on escalation, dispatch record and AGENTS extent; scope unchanged. |
| `slice-plan.md` | Slice02 working tree after CDC handoff; full file, start through EOF | Read in full including iteration01 assignment history; CDC currently owns its uncommitted plan change. |
| `ledger.md` | Slice02 at planning HEAD `ec795333`; full table through EOF | Read all five open HC rows and dispositions. |
| Source `AGENTS.md` | Immutable source pin `72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830`; lines 1–120, then 121–197 through EOF | Complete after recovery. Initial “1–124 complete” statement was wrong; corrected extent 197 lines. |
| collaboration-framework `SKILL.md` | Installed v3.2.0; lines 1–150, 151–240, 241–320, 321–470 and 471–587 through EOF | Complete. An earlier combined read truncated; recovery ranges cover full file. |
| Framework Autonomous Mode | `knowledge/engineering-methods/guides/01-engineering-methodology.md`; lines 330–555 | Complete named section, including authorization, model selection, preflight, staffing, review and closure. |
| Prompt-authoring CC intake | `knowledge/engineering-methods/guides/07-implementation-prompt-authoring.md`; lines 305–406 | Complete “Required reading and CC intake” section. Lines 407–448 (readiness check) also loaded. |
| Project-management wayfinder | `knowledge/project-management/guides/README.md`; complete README loaded in lines 1–232; Autonomous Mode lines 130–176 were re-read separately | Complete, including required load set and autonomous rules. |
| Testing entrypoint | `knowledge/testing/ENTRYPOINT.md`; complete file, start through EOF | Complete. |
| Validation Gates | `knowledge/testing/guides/03-validation-gates.md`; lines 1–125, then 126–132 through EOF | Complete after CDC's truncation correction. Proportionate Proof and real substrate/population guidance applied. |
| Lykn surface guide | Source pin `72c7e3e5`; `skills/lykn/SKILL.md` Before You Do Anything lines 36–84; Bindings & Mutation 172–230; Functions 231–277; Objects & Immutable Updates 356–387; Anti-Patterns to AVOID 567–602; CLI and related Deno sections 646–821 including Kernel-vs-Surface | All requested sections loaded; additional adjacent CLI/config/runtime/no-Node material read. |
| Lykn anti-pattern guide | Source pin `72c7e3e5`; `docs/guides/09-anti-patterns.md`, lines 1–1117 through EOF | Complete in contiguous reads (1–170, 171–340, 341–510, 511–700, 701–870, 871–1010, 1011–1117). |
| JS/Deno guidance | Installed `javascript-deno-guidelines/SKILL.md`; Environment & Module System lines 111–128 and Values, References & Mutation lines 225–241; adjacent declarations/functions/error guidance also loaded in 111–241 | Requested sections complete. Its default argument non-mutation advice is contextual and does not supersede htmx's public mutable event contract. |
| Arc01 upstream manifest | `arc01-compatibility-baseline/slice01-upstream-contract/artifacts/manifest.md`; complete file through EOF | Complete. Pin, selected source digests and archive caveat loaded. |
| Arc07 Slice01 independent verification | `arc07-exported-adt-compatibility/slice01-compiler-and-package-witness/cdc-verification.md`; complete file through EOF | Complete. Establishes accepted compiler/package witness and its limits, not imported ADT or htmx parity. |
| Arc07 module boundary and checks | `arc07-exported-adt-compatibility/arc-plan.md`; lines 81–163 | Complete Recommended module boundary, Slice01/Slice02 verification, Scheduling and exit. |
| Arc01 browser reproduction | `arc01-compatibility-baseline/slice02-reference-and-feasibility/artifacts/reproduction.md`; full file through EOF | Complete, including browser replay method and prior limitations. |
| Arc01 Lykn observer/server shapes | `.../slice02-reference-and-feasibility/artifacts/fixtures/fixture/reference-observer.lykn` and `server.lykn`; each complete through EOF | Complete historical Lykn shapes; not generated output and not adopted wholesale. |
| Pinned upstream swap/settlement | `git show fa978b24...:src/htmx.js`; full `swap` function, lines 1924–2114; requested settle range 2018–2080 separately | Complete function loaded after the initial bounded excerpt started mid-function. |
| Pinned upstream event creation/dispatch | Same pinned `src/htmx.js`; lines 3095–3185 | Complete `makeEvent`/`triggerEvent` needed for bubbling, cancelability, object references and cancellation result. |
| Pinned upstream XHR load | Same pinned `src/htmx.js`; lines 4610–4665 | Complete `xhr.onload` path through `afterRequest`, `afterOnLoad`, resolve and lock cleanup; later error/abort handlers visible. |
| Pinned upstream response | Same pinned `src/htmx.js`; lines 4855–5035 | Complete `handleAjaxResponse` through close; includes beforeOnLoad, beforeSwap callback/cancel path, rereading mutated fields, optional swap and response error path. |
| Pinned event docs | `git show fa978b24...:www/content/events.md`; lines 128–150 | Complete `htmx:beforeSwap` entry. |
| Pinned declaration | `git show fa978b24...:src/htmx.esm.d.ts`; lines 125–145 | Complete `HtmxBeforeSwapDetails` type. |
| Pinned upstream unit intent | `git show fa978b24...:test/core/events.js`; lines 694–743 | Updated-target and swap-override cases only. These use simulated XHR and are static intent, never execution evidence. |

Required prompt and source text was loaded. Root's actual browser navigation
and served-byte/HTTP receipts were pending at initial intake and are recorded
below. The approved Arc02 response caller remains absent: no approved source
branch/worktree and immutable commit, response owner, or intended path/API
contract was available. That blocks product claims only.

## Source-cited contract readback before dependent work

- **Scope and decision boundary (Slice02 plan §Authority; Arc07 arc plan
  §Recommended module boundary; HC-01, HC-03–05):** only reference/readiness
  work can advance while Arc02 has no approved response caller. Do not infer
  a product no-op from absence. No candidate ADT, Arc02 module, product
  implementation, package candidate or branch may be invented. Re-entry needs
  the approved Arc02 source branch/worktree and immutable commit, response
  owner, and intended path/API contract. Under existing Arc07 authorization,
  CDC assesses that actual path and records an evidence-backed adoption or
  justified no-op before product work. Operator approval is needed only if the
  result widens product scope or materially changes architecture/acceptance;
  routine boundary choices add no new gate. HC-03–05 remain open.

- **Public event contract (pinned `makeEvent`/`triggerEvent`, `events.md`
  beforeSwap, and `HtmxBeforeSwapDetails`):** `makeEvent` constructs a bubbling,
  cancelable, composed `CustomEvent` with the supplied detail object. The same
  detail object is used for dispatch; `triggerEvent` resolves and stores
  `detail.elt`, and returns false when dispatch is canceled. The documented
  beforeSwap detail exposes mutable `shouldSwap`, `serverResponse`, `isError`,
  `ignoreTitle`, `selectOverride`, `swapOverride` and `target`, alongside the
  request fields. Thus no copying/freezing/ADT replacement may sit between the
  public callback and htmx's later reads. This explicit upstream contract
  overrides generic JS argument-mutation guidance for this event path.

- **Ordering and early exits (pinned `handleAjaxResponse` and `xhr.onload`):**
  response handling emits beforeOnLoad before constructing and dispatching
  beforeSwap. A canceled beforeSwap returns immediately before reading back
  mutated target/response/error/swap/select details and before assigning
  `responseInfo.failed` or `.successful`; do not assume those flags. If not
  canceled, final mutable details are read, target and failed/successful are
  reflected into later request details, and a `shouldSwap` path transforms the
  final server response through extensions, chooses the final selection and
  swap specification, then calls `swap`. `xhr.onload` subsequently dispatches
  afterRequest then afterOnLoad and completes its request path. A successful
  zero-delay swap can dispatch afterSwap and afterSettle inside swap before
  afterRequest, but this is a source-derived prediction for this chosen
  configuration, not a universal event-order assertion. A canceled successful
  XHR still returns normally to the onload wrapper; the actual observed order
  and payloads must be captured.

- **Swap settlement (pinned full `swap`):** `doSwap` performs the DOM change,
  fires afterSwap on the swapped elements, and schedules or immediately runs
  `doSettle`, which runs settle tasks and fires afterSettle. Explicit
  `swap:0ms settle:0ms` targets synchronous settlement; the 150 ms post-terminal
  observation window is an extra fixture bound for this case, not a platform
  timing theorem. Canceled handling never calls `swap`, so it should not produce
  afterSwap/afterSettle in the selected source path; only actual observations
  can attest that result.

- **Recommended private boundary (Arc07 §Recommended module boundary; Slice02
  plan §Present useful increment):** if and only if the actual Arc02 design
  later benefits from a local swap/no-swap ADT, derive it inside its owner only
  after the final mutable callback fields and cancellation outcome are known.
  Public event detail remains ordinary mutable data; cross-module operations
  stay ordinary functions. A plain boolean may be sufficient, so this is a
  recommendation, not an adoption decision.

- **Fixture and evidence oracle (Slice02 plan §Present useful increment; HC-02;
  Arc07 §Slice02 verification):** author two Lykn files only. A real loopback
  HTTP server serves exact pinned minified htmx bytes, compiler-produced
  observer bytes, separate fresh positive and canceled pages, and a GET 200
  fragment with per-case counts. Positive case changes only
  `detail.serverResponse` in a normal bubbling beforeSwap listener, then checks
  the selected mutated marker, no decoy, unchanged sibling and exactly one GET.
  Fresh canceled case calls `preventDefault`, leaves initial target and sibling,
  inserts no selected marker/decoy and has no afterSwap/afterSettle through the
  150 ms quiet window; record `defaultPrevented`, unknown fields honestly and
  the actual trace. Observer captures DOM/details/events from the real page,
  emits final readable JSON only after afterOnLoad plus quiet time. Root owns
  the in-app clicks and returns actual UI/HTTP/hash receipts; CC evidence remains
  attested until independent review. Simulated-XHR tests are not executed.

- **Delivery and validation limits (HC-02–05; Validation Gates §Proportionate
  Proof and §Execution substrate):** compile the Lykn helper sources with the
  accepted CLI at their exact historical pin, retain exact identity of the
  accepted CLI and Deno, serve upstream's real minified bytes, and keep all
  generated JS and capture output in the fresh scratch `target/`. Use explicit
  narrow read/net grants; a bind refusal may use the approved scoped escalation,
  never broader grants or a fake server. The two-case upstream oracle establishes
  only this pinned beforeSwap behavior. It cannot establish Arc02 behavior,
  ADT adoption/no-op, candidate parity, staged package delivery, root/SSE graph
  behavior or Arc07 composition; those require the actual candidate and product
  re-entry input.

## Additional preflight coverage and bounded repository facts

A complete recovery read of the project-management wayfinder is now recorded:
`collaboration-framework/knowledge/project-management/guides/README.md`, lines
1–232 through EOF. Its iteration filename contract was read at
`guides/02-canonical-planning-worktree.md` lines 302–345 and its execution
handoff at `guides/03-planning-top-down.md` lines 202–256. They confirm the
issued initial prompt is preserved, iteration01 remains preserved as the prior
assignment and is now refined by iteration02, and the slice plan records
assignment history; the CC does not edit those CDC records. No prompt was
overwritten.

For the bounded local repository check, `find <canonical planning>/project09-htmx-port
-mindepth 1 -maxdepth 1 -type d` returned only `arc01-compatibility-baseline`
and `arc07-exported-adt-compatibility`; it did not return Arc02. A local branch
name filter `git branch --list '*htmx*' '*arc02*'` returned no matches. For each
existing release worktree (`.worktrees/0.6.x`, `.worktrees/0.7.x`,
`.worktrees/0.8.x`), `git ls-tree -r --name-only HEAD -- lib/htmx` returned no
paths. Revisions at this check were respectively
`78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a`,
`74a90d51b853fc18fe2b7c6ee07417736e1ce464`, and
`0f3c28ce78f127ec122334c22fd15b8b433905b7`. The 0.6.x state had advanced from
the earlier kickoff observation to `78ffea1d`; this later live state does not
repin or change the accepted helper toolchain. These tree and local-name checks
cover only the listed planning directory entries, current local branch names,
and these three exact release trees. Root's earlier filtered remote branch
observation (no htmx/Arc02 product branch) remains attributed to root and was
not repeated here; it is likewise bounded and does not prove absence outside
those sources.

The retained accepted CLI at
`/private/tmp/lykn-p09-s01-run.0gtAHP/target/debug/lykn` was directly hashed as
`cc6736888c5cf585866e8d036c7aa9eb8d187fdb03bc1ffe4a03549a59185841`; its
reported version is `lykn 0.6.0`. The retained Deno at
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` was directly hashed as
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`; it
reports Deno 2.9.6 stable, V8 15.0.245.2-rusty, TypeScript 6.0.3. These are
identity checks only. I did not rebuild the CLI on the later 0.6.x tip and will
not describe the helper as built on `0ad98903` or `78ffea1d`.

## CDC review corrections before helper work

CDC's early intake review found one more truncated tail. The validation-gates
file is 132 lines: the first read reached line 125, then the final lines
126–132 were loaded separately through EOF. Corrected complete extent:
`knowledge/testing/guides/03-validation-gates.md`, lines 1–132. The installed
catalog's `testing/SKILL.md` (version 1.3.0) was also loaded in full through
EOF; the routed collaboration-framework `knowledge/testing/ENTRYPOINT.md`
remains an additional complete read, not its replacement.

Clarification on live planning state: after the kickoff commit
`ec795333a69fd96f1e89ecd63aa0bef4a0dd5c45`, the current `slice-plan.md` is
modified by CDC. Its committed assignment history already names iteration01;
the working diff adds the fresh reviewer identity and its stable-input/freeze
boundary, clarifies that the earlier `0ad98903` is a kickoff observation, and
records a later live `release/0.6.x` tip observation. I previously compressed
that delta as an iteration01 update; that was imprecise. The change is CDC-owned
live role/state metadata, not a CC edit, and is preserved as such.

## Lykn helper compilation and real HTTP fixture

The two CC-owned source files are now stable for independent review:

| Source | SHA-256 |
|---|---|
| `artifacts/fixtures/reference-observer.lykn` | `ea6b5176a404bfcc88cbc2d6d78cf909a5866bfeac8f20b880a411dd1402cde8` |
| `artifacts/fixtures/reference-server.lykn` | `c0cea8cfb47e4947673f86c754636e85336bf5374fb2f4875eebebc6843f242d` (iteration02 repaired server; pre-repair source is retained under scratch `target/attempt01/`) |

All emitted code, copied htmx bytes and response captures are in
`/private/tmp/lykn-p09-s02.yleHr9/target/`. The pinned accepted CLI compiled
both `.lykn` files; the final observer compile exited 0 but emitted eight
`unused binding` warnings for names that are present in the compiled output
and used as DOM/event receivers. The final server compile exited 0 without
warnings. An earlier observer draft failed with an unterminated list and
binding-shape diagnostics; a server draft first failed with the same method-on-
parenthesized-expression binding diagnostic. These were corrected in Lykn
source, not generated output. Numeric exits for those first authoring failures
were not retained by the tool wrapper, so no numeric exit is claimed for them.

Final commands and results:

```sh
/private/tmp/lykn-p09-s01-run.0gtAHP/target/debug/lykn compile \
  /Users/oubiwann/lab/lykn/lang/.worktrees/planning/project09-htmx-port/arc07-exported-adt-compatibility/slice02-htmx-caller-and-delivery-contract/artifacts/fixtures/reference-observer.lykn \
  -o /private/tmp/lykn-p09-s02.yleHr9/target/reference-observer.js
# exit 0; eight unused-binding warnings, preserved above

/private/tmp/lykn-p09-s01-run.0gtAHP/target/debug/lykn compile \
  /Users/oubiwann/lab/lykn/lang/.worktrees/planning/project09-htmx-port/arc07-exported-adt-compatibility/slice02-htmx-caller-and-delivery-contract/artifacts/fixtures/reference-server.lykn \
  -o /private/tmp/lykn-p09-s02.yleHr9/target/reference-server.js
# exit 0; no warnings

/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno check --no-config \
  /private/tmp/lykn-p09-s02.yleHr9/target/reference-observer.js \
  /private/tmp/lykn-p09-s02.yleHr9/target/reference-server.js
# exit 0; no output
```

Inspection of compiler-generated observer output confirmed an `async`
`finishObservation` function, `setTimeout(resolve, 150)`, and
`querySelectorAll(...).length`; this specifically resolves the reviewer draft
questions. `deno check` confirms generated JavaScript type/syntax acceptance,
not browser behavior. Compiled JS SHA-256 values are
`b32682e5bc22dd3412b946ef17aecfc305db871f7e3ec1b506e3e55b3bef93ce`
(observer) and
`8a57aea9e006985877f758f2afd2e6c4c051611337ee0c23523fa9333b97f330`
(iteration02 repaired server). The pre-repair generated server remains under
scratch `target/attempt01/`.

The exact upstream minified bytes were extracted from the pinned Git object:
`git show fa978b24e75fb03c137bf2cdae4fef0e711cf8a1:dist/htmx.min.js` to
`target/htmx.min.js`; SHA-256 is
`d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.
That is the source served by the Lykn server; no browser runtime is reimplemented.

Port preflight `lsof -nP -iTCP:8116 -sTCP:LISTEN` exited 1 with no listener,
so no unrelated process was displaced. Starting the real server with narrow
Deno grants in the default sandbox failed with exit 1 and `PermissionDenied`
at `Deno.serve`. The same command was then started through managed escalation:

```sh
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --no-config \
  --allow-net=127.0.0.1:8116 \
  --allow-read=/private/tmp/lykn-p09-s02.yleHr9/target \
  /private/tmp/lykn-p09-s02.yleHr9/target/reference-server.js
```

At this stage the process was live as PID `6419` (exec session `44272`) and printed
`Listening on http://127.0.0.1:8116/`. `lsof` confirmed that listener. A
non-escalated curl could not connect (exit 7); the managed loopback check
`curl --fail --silent --show-error http://127.0.0.1:8116/health` returned
`ready` (exit 0). No permissions were widened.

Managed loopback curl captures of `/positive`, `/cancelled`,
`/assets/htmx.min.js`, and `/assets/reference-observer.js` each exited 0 and
were saved under the scratch target. Served core bytes hash exactly to the
pinned minified runtime; served observer bytes hash to compiler output. Both
`cmp -s` checks exited 0. Captured page body hashes are respectively
`483e7dcda237308dfa87a6b8479b569f3b39a909217ccfa81b1fbdb5ad92d8d9`
(positive) and
`c83858a8395ddec13e458682840be67b0d0720c22f137bb78458d9b640ee4ed6`
(cancelled). These HTTP captures establish served-byte identity and route
availability only; root's actual in-app interaction and resulting DOM/event
receipts are recorded below.

## Attempt01 actual browser failure (preserved, not a pass)

Root's actual in-app tab4 `/positive` interaction reached Ready, was clicked once,
and reached the observer's Complete state. The root-returned final JSON is
preserved verbatim below. `/cancelled` was not clicked, so there is no
cancellation observation from attempt01.

```json
{"case":"positive","requestCount":1,"beforeSwap":{"target":"swap-target","status":500,"shouldSwap":false,"defaultPrevented":false,"originalMarkerBeforeMutation":false,"mutatedMarkerAfterCallback":true,"originalMarkerAfterCallback":false},"domBefore":{"target":"initial-target","sibling":"sibling-untouched"},"domAfter":{"target":"initial-target","sibling":"sibling-untouched"},"selectedFragmentCount":0,"decoyCount":0,"afterSwapCount":0,"afterSettleCount":0,"eventTrace":[{"name":"htmx:beforeOnLoad","target":"swap-target","status":500},{"name":"htmx:beforeSwap","target":"swap-target","status":500,"shouldSwap":false},{"name":"htmx:afterRequest","target":"swap-target","status":500,"successful":false,"failed":true},{"name":"htmx:afterOnLoad","target":"swap-target","status":500,"successful":false,"failed":true}],"quietWindowMs":150}
```

After the failed observation, attempt01 PID `6419`, session `44272`, was stopped
with Ctrl-C (exit 130); the later warm-up and clean processes used fresh starts.
This is root's browser-reported observation; it is a failed positive fixture
attempt, not cancellation or evidence against upstream htmx. The 500 made
`shouldSwap:false`, and the failed payload marker explains why the mutated
marker can be present while the original marker is not. The Deno session's
server exception and CC's captured phase files are under
`/private/tmp/lykn-p09-s02.yleHr9/target/attempt01/`; compiled/source identities
are retained there. Root's supplied JSON is not fabricated or extended beyond
the fields root actually retained. The separate Deno handler error is
`TypeError: Return value from serve handler must be a response or a promise
resolving to a response` (see the phase log). The canceled case remains wholly
unrun in attempt01.

## Attempt02 repaired server preflight and clean counter reset

Current assignment is iteration02. The only source fix was in the two Lykn
fragment routes: each `block` now explicitly returns its real `Response` after
incrementing its own counter. The observer source was left unchanged. Final
frozen hashes are observer
`ea6b5176a404bfcc88cbc2d6d78cf909a5866bfeac8f20b880a411dd1402cde8` and server
`c0cea8cfb47e4947673f86c754636e85336bf5374fb2f4875eebebc6843f242d`. The
compiler-emitted server SHA-256 is
`8a57aea9e006985877f758f2afd2e6c4c051611337ee0c23523fa9333b97f330`; the
observer output remains
`b32682e5bc22dd3412b946ef17aecfc305db871f7e3ec1b506e3e55b3bef93ce`.
Static inspection of that emitted server showed an explicit `return new Response`
in each route's returned conditional branch, so the Deno handler now returns
its promised value rather than `undefined`.

The final server compile exited 0 with no output. Re-running
`deno check --no-config target/reference-observer.js target/reference-server.js`
exited 0 with no output. The observer is still asynchronous through the
150 ms wait and reads selector counts from the returned NodeList `.length`.

While the owned warm-up server (PID `9681`, exec session `41801`) was active,
these direct real HTTP requests both exited 0 and printed status `200`:

```sh
curl --fail --silent --show-error \
  --dump-header /private/tmp/lykn-p09-s02.yleHr9/target/warmup-positive.headers \
  --output /private/tmp/lykn-p09-s02.yleHr9/target/warmup-positive.body \
  --write-out '%{http_code}\\n' http://127.0.0.1:8116/fragment-positive

curl --fail --silent --show-error \
  --dump-header /private/tmp/lykn-p09-s02.yleHr9/target/warmup-cancelled.headers \
  --output /private/tmp/lykn-p09-s02.yleHr9/target/warmup-cancelled.body \
  --write-out '%{http_code}\\n' http://127.0.0.1:8116/fragment-cancelled
```

Both captured headers said `HTTP/1.1 200 OK` and
`content-type: text/html; charset=utf-8`. Both bodies were exactly
`<div id="fragment-selected">original-selected-v1</div><div id="fragment-decoy">original-decoy-must-not-appear</div>`
and had SHA-256
`a731deeace23ff091468707c64e6ed499fcb71cf238c32041d55c8ddc1526c71`.
The real `/counts` response after those direct calls was
`{"positive":1,"cancelled":1}` (curl exit 0), as expected. Polling the Deno
server session after both direct responses returned no stderr/output. The
warm-up server was stopped with Ctrl-C (exit 130); `lsof` then exited 1 with
no listener.

A new process (PID `9976`, exec session `43659`) was started with the same
narrow Deno grants and exact frozen server output. Before browser handoff,
`/counts` returned `{"positive":0,"cancelled":0}` (curl exit 0). The fresh
server's served core capture still hashes to the exact pinned upstream minified
script (`d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`);
served observer capture still hashes to the exact compiled Lykn observer
(`b32682e5bc22dd3412b946ef17aecfc305db871f7e3ec1b506e3e55b3bef93ce`). Each
`cmp -s` exited 0. The active browser pages for this clean run are
`http://127.0.0.1:8116/positive` and
`http://127.0.0.1:8116/cancelled`. Root's actual clean browser run is recorded
separately from attempt01 and these direct warmups.

## Clean root-owned in-app browser observation

Root completed the clean replay on 2026-12-14 in fresh actual in-app tabs 5
(`/positive`) and 6 (`/cancelled`). Both displayed Ready, received one native
Run response click each, then displayed Complete after the observer's 150 ms
window. The exact final JSON projections root returned are retained verbatim:

**Positive**

```json
{"case":"positive","requestCount":1,"beforeSwap":{"target":"swap-target","status":200,"shouldSwap":true,"defaultPrevented":false,"originalMarkerBeforeMutation":true,"mutatedMarkerAfterCallback":true,"originalMarkerAfterCallback":false},"domBefore":{"target":"initial-target","sibling":"sibling-untouched"},"domAfter":{"target":"mutated-selected-v1","sibling":"sibling-untouched"},"selectedFragmentCount":1,"decoyCount":0,"afterSwapCount":1,"afterSettleCount":1,"eventTrace":[{"name":"htmx:beforeOnLoad","target":"swap-target","status":200},{"name":"htmx:beforeSwap","target":"swap-target","status":200,"shouldSwap":true},{"name":"htmx:afterSwap","target":"swap-target","status":200,"successful":true,"failed":false},{"name":"htmx:afterSettle","target":"swap-target","status":200,"successful":true,"failed":false},{"name":"htmx:afterRequest","target":"swap-target","status":200,"successful":true,"failed":false},{"name":"htmx:afterOnLoad","target":"swap-target","status":200,"successful":true,"failed":false}],"quietWindowMs":150}
```

**Fresh canceled case**

```json
{"case":"cancelled","requestCount":1,"beforeSwap":{"target":"swap-target","status":200,"shouldSwap":true,"defaultPrevented":true,"originalMarkerBeforeMutation":true,"mutatedMarkerAfterCallback":false,"originalMarkerAfterCallback":true},"domBefore":{"target":"initial-target","sibling":"sibling-untouched"},"domAfter":{"target":"initial-target","sibling":"sibling-untouched"},"selectedFragmentCount":0,"decoyCount":0,"afterSwapCount":0,"afterSettleCount":0,"eventTrace":[{"name":"htmx:beforeOnLoad","target":"swap-target","status":200},{"name":"htmx:beforeSwap","target":"swap-target","status":200,"shouldSwap":true},{"name":"htmx:afterRequest","target":"swap-target","status":200},{"name":"htmx:afterOnLoad","target":"swap-target","status":200}],"quietWindowMs":150}
```

Root reports that post-UI curl served the exact pinned core and observer hashes,
`/counts` was exactly `{"positive":1,"cancelled":1}`, and all post-UI hash/count
commands exited 0. This is the actual selected reference behavior: the mutated
selected marker was swapped, while the canceled response left the initial DOM
and emitted no swap/settle events; both requests completed. On the canceled
response, the actual `afterRequest` and `afterOnLoad` trace entries omit
`successful`/`failed`, consistent with the early cancellation return. These are
two observations under the pinned runtime and fixture, not universal event-order
or timing laws. CC attestation is not independent reviewer acceptance.

The attempt01 HTTP 500 and its root JSON, the iteration02 direct warm-up GETs
and counters, and this clean browser replay are three distinct records. Their
counts and traces must not be combined. After root completed browser use and
the independent reviewer completed read-only HTTP/hash checks (without
invoking either fragment route), the owned fresh server PID `9976`, exec
session `43659`, was stopped with Ctrl-C (session exit 130). A subsequent
`lsof -nP -iTCP:8116 -sTCP:LISTEN` returned no listener (exit 1). Its pre-click
count was zero, and root's two clean clicks were its only `/fragment-*`
requests after reset. All attempt, warm-up and clean-run source/generated/
capture bytes remain in scratch `target/`.

## Later concurrent planning state

The earlier local planning census is a time-bounded observation from before
another authorized planning change; it returned Arc01 and Arc07 only. CDC later
reported commit `ee8e19bb` adding Arc08 (consL) and Project09 version 1.7. At a
subsequent status check, planning HEAD was
`2b4c6ddd6217469ede8e2bf0b2518f87b1fc0274`; only this slice's still-untracked
`artifacts/` directory was visible in the worktree status. Arc08 was not read,
modified or treated as this assignment. CDC reports no Arc02 response caller
in the newer state, so the HC-03 re-entry dependency remains unchanged. These
records preserve the time boundary instead of rewriting the earlier census.

## CDC readiness reconciliation — 2026-12-14

The independent readiness record reconciles HC-01/02 against the actual frozen
sources, identical generated bytes, served identities, selected event/DOM
projections and root's actual in-app observations. CDC has recorded those two
readiness rows done. HC-03..05 remain open because there is no actual approved
Arc02 caller/candidate. The slice is dependency-blocked, not closed or no-op.
No source/generated byte changed during this status reconciliation. The
adoption contract now labels its earlier CC pending-assessment statements as
handoff history, uses an immutable pinned documentation link, and explicitly
qualifies extension short-circuiting and the selected-event logging population.
Those are source/claim precision changes, not extra runtime cases or product
authority. The final scope/status is in the governing ledger and plan.

CDC also ran the actual retained CLI source lint from canonical planning:

```sh
/private/tmp/lykn-p09-s01-run.0gtAHP/target/debug/lykn lint project09-htmx-port/arc07-exported-adt-compatibility/slice02-htmx-caller-and-delivery-contract/artifacts/fixtures/reference-observer.lykn project09-htmx-port/arc07-exported-adt-compatibility/slice02-htmx-caller-and-delivery-contract/artifacts/fixtures/reference-server.lykn
```

Exit 0, `no lint findings (2 file(s))`. This source check changed no input or
generated bytes and is separate from the eight compiler unused-binding
warnings already preserved above.
