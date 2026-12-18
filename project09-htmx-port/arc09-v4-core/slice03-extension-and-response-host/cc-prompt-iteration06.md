# Slice03 B — correct the detached-target oracle

2026-12-18. Canonical path:
`arc09-v4-core/slice03-extension-and-response-host/cc-prompt-iteration06.md`.
Predecessor is issued `cc-prompt-iteration05.md`; preserve it unchanged.
This corrects one CDC-authored expectation before B implemented that case.
It is not another executed software refinement or a cap reset: actual review
returns remain3/5. All8 RFs remain OPEN.

## Exact correction and source basis

Iteration05 item6 incorrectly required both real guard responses to carry
retarget/reselect/reswap headers while asserting no override after detaching
the original target. B's source-cited intake exposed the contradiction before
that case was authored. CDC accepts the error; it is not a product defect or
an upstream mismatch.

Pinned upstream b3ad39a947fe6ee48dd5e9958959e24964dac430
`src/htmx.js:598–619` runs after-request, classifies response:error using mutable
`ctx.response.status`, handles early navigation headers, then checks
`ctx.status === "issuing"`. Inside that guard it applies retarget/reswap/reselect
BEFORE checking final `ctx.target?.isConnected === false`. A retarget selector
can therefore replace an originally detached target; requiring no rescue was
incorrect. Candidate source8b75483d `lib/htmx/v4-runtime.lykn:820–856` follows
that order for this bounded path. Raw status remains the separate source for
noSwap/hx-status selection (`src/htmx.js:2272–2286`).

Replace ONLY iteration05 item6 with these two existing native cases:

1. **Completed-status guard:** the actual after-request hook changes
   `ctx.status` from `issuing` to existing `completed` (not response.status).
   This real response KEEPS conflicting HX-Retarget/HX-Reselect/HX-Reswap headers.
   Require no header override or swap: preserve original target/selection/style
   snapshots and the still-connected header sentinel's identity/text, plus
   one finally and settled restoration. HX-Trigger remains the independent
   finally path and must still dispatch as assigned.
2. **Detached-final-target guard:** the actual after-request hook detaches its
   resolved Element target, retaining that exact native reference/text. Keep
   the source control outside that removed region. This real response has
   NO HX-Retarget, HX-Reselect or HX-Reswap header, so the final target remains
   the detached Element. Require no swap/write on that retained node, no swap
   lifecycle, one finally and settled restoration. Preserve actual raw response/
   body-read observations; any assigned HX-Trigger remains an independent
   finally dispatch. Do not require a raw bodyUsed=true for bodyless204 elsewhere.

Do not add another request to test rescue, change runtime behavior, weaken
the HTTP/body/header/identity predicates, or expand a public API. Source-only
retarget ordering is documented here; no new native rescue claim is made.
All other iteration05 cells, ownership, guides, immutable inputs, real protocol,
native upstream-first four-mode procedure, gates and close contract still bind.

## Changed intake and operation ownership

Required-full before this dependent case: this prompt, issued iteration05,
current slice-plan.md and ledger.md. Reuse already loaded unchanged required
material from B's current intake; reload any unavailable governing text.
Required-section: complete cited upstream request block598–639 and status
function2272–2286, and corresponding current runtime issue-request/handle-status
functions. Record the changed contract readback in the existing owned intake.
Actual source home remains app worktree `project09-arc09-core/0.6.x`, branch
`codex/project09-arc09-core`, starting at8b75483d; preserve current B/unrelated
changes. Only the response-* paths and two lib/htmx docs named in05 are allowed.
No A/shared runtime/HCON/compiler/descriptor/dependency/lock edits.

One operational ownership change is also explicit. A's first root02 IAB page
navigation failed connection-refused before HTML or any fixture action; host
ps/lsof/curl confirmed the old PID absent. Both original owner and CDC session
queries returned Unknown process id27266, so the exact exit/cause is unavailable.
The persistent CDC now owns A port8140 process launch/stop and live receipt
capture on identical frozen root02 bytes; all27 hashes passed before/after
relaunch. Original A CC retains source responsibility only. B still owns distinct
port8141 after checking availability and must not operate8140 or any A files.
Root remains sole IAB operator; browser tranches are serialized. These transport
facts do not waive the fresh independent guard or constitute a fixture failure.

Continue other independent B work; implement these two corrected cases before
freezing. Inspect full normal emitted calls/async/property/return/guard topology,
use the existing pinned actual parser/build/real protocol, and keep exact inputs
and negative outcomes. No unrelated gate replay, new general verifier or extra
stimulus is required. Stop actual unexpected native results and preserve them.

Same explicit Sol6.1/high CDC, fresh Luna6/high B CC and distinct Luna6/high CRC
remain assigned. No source integration, rebase, push, remote CI, other arc or
Arc04. All authored helper/protocol/validator/JSON/orchestration/command logic
is surface Lykn; no Python execution/exception, handwritten JS/Node/Ruby/Fennel/
jq/shell-program logic, mock/fake CLI/service/host/harness, second implementation
or generated-output edit. Direct native CLI/Git/fs inspection remains allowed.
Use explicit owned file lists with git commit --only and both adjacent AGENTS
trailers. Return exact original/replacement oracle evidence and actual scoped
source/gates to CRC/CDC; no canonical planning writes by CC/CRC.
