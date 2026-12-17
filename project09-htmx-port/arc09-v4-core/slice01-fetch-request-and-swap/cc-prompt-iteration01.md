# CC refinement01 — truthful native HTTP/ACK oracles

2026-12-17. Execute this first refinement of Arc09 Slice01, RF01/RF02/RF04/RF07.
Predecessor [cc-prompt.md](cc-prompt.md) is preserved. Current source candidate
`58d1f2f29954cb663fef3d73c6e181da39d40e74` on `codex/project09-arc09-core`
is committed and clean, with 19 authorized files. No browser run, full make
check, RF acceptance or native-readiness release occurred. The initial helper
and its source hashes remain historical inputs. One of five refinements is now
issued; no reassignment or unit split resets this budget.

## Authority, ownership and required intake

Same Operator-selected Arc09 Autonomous Mode/settings: requested Sol6.1/high
CDC; explicit GPT-6 Luna/high branch CC `/root/htmx_v4_cdc/v4_a09_s01_cc` and
independent CRC `/root/htmx_v4_cdc/v4_a09_s01_crc`. Root alone operates IAB.
The helper context has completed; branch CC now owns the integrated fixture
repairs. Source worktree remains
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`.
CDC exclusively owns canonical planning/index. You are not alone: retain others'
work and original evidence, never reset/stash/revert them. No remote action,
source integration, other arc, dependency upgrade or compiler repair.

Allowed repair paths: `examples/htmx-v4/` only, plus the existing ignored output
and owned scratch. Product `lib/htmx/` and existing tests remain unchanged in
this refinement unless an actual affected check exposes a defect; report that
finding to CDC before a product repair. New focused protocol-check logic belongs
inside the example's existing fixture package, not a new framework/package.

All authored helper/script/orchestration/validator/evidence/JSON/command logic
must be surface Lykn. No Python execution is permitted, no temporary exception.
No handwritten JS/Node/Ruby/Fennel/shell-program replacement, mock/fake service,
Fetch/DOM/CLI, fabricated browser events/receipts or second htmx implementation.
Use the real loopback server/native HTTP for the focused predicate checks; all
browser checks stay IAB. Never edit generated files or hand-author package.json.
Use explicit cwd and absolute owned cache/lock/output paths. Do not inject
no-lock/no-config/no-check or other gate-bypass flags. Deno bundle's default
lack of type checking is disclosed, not a useful-types proof.

Required-full: this prompt, current sibling slice-plan/ledger, original prompt,
[initial CRC report](artifacts/initial-readiness-crc.md), source AGENTS and actual
`examples/htmx-v4/{README.md,project.json,fixture/*}` source/config at58d1f2f
(exclude generated target). Load all source in bounded complete chunks; record
ranges/query coverage and source-cited readback in the existing implementation
record before edits. The CRC report preserves its initial withdrawn header
misattribution; only its later two frozen-helper findings are actionable.
Its role-record abbreviation `e1d0c79c` is a typo; actual is
`e1d0c79d6ef7f1e1cfbd7b4b040cd263eac1ad62`.

Required-section: initial prompt's full authority, applied-guide, native-oracle,
validation and return sections; arc authority/endpoint; installed testing
validation-gates proportionate proof and independent-verification correction
review; source Lykn anti-patterns/async/receiver/cell guidance already applied.
Reload any required contract lost from context. Required-data: inspect all
existing fixture case IDs/HTML actions and map each one to an explicit expected
HTTP spec and observer witness, including both cancellations and inserted node.
Retain missing/conditional cases with their owners; do not silently reduce RFs.

## Findings and resolved design

CRC independently found that the green ACK merely compares actual server
method/status with the candidate's own posted ctx method/status. It never checks
literal expected methods/query/body/header mutations. Its cancellation check
counts only the posted path, so an erroneous request to another path can escape.
The [preserved source review](artifacts/initial-readiness-crc.md), SHA-256
`a4d9a1c932d73225105eaa27b8cd056729f66f4afdd78e2d5e241f7129d84874`,
identifies exact source lines and helper hashes. No product runtime defect is
inferred from those oracle findings.

Binding: server-owned expected values and actual application HTTP observations
must gate HTTP ACK; the observer independently gates real phase/reference/DOM/
cleanup observations before painting whole-case success. Candidate ctx values
are observations, never the authority for their own expected method/status.
Use a shared small literal case-data module if helpful; no generic validator.

Binding cancellation design: global monotonic APPLICATION ingress count,
pre-action settled cutoff and serialized one-case-at-a-time pages. Do not add
production request tags merely to correlate the fixture. All application paths,
unknown paths/methods and missing runId cases count; a path/key change must not
hide a request. Receipt/ACK/known static asset/page/health/favicon requests are
observation/bootstrap traffic, not application actions. Give proper HX-Request
traffic priority as application traffic even if mistakenly sent to a metadata
path. Document this classification; source review plus ordinary event witnesses
covers the controlled single-page specimen, not an adversarial covert channel.

Recommended concrete server state:
- Log application ENTER synchronously BEFORE awaiting its body. Assign a global
  increasing application sequence. Append a separate immutable COMPLETE record
  with the enter sequence, actual bounded body, actual chosen response status
  and headers; do not overwrite earlier evidence with a later result.
- On serving a page, create its native run UUID and remember page URL and global
  entry cutoff. Observer, after runtime/module/bootstrap settles and BEFORE
  enabling controls, obtains a baseline observation from the server. Require no
  application ingress since that page was served, otherwise fail readiness.
- Keep the server's last settled cutoff per run; do not trust a client-supplied
  cutoff or permit a repeated baseline reset to conceal requests. After each
  valid ACK, return/store the current cutoff for the next serialized case.
  Any late/unattributed application ingress between cases is conservatively
  included in the next delta and must stop, rather than be silently discarded.
- Positive ACK: exactly one new application ENTER globally since prior settled
  cutoff, its COMPLETE exists, and that actual record matches the literal case
  spec. Cancellation/helper no-HTTP ACK: zero new application ENTER, regardless
  of requested path or run/key.
- Return actual delta, record references, HTTP predicate result and precise
  mismatch names with an appropriate non-success HTTP status (e.g.409). Do not
  call a receipt POST200 proof that the application request was HTTP200.

Use no Referer fallback or new request tags for this design. No fake htmx host
or auto browser interaction is needed. Observer-side, before config-cancel ACK,
require no request or swap finalization; before-request cancel requires its
actual finally/cleanup. The server HTTP predicate does not claim to verify DOM
or phase witnesses. Root uses one fresh page per mode, one control action then
its actual completion before the next. Retain actual per-mode run/cutoffs.

## Literal HTTP acceptance table and observer integration

Use expected case identity from the known native control/form, retained across
its actual ctx/source retarget; do not redefine expected case from an arbitrary
candidate URL/method. All five methods and existing HTML paths remain as issued.
The current POST `hx-action`/`hx-method` is the required real action-method case.

| Existing case | Literal actual HTTP requirements |
| --- | --- |
| GET form `/request/get` | GET; query tag exactly `[a,b,c]` (old removed); existing runId retained; empty body; X-Probe=`changed` |
| POST form `/request/post` | POST; body field=`changed`, repeat exactly `[one,two]` in order; X-Probe=`changed`; URLencoded media type |
| `/request/put`, `/request/patch` | PUT/PATCH respectively; actual empty URLencoded form body for these named-control-free buttons |
| `/request/delete` | DELETE; tag=`delete-query` retained; empty body |
| Bare/inherited/direct/alias/once/insert/inserted routes | Actual GET, exact intended route and runId, empty body, expected successful status and native DOM result for that control |
| `/request/status-418` | Actual GET/418; real response:error and actual error body swap |
| `/request/status-204` | Actual GET/204; same target/content retained, correct none swap lifecycle; bodyUsed need not become true on bodyless Response |
| Config/before-request cancellation | ZERO global new application entries since the prior settled cutoff; no path-specific escape |

Use `changed` consistently in both config mutation source and expectations. This
matches the initial prompt's concrete custom-header marker; update the current
helper's `changed-by-config` labels/body marker consistently. This marker change
has no htmx semantic or product-scope effect and is explicit, not a silent input
rewrite. Initial helper bytes/records remain preserved at their original hashes.

For every positive action check actual ordinary request fields, not just ctx:
HX-Request=true; HX-Source=`<lowercase-tag>#<encodeURI(original-source-id)>`;
HX-Current-URL equals this run's actual page URL; HX-Target equals the resolved
original target's tag/id; HX-Request-Type=full for the selected inherited case,
partial for the ordinary div/self targets; Accept=text/html; HX-Select and
HX-Boosted absent. Derive literals from each existing control/target table, not
from candidate headers. Config/retarget of ctx.sourceElement after swapping must
not rewrite the request's expected original HX-Source. Keep exact actual header
values in receipts; allow the native URLencoded charset suffix when checking
media type. Do not infer browser-engine or full type/format support.

Retain existing observer strict refs, FormData/config capture, bodyUsed boundary,
phase cancellation, ancestor/bare/direct inheritance, selected/sibling identity,
settle details, control/indicator held-through-finally then restoration,
idempotence and inserted/removed control checks. Correlate from retained case
identity across mutable sourceElement, tasks and ctx. A missing/false required
witness fails; a stale ACK cannot override a terminal failure. First request per
fresh page uses real runtime initialization, no manual process before it. The
separate existing double-process action still uses the actual public method.
No new browser case family or port runtime is requested.

## Focused real predicate controls and remaining gates

Use a tiny source-Lykn native HTTP protocol check against an isolated real run
of this SAME server/ACK predicate, before IAB. It is explicitly a receipt-oracle
check, not a product/browser pass; create no htmx/DOM/Fetch substitute and invent
no ctx/phase success observations. Server HTTP ACK and browser-local phase gate
are separate, so this client needs only genuine HTTP inputs and run/case identity.

Run a correct GET, correct POST and clean cancellation through the HTTP predicate
as positive controls. Run these single-purpose rejected inputs, each in a fresh
real page/run baseline with finite actual native requests:
1. GET case sent with wrong actual method but otherwise valid expected inputs.
2. GET case with old/additional tag value while expected `[a,b,c]` stays fixed.
3. POST with `field=before` while expected `changed` stays fixed.
4. GET with X-Probe=`before` while expected `changed` stays fixed.
5. Cancellation followed by an actual request to a DIFFERENT unknown application
   path, including no runId/key on that actual request; the global delta must
   detect it before any body await can hide entry.

Require real reject status/result and the corresponding mismatch/delta, with
positive controls accepted by the same server predicate. Preserve exact commands,
actual payload/results and exits. This is eight bounded protocol controls serving
the specific discovered oracle defects, not a new mutation-testing framework or
an upstream/port acceptance claim. All authored client/check logic is surface
Lykn, with real Fetch/HTTP and bounded cleanup; no Python or JS scripting.

Then commit only actual authorized fixture paths with both contiguous trailers,
record the exact source candidate and run the required full `make check` against
that committed tree (citation gate reads HEAD); standalone example build/run,
actual real stage/IIFE/asset routes and fresh staged consumer/graph checks as
needed for current inputs. Product unchanged inputs may retain doer checks only
with exact applicability; no RF was independently done yet. Independent CRC
still reviews/reproduces the final candidate and actual IAB receipts before any
row closes. Preserve failed first-format/unchecked bundle observations; accepted
bundle uses actual staged config, IIFE format and an owned lock without bypass.

Freeze exact actual served JS/HTML/source identities before root release. Do not
serve from target directories being regenerated. A small byte-verified owned
served copy is allowed for this specific freeze while branch checks run; no
archive/inventory campaign. Give CRC the exact source commit, commands, raw
protocol outputs and emitted files/route map. Root gets a concise four-mode URL,
control order, visible ready/ACK/result/stop packet only AFTER CRC readiness.
Return every RF disposition, evidence strength, warnings/failures, unchecked
claims and branch status. No push, integration, new arc or self-acceptance.
