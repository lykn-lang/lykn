# CC implementation refinement04 — consolidated composed-candidate return

Issued2026-12-17 to main CC `/root/htmx_v4_cdc/v4_a09_s02_cc`, explicitly
GPT-6 Luna/high. Own path:
`arc09-v4-core/slice02-request-configuration-and-forms/cc-prompt-iteration04.md`.
Predecessor: preserved [refinement03](cc-prompt-iteration03.md); earlier prompts
remain governing. Execute this complete correction and return evidence to CDC.
This is actual review-return pass4 of5, not a reset. Source remains local to
the same task worktree/branch; main CC is sole source writer. Distinct Luna/high
CRC authors no fixes. Root alone owns IAB. Preserve others' changes, all prior
prompts, failed outcomes and immutable freezes. No context change resets budget.

## Intake, exact input and scope

Read this prompt, current [plan](slice-plan.md), [ledger](ledger.md), preserved
prompts/Arc09 plan/ledger, and all three exact records:

- [Consolidated independent review](artifacts/static-review01-crc.md), SHA
  `8bcff35ccb4c0048bb199555c9728178c1457cb9673871ef10bbb094b350ee07`.
- [Proposed dispositions](artifacts/disposition-proposal01-cc.md), SHA
  `21d3eb492ab1a3da0c961f22168ccee6b51a2cf50a53e3f6099f42a87c2b94ad`.
- [Exact S04 timeout-shape handoff](artifacts/s04-timeout-shape-handoff01.md), SHA
  `a472883459e937f4a4d5b9b73ee13cd319f0d8103bde253e47803c23bca7f202`.

Reconcile with already completed source/guide intake. Exact rejected input is
immutable [static-review01.tar.gz](artifacts/static-review01.tar.gz), SHA
`6b88d18a915a07f5e128ad208ba7093c25342ff33b76968d419e3beda2f5d16c`,
inventory SHA `dc6ec372b46901d7adb14e93bb628db7634c18a178688f88bab98844e1e85cc4`.
Original scratch `/private/tmp/lykn-p09-s02-static-review-01` stays unchanged.
Its REVIEW.md identifies eight exact source hashes, source HEAD d3d4be70,
runtime source30f7b3b7/JS0dbbde53 and observer9d0f0086/JSc7f6b00f.
No source commit/full make/dist/browser or S2 acceptance was claimed.

Use only existing source home
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`,
branch `codex/project09-arc09-core`; inspect live HEAD/index/status and explicit
cwd. No new worktree, alternative checkout, compiler repin, integration or push.
Allowed source paths remain exactly the eight currently modified S2 files plus
the already-owned HCON/tests if a demonstrated need arises. Do not change
read-only facade/entry/config, dependencies, lockfiles or compiler/crates.

## Three blocking defects — correct as one pass

1. Keep native successful-control fallback local to collection. Upstream stores
   RAW `sourceEvent.submitter` in `ctx.request.submitter` (src/htmx.js:511),
   while __collectFormData locally infers the named source submit button
   (1812). Candidate671–693 stores its derived local instead. Correct actual
   production code, preserving included button data; undefined is not null.
   Capture both real native submit-event submitter identity and absent-on-click
   raw value with a derived named successful control. Neither stands in for
   the other. Generated comparisons must be strict, including undefined/null.
2. Guest actions must not share URL-pathname keys: the two exact `js:` and
   `javascript:` literals have identical pathname. Preserve raw
   `ctx.request.action` per guest case for keys/correlation (and source identity
   if needed); ordinary HTTP path normalization stays unchanged. Keep phase,
   context, request, expected-case and ACK maps independent, without clearing
   history to manufacture one-phase results or rewriting product action.
3. Guest baseline clearing must occur before the runtime target handler: a real
   capture-phase click observer or settled prior ACK/readiness is suitable.
   Remove the late bubbling clear that erases the actual synchronous assignment
   before its scheduled observation in ESM. Sample actual guest result after
   that Promise path, preserve config-only/no-Fetch/no-finally assertions and
   zero global ingress, then delete the actual global and prove cleanup. Same
   trusted native click; no synthetic dispatch or fixture-written success flag.

## Complete the missing ordinary witnesses with proportional case reuse

These are existing assigned source cases, not new families or a second campaign.
Use pinned __handleTriggerEvent cases88,95,183,191,217,225,234,242,251 and
the review's exact body/source citations. Preserve every affected prior oracle.

- Add a fragment such as `#s2-anchor` to an EXISTING approved HTTP action and
  assert actual stripped request action plus native `ctx.request.anchor` at
  the request stages. Keep no DOM element with that ID: pinned1225–1228 then
  makes anchor scrolling a no-op, avoiding S06 behavior or history changes.
  Existing query/body/wire oracles remain intact.
- Wrap existing PUT/PATCH controls in real fixture forms with literal nonempty
  inputs and update exact body expectations. Keep PUT as type=button. To cover
  the blocked derived/raw distinction without another control, PATCH may be a
  named type=submit source owning hx-patch: the real click has no event submitter,
  collection includes its named value, core prevents native default submission,
  and request context retains raw undefined. Require exactly one application
  request and no native page navigation. Preserve ordinary method/phase/cleanup
  oracles. Existing form-submit controls retain the positive raw native
  SubmitEvent.submitter identity witness.
- On those actual paths, record/assert live `ctx.request.form` against the
  actual fixture form, raw `sourceEvent.submitter` vs request field, and
  credentials literal `same-origin`. Include native event type/value-type
  diagnostics so JSON omission does not turn undefined into null. Do not
  require a particular click constructor name; use real native events/refs.
- Keep the current explicit hx-encoding multipart File case and every byte/
  metadata/boundary oracle. On existing POST form add conflicting native
  `enctype=multipart/form-data` plus explicit hx-encoding URLencoded: original
  actual URLencoded body/header/mutation oracles stay unchanged and now prove
  explicit encoding precedence (242). Record actual DOM encoding values and
  request body class/stages; no manual Content-Type that would fake encoding.
- One narrowly required additional multipart FORM/control is authorized for
  native form-enctype fallback (234): enctype multipart, NO hx-encoding or
  inherited encoding, distinct source/route/key, same real FileList setup and
  literal file-byte oracle as existing case. Reuse the same prepare step for
  genuine native inputs; no new MIME parser, fake upload or OS-picker claim.
  This additional observation preserves explicit-multipart209 while proving
  fallback234 and reverse-precedence242; all three remain distinguishable.

Agree the final literal fields/body/query/headers with the actual markup and
native semantics before freeze. Assert expected values in predicates, not only
capture unused diagnostics. Keep prior prefix/collector/include/falsey/HCON,
SyntaxError, native validation, mode and guest-header cases and all S1 regression
oracles. No new S06 swap style or unrelated stimulus. Update the complete ordered
operator table with actual ACK/no-ACK/automatic/profile dependencies and stops.

## Complete source-case accounting and return

The proposed report's 128 reference groups/23 config assignments are consistent
at reviewed level; its mixed312 path population still lacks exact line-level
owner/evidence rows. Finish ALL identified356 static IDs with one explicit
S2/baseline/later owner and precise evidence route/status, preserving master1846
forward/reverse authority. Do not call normal owned/unrun cases source-only,
declare all356 S2, or substitute counts for IDs. Existing reports/freeze remain
unchanged; issue a new version/addendum. Keep S04 timeout preseed/missing
requestTimeout handle explicitly deferred, not a new S2 implementation gate.

Use initial pinned compiler0.6.0/Deno2.9.6/explicit PATH/owned cache and native
esbuild0.25.5 SHA58d14435…bfd3f8a, never the other cache binary. Snapshot inputs
BEFORE every probe; use UNIQUE logs per invocation, never overwrite failures.
Focused check/lint, actual build, kernel and complete generated declaration/
call/result/native receiver/cell inspection, whole real JS-chain nonbundle
parse and one rebuilt cold import remain required. Validate changed server
oracles through actual existing protocol machinery if applicability changed;
no mock, extra general validator or duplicate unchanged test campaign.

Return one NEW immutable composed freeze with exact source/output/log hashes,
actual argv/cwd/permissions/exits/warnings/failures, complete finite operator
table and proposed per-RF/case statuses. Distinct CRC must review that return
before sourcecommit/full gates. Then initial exact-path commit with both
contiguous trailers, full canonical `make check` once, real build/dist/staged
consumer/prescribed Deno classic/final served asset status/type/hash/zero-ingress
guard precede root's upstream-first IAB. No premature full-gate repetition.
All eight RFs remain open; no prior source/native result transfers silently.

All authored application/helper/fixture/validator/JSON/evidence-processing/
orchestration logic stays surface Lykn. Native direct CLI/fs/Git only; no authored
JavaScript/Node, Python, Ruby, Fennel or shell program, mock/fake substrate or
second implementation. Frozen guest literals are data only with exact provenance.
**No Python execution is permitted; no temporary parity exception applies.**
Keep outputs/caches in owned ignored target/scratch. No source integration,
push/publication/release, remote CI, other arc or browser outside root's IAB.
