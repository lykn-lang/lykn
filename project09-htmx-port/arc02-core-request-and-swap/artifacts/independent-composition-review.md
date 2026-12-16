# Independent Arc02 composition review

## Verdict and exact candidate

**No blocking composition or source-design finding at exact candidate `b1c16c1c27cc9656d3dd2fb7a31ed8cba28501ff`. Recommend CR-01–CR-05 done for the approved bounded Arc02 capability, subject to CDC's formal arc close and retrospective.** This does not claim full htmx compatibility, complete Project09 acceptance, licensing/publication, release or downstream application acceptance.

Compiler remains `7c61da5c94f96a2a4323e43602ffdaa422357e1f`; upstream is htmx 2.0.11 commit `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`. Accepted predecessor source pins are S01 `2be042c59ba734c06871f02f0596a1f307762fb7` and S02 `880cb7289aacf26875c759b7d074eeb075345b3d`; S03 final is `b1c16c1c27cc9656d3dd2fb7a31ed8cba28501ff`. The source task branch is `codex/project09-arc02-core-request-swap`.

The S03 reviewer separately assessed the exact full source and independently rebuilt/staged the package, fresh generated-name consumer/graphs, and actual classic IIFE. Root owned browser actions and canonical gates; those receipts are attributed to root and are not presented as a second browser run by the reviewer. See [S03 independent review](../slice03-swap-and-settle/artifacts/reviewer-report.md), [root UI receipts](../slice03-swap-and-settle/artifacts/root-ui-receipts.md), and [S03 reproduction](../slice03-swap-and-settle/artifacts/reproduction.md).

## CR-01–CR-05 row walk

| Arc row | Independent disposition | Evidence and scope |
| --- | --- | --- |
| CR-01 — Native activation reaches real XHR, selected swap and settle | **Done for the approved routes.** | S01 is independently accepted at 2be for click→GET→selected200→innerHTML, entries and activation. Its changed response path was replayed through the S03 upstream/ESM style matrix and classic representative. The final runtime bytes were reconciled to the freeze. This is not all trigger grammar or all response policy. |
| CR-02 — Basic request construction and selected response outcomes | **Done for the approved request/status matrix.** | S02 is independently accepted at 880 for native successful controls, basic verbs, ordered query/body/header construction, selected live request mutations and cancellation/status cases. S03 did not change request construction; it added saved-ancestor completion and replaced the swap/settle stage. Final b1 replay included native form POST composition, config mutation/cancel, accepted no-swap/canceled 200, 204, accepted404 and canceled404. Unchanged request-construction evidence remains scoped to its original exact S02 source. |
| CR-03 — Ordinary styles and settlement compose with native activation | **Done for Slice03's explicit matrix.** | S03 SW-01–05 pass: fifteen ordinary style/timing cases each compared against upstream and staged ESM (30 fresh actions); empty and multiple outerHTML, all adjacent positions, delete, none, textContent, fallback, delay/default/zero intervals and native class observation; final inserted-control self-target composition across upstream/ESM/classic. |
| CR-04 — Actual package, exports, selective graphs and browser assets | **Done for the supported package scope.** | Independent b1 build/dist, generated-name Deno workspace import, module graph and no-import graph reproduced by the reviewer; true IIFE inspected and hashed. Root final served hashes matched. Root final no-dist suite and canonical make check passed. No useful type declaration, package publication or release claim. |
| CR-05 — Accepted child slices compose into Arc02 with honest downstream handoffs | **Done as a reproduced bounded Arc02 composition.** | Final root UI forms one actual multi-step sequence in upstream, staged ESM and classic: native POST form self-targets with outerHTML; replacement form settles and is automatically processed; a later native submit-button action makes exactly one GET and swaps a real response into its sibling target. The old form receives its detached completion and the unique saved live `fixture-main` receives separate afterRequest/afterOnLoad with detail.elt matching. Child close records, S03 row report and Arc plan preserve remaining owners. |

## Composition proof and exact observed populations

At b1, root replayed the multi-step scenario in three actual assets: pinned
upstream, staged ESM and generated classic IIFE. Each mode had one native POST
(`tag=red&intent=save`) and, only after the inserted replacement reached
afterSettle, one later native action that made a bodyless GET. The inserted
replacement was connected, its added/settling lifecycle was observed, automatic
processing enabled the request, and the actual second response updated the
separate sibling. Direct receiver checks showed POST=1 and secondGET=0 before
the second action, then secondGET=1. In every mode, event order was
afterSwap → htmx:load → afterSettle; class states were
true/true → false/true → false/false. Detached original completion and the
nearest surviving saved-ancestor completion were distinct events, and the
ancestor was disambiguated as `fixture-main` with matching `detail.elt`.

Other final actions covered classic afterend and native POST, ESM empty
outerHTML, config mutation and zero-request config cancellation, accepted
no-swap 200, canceled 200, accepted 204, accepted 404 and canceled 404.
The final root denominator is 16 native actions: 15 receiver keys with count
one and one canceled request with count zero. At the earlier exact 113 freeze,
fifteen named style/timing cases across upstream and ESM produced 30 fresh
native actions with matching observed DOM, target/count/connectivity,
lifecycle and normalized MutationObserver states. Runtime hashes were unchanged
at 599 and b1; final root served-hash receipts tie the retained style matrix to
the final source bytes. Details and intermediate failures remain in
[the root receipt](../slice03-swap-and-settle/artifacts/root-ui-receipts.md).

The empty outerHTML response is distinct from adjacent insertion, `none` and
`delete`: it removes the original, adds no replacement settle element and
emits no afterSwap/afterSettle; the request still completes. `delete` keeps
the removed original in its settle list and emits detached lifecycle events.
`none` keeps the connected target and normal phases without DOM change.
textContent leaves literal response content and bypasses added/load insertion
tasks. Unknown style follows the configured ordinary default. These differences
are source-backed and observed in the style matrix.

## CR-04 independent package evidence and exact root gates

From an exact b1 archive, the reviewer independently ran `lykn build` and
`lykn dist` (both exit 0). A fresh Deno workspace member copied the generated
@lykn/htmx stage; its Lykn consumer imported bare `@lykn/htmx` by generated
package-name exports and ran exit 0. The resolver graph contained consumer
entry, staged mod.js and runtime.js, with no redirects/npm; the no-import graph
was a single 31-byte module. A real Deno IIFE bundle ran exit 0 with the
experimental warning, 2 modules, no top-level ESM import/export and a
`globalThis.htmx` assignment.

Final independently generated hashes: mod.js
`89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`;
runtime.js
`5d38e7e30c124d46eeba8fd96f164e216cb38dbf4465af92fede942bf8e2a9ae`;
browser.js
`8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b`;
IIFE
`1e53971428ed7a45d8b0b4547fb861b92b54fd8d38b3b4ddd10b30085bc1782f`.
Root final served runtime/browser/classic and observer hashes matched its frozen
receipt.

Root's exact b1 standalone `make test-suite` ran without dist dependency and
passed 1,662 tests / 76 steps / 0 failures. Canonical `make check` passed Rust,
build, lint, citations, the same 1,662/76 tests and 482 docs; exit 0 and clean
checkout. Logs:
`/private/tmp/lykn-p09-a02-gate.QkgeMa/s03-b1c16c1c-no-dist-test-suite.log`
and `s03-b1c16c1c-make-check.log`. These gates are root-attributed; the
reviewer did not duplicate them.

## Limits, handoffs and conclusion

BODY outerHTML is source code delegating to the innerHTML branch, reconciled
against the exact pinned source and independently exercised innerHTML path; the
native matrix did not target BODY directly. Upstream emits its initial BODY
`htmx:load`, while the port does not; this is an observed Arc03 startup-event
parity follow-up. Neither caveat weakens the claimed ordinary inserted-control
settlement/load behavior.

Matching-ID `attributesToSettle` preservation for class/style/width/height
remains Arc03. Arc03 also retains extended triggers/inheritance/validation,
multipart/files, sync/abort, history/redirects, OOB/partials, advanced swap
options, full configuration/error/event/API/extension parity and remaining
inventory. Arc04 owns actual SSE. Arc05 owns full adapters, useful staged
typings, licensing and release. Arc07 product composition, Arc08 console
integration, whole-core compatibility, project or downstream application acceptance and release
remain open. No hidden scope drops or new owners were found in the Arc02
plan/child dispositions; no source blocker remains within this arc's approved
subset.

Independent disposition: recommend CR-01–05 done for the exact b1 candidate.
CDC owns final arc acceptance, arc closing report, retrospective and planning
ledger commit. This assessment is not a release or project acceptance.

## Source citation identity

Source worktree: `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc02-core`, branch `codex/project09-arc02-core-request-swap`, clean at the reviewed b1 freeze. Planning HEAD at intake was `ed5092e280ec53901acebd3105163821aa6d090c`; these reports are independent evidence artifacts and CDC owns subsequent planning metadata/index changes.
