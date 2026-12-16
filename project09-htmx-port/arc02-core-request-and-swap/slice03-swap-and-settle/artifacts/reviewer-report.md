# Independent Slice03 review

## Verdict

**No blocking finding at exact final source `b1c16c1c27cc9656d3dd2fb7a31ed8cba28501ff`; recommend SW-01–SW-05 done for the bounded ordinary-style slice, subject to CDC acceptance.** This review does not claim full htmx parity, direct BODY-target browser proof, Arc02 formal close, or project/release acceptance.

Reviewer context: `/root/slice01_cdc/arc02_s03_review`, separately assigned Luna 6/high independent reviewer. Implementer: Luna 6/high CC. CDC: Sol 6.1/high. Compiler: exact `7c61da5c94f96a2a4323e43602ffdaa422357e1f`; upstream: htmx 2.0.11 commit `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`. Root owned actual in-app browser actions and exact-commit test gates. I independently inspected the final source and reproduced final build/dist/package consumer/graphs/IIFE from an exact archive; root's UI and gate results below are attributed evidence from [root receipts](root-ui-receipts.md), not my own CUA/gate executions.

## Source and scope assessment

I reviewed the exact S03 diff from accepted predecessor `880cb7289aacf26875c759b7d074eeb075345b3d` through final b1. Runtime changes are confined to default swap configuration, ordinary style/timing/settlement behavior, and request-completion delivery to a saved surviving ancestor when the request element is removed. Request construction remains unchanged. The final source keeps public mutable XHR/event detail behavior and no fake DOM/XHR/request implementation was introduced.

Relevant source locations in `lib/htmx/runtime.lykn`:

- `element-hierarchy` snapshots the request element and parentElement chain; XHR completion later dispatches on the removed request element and, when disconnected, on the nearest still-connected saved ancestor (lines 352–363, 479–496).
- `get-swap-specification` reads configured defaults and parses style, swap delay, and settle delay (538–573).
- Inserted top-level nodes receive `htmx-added`, then queued settlement tasks remove it, call the actual product `process`, and emit `htmx:load` (602–623).
- `swap-with-style` implements innerHTML, outerHTML, all four adjacent positions, delete, none, and configured-default fallback. It retains the original settle target for inner/adjacent/none/textContent and innerHTML fallback; outerHTML substitutes inserted top-level Elements, including configured outerHTML fallback; delete retains the detached target (625–670). BODY outerHTML dispatches to innerHTML at 640–643.
- `swap-response` applies the selected style, swapping/settling phases, afterSwap, queued settlement tasks, and afterSettle. textContent bypasses fragment/load tasks (672–712).

No ordinary-style source defect was confirmed. Review reconciled each branch to the pinned source contract and the real native matrix. BODY outerHTML is established by source dispatch to the independently exercised innerHTML path; root did not run a direct BODY-target UI case, so the review makes no direct BODY-target demonstration claim.

The final README at `lib/htmx/README.md` describes the ordinary implemented styles, delays, inserted processing and detached-request ancestor completion, and excludes advanced swap options and the broader API. That scope statement matches the source. It is not a complete htmx-port claim.

## SW row walk

| Row | Independent disposition | Evidence |
| --- | --- | --- |
| SW-01 — Ordinary styles preserve DOM and lifecycle targets | **Done for the contracted ordinary styles.** | Root compared fifteen cases × upstream and staged ESM (30 fresh native interactions), including single/multiple outerHTML, all adjacent styles, delete, none, textContent, and configured fallback. Exact target/count/connectivity/placement/text and event targets matched. Empty outerHTML separately removed the original, produced zero replacement targets and zero afterSwap/afterSettle events. BODY outerHTML is source-inspected delegation to tested innerHTML, not direct UI evidence. |
| SW-02 — Timings and lifecycle classes follow the real phases | **Done for the contracted default/zero/explicit cases.** | Native MutationObserver oldValue traces plus event snapshots matched. Explicit and modifier-only 30ms swap delays measured about 31–33ms; default settle about 22ms; zero settle completed before request completion. No-swap controls had no swap phases; none had ordinary phases without DOM change. |
| SW-03 — Settlement processes inserted controls without fixture help | **Done.** | Root's final three-mode composite inserted a distinct-ID native form/button by self-target outerHTML. Product settlement emitted load, then afterSettle with expected added/settling class transitions. The observer made no fixture process call. Only after settlement did root make the second real native action; each mode received exactly one first POST and one later GET and the sibling received the actual second response. Saved request completion dispatched first on the detached original form and then on the uniquely identified connected `fixture-main`, with detail.elt matching each event target. |
| SW-04 — Package/browser/repository checks | **Done for this package scope.** | Independent exact-b1 build/dist, generated-name workspace consumer, retained no-import/core graphs, true IIFE inspection and hashes are below. Root's final served asset hashes match the frozen candidate; exact no-dist suite and canonical gate passed. Forwarding declaration shims are not useful typings and no typing claim is made. |
| SW-05 — Arc-level composition and scope handoff | **Done as evidence for the Arc02 composition row, subject to CDC close.** | The final native composite connects accepted S01/S02 request behavior with S03 self-target swap, settle/load activation, request completion fallback and a later inserted-control request/swap. The full arc row walk is in [the independent composition review](../../artifacts/independent-composition-review.md). |

## Root-owned final UI and gate evidence

At final b1, root exercised the self-target native form POST → outerHTML replacement → settlement → later native GET in upstream, staged ESM, and actual classic IIFE. In all three modes the inserted target trace was afterSwap → htmx:load → afterSettle; added/settling class states were true/true → false/true → false/false. The old form's completion event was detached; the separate saved-ancestor event targeted connected `fixture-main`, with matching detail.elt. Each actual POST body was `tag=red&intent=save`; each later GET was bodyless. Direct receiver reads showed POST count one and second GET zero before the second native action, then second GET count one afterward.

Ten further controls passed: classic afterend and native POST; ESM empty outerHTML, request config mutation, canceled config with zero request, accepted no-swap 200, canceled 200, accepted 204, accepted 404 and canceled 404. Across the final sixteen native actions the receiver population was fifteen count-one cases and one zero-request cancellation. Root directly reconciled six served upstream/module/browser/classic/observer hashes to the freeze. Full case detail, counter keys and receipts remain in [root-ui-receipts.md](root-ui-receipts.md).

Root's exact final b1 `make test-suite` ran without dist dependence and passed 1,662 tests / 76 steps / 0 failed. Canonical `make check` passed Rust/build/lint/citations, the same 1,662/76 suite, and 482 documentation examples; exit 0 and clean checkout. Logs:
`/private/tmp/lykn-p09-a02-gate.QkgeMa/s03-b1c16c1c-no-dist-test-suite.log` and `s03-b1c16c1c-make-check.log`. These are root-attributed canonical results; I did not duplicate the gate.

## Independently reproduced package checks

I archived exact b1 under `/private/tmp/lykn-p09-a02-s03-final-review.InPQb6`.

- `lykn build`: exit 0; all four workspace members built.
- `lykn dist`: exit 0; all four members staged.
- A fresh Deno workspace copied the generated @lykn/htmx package as a workspace member. A Lykn consumer imported bare `@lykn/htmx` through generated package-name exports, compiled, and ran under Deno 2.9.6 with exit 0. It printed version `0.0.0-dev`, named `process` identity `true`, and `defaultSwapStyle` `innerHTML`.
- `deno info --config project.json --json` resolved the consumer to copied `packages/htmx/mod.js` and `runtime.js`; redirects and npm packages were empty. The core graph contains only app entry + mod + runtime. The no-import graph contains one 31-byte entry only.
- The actual staged browser entry bundled via `deno bundle --no-config --no-remote --format iife --platform browser`: exit 0, experimental-bundler warning retained, 2 modules / 35.24KB. Generated classic bytes have no top-level ESM import/export and assign `globalThis.htmx`.
- SHA-256: mod.js `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`; runtime.js `5d38e7e30c124d46eeba8fd96f164e216cb38dbf4465af92fede942bf8e2a9ae`; browser.js `8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b`; IIFE `1e53971428ed7a45d8b0b4547fb861b92b54fd8d38b3b4ddd10b30085bc1782f`.

The root's b1 browser receipt independently reports served bytes matching the frozen assets. This establishes the selected package and browser delivery path, not publication, useful declaration signatures or full adapter support.

## Limits and handoffs

Root observed upstream's initial BODY `htmx:load` but not an equivalent startup event in the Lykn port. This is recorded as an Arc03 broader startup-event parity follow-up, distinct from and not weakening the inserted-node load behavior that SW-03 verifies. Matching-ID `attributesToSettle` preservation for class/style/width/height also remains Arc03; lifecycle classes and timers do not prove it.

Arc03 retains extended triggers, inheritance, validation, multipart/files, sync/abort races, history/redirects, OOB/partials, full configuration/error/event/API/extension parity, advanced swap options, the full startup event surface and other untested inventory. Arc04 owns actual SSE. Arc05 owns adapters, useful staged typings, licensing and release acceptance. Arc07 product composition, Arc08 console integration, whole-core compatibility, downstream application or project acceptance and release remain separately open. No integration, publication, license decision or release is inferred.

No blocker remains within the exact S03 contract reviewed here. CDC still owns the formal acceptance record, slice close metadata, retrospective and the Arc02 closure packet.

## Source citation identity

Source worktree: `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc02-core`, branch `codex/project09-arc02-core-request-swap`, clean at the reviewed b1 freeze. Planning HEAD at intake was `ed5092e280ec53901acebd3105163821aa6d090c`; these reports are independent evidence artifacts and CDC owns subsequent planning metadata/index changes.
