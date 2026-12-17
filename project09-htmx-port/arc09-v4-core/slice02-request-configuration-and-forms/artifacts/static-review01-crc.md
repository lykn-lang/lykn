# S2 composed candidate independent CRC review 01

## Identity and scope

Read-only review of immutable candidate `/private/tmp/lykn-p09-s02-static-review-01`, archive SHA-256 `6b88d18a915a07f5e128ad208ba7093c25342ff33b76968d419e3beda2f5d16c`, inventory `sha256-inventory.txt` SHA-256 `dc6ec372b46901d7adb14e93bb628db7634c18a178688f88bab98844e1e85cc4`. All inventory entries verified with `shasum -a 256 -c`. Upstream is exact commit `b3ad39a947fe6ee48dd5e9958959e24964dac430`. Review includes frozen Lykn source, compiler output, fixture source, pinned upstream request implementation/cases, matrix and plan v1.7/refinements. No candidate source/test was executed by CRC; no server/browser started. Findings below are from byte/source inspection, not runtime receipts. No fixes authored.

## Consolidated findings

### Blocking: candidate stores a locally derived submitter into public request context

Frozen `source/lib/htmx/v4-runtime.lykn:671–693` derives `submitter` from `event.submitter` or the source submit button, passes this to collection, and stores that derived value as `ctx.request.submitter`. Pinned upstream separates those concepts: `src/htmx.js:511` stores raw `evt.submitter` into request context, while `src/htmx.js:1812` derives the source button only inside `__collectFormData`. For a real click on a source button with `hx-post` inside a form and no submit event submitter, both versions include the button name/value in the request body, but candidate exposes the button in `ctx.request.submitter` while upstream leaves it undefined. This is an observable S2 request/context contract mismatch; the applicable frozen witness is `test/tests/unit/__handleTriggerEvent.js:225` plus form/submitter scope in S2 RF02. The existing native fixture exercises explicit form-submit submitter values, not this absent-event-submitter distinction. This requires disposition/correction before S2 source readiness; it is not the agreed S04 timeout-shape delta.

### Blocking: composed observer cannot independently ACK its two guest action cases

The frozen observer derives stable request keys from run ID plus URL pathname (`observer.lykn:152–159`). The two guest action literals `js:window.testExecuted = true` and `javascript:window.testExecuted = true` resolve to the same pathname. `case-id-by-request`, context and request maps are first-write-only, and phase accounting groups on that key. Thus two separate actions collide into one phase history and are labeled as whichever source case was recorded first. Their ACK contracts require one config event per distinct action; the current oracle cannot establish that. This is a static fixture defect, not a candidate runtime result.

### Blocking: ESM guest action oracle cleanup precedes its scheduled observation

The guest click cleanup listeners at `observer.lykn:998–1004` delete `window.testExecuted`. Candidate ESM module evaluation imports the candidate runtime before its entry calls `activate-observer`; runtime initialization sees parsed DOM and processes the controls before observer activation installs those click listeners. On click, the runtime listener dispatches `htmx:config:request`, whose observer schedules a zero-delay result check; the guest async function sets the global synchronously before yielding, then the later target click cleanup listener deletes it before the scheduled check. Consequently the guest-success predicate is predictably false in the ESM listener order. Upstream ESM entry has the same import-before-activation ordering. No native execution was performed; the failure follows from frozen source and module order. Classic timing differs because the runtime's initialization waits for DOMContentLoaded and observer activation occurs before that event. Do not infer ESM guest proof from classic proof.

### Ordinary source cases with no frozen native oracle in the current fixture

The proposed 27-case disposition table overstates what its finite oracle exercises:

- `__handleTriggerEvent.js:88,95` (strip action anchor / store anchor separately): no fixture action contains a `#anchor`.
- `:183,191` (PUT/PATCH on an element inside a form collects enclosing form body): the PUT/PATCH buttons are outside forms and have empty bodies.
- `:234` (form `enctype=multipart/form-data` selects FormData without `hx-encoding`): multipart fixture uses `hx-encoding` and has no form enctype.
- `:242` (`hx-encoding` takes precedence over a conflicting form enctype): the multipart fixture has no conflicting form enctype.
- `:217,225` (request-context `form` and `submitter` identities): neither is recorded/asserted in observer snapshots or server receipts; body serialization alone does not establish object identity or submitted context fields. The explicit submitter candidate body is covered.
- `:251` (`credentials: same-origin`): not captured by observer or server; native same-origin success cannot distinguish credential setting.

Candidate source paths make the anchor, encoding and credentials behaviors plausible; static presence is not evidence for these exact cases. These are direct applicable source cases and need an explicit usable evidence route/owner or correction to the frozen oracle. No new stimulus was invented or run.

## Denominator disposition reconciliation

The author report `/private/tmp/lykn-p09-s02-denominator-disposition-01.md` hashes to `21d3eb492ab1a3da0c961f22168ccee6b51a2cf50a53e3f6099f42a87c2b94ad`; its 356 number is correctly described as a static union, not an S2 ownership total or execution count. It reconciles the omitted `__handleTriggerEvent` 27/4 and `end2end/events.js` 3/10 splits against the matrix and my earlier finding. It includes the definite missing `32-hx-method` page and explicit `hx-disable`/`hx-status` cross-owners, and restores request header refs 02/05. The all-128 path-group rules and 23 named config owner assignments are consistent with Arc01 matrix at the level reviewed. However, the report does not list exact line-level owner/evidence rows for the remaining mixed 312-path population; it explicitly relies on later case-specific split against the matrix. Therefore the 1846 master count and its reverse map remain authority, while RF06 should remain open until the final disposition evidence identifies the applicable line-level S2 set and each cross-owner boundary. Case IDs remain static declarations, not tests passed.

## Known S04 shape delta and limits

Frozen `create-request-context` seeds `ctx.request.timeout=config.defaultTimeout` and `issue-request` keeps timeout ID local. Pinned source leaves `request.timeout` absent until config merge and later `__initTimeout` stores `ctx.requestTimeout` before `htmx:before:request` (`src/htmx.js:680–685`). Per CDC disposition, these are exact timeout/request-event shape deltas assigned S04; no new S2 test is proposed here. Do not claim full request-context schema parity.

Earlier CRC HCON review and exact-backend protocol receipt remain limited to their recorded bytes and claims. Backend receipt is not evidence for the composed browser candidate. The frozen review itself accurately leaves full `make check`, dist/staged consumer, and browser/native gates unclaimed. Eight S2 RFs remain open. On the current exact candidate, I do not recommend source-commit/full-gate/final-served readiness until the S2 submitter mismatch and the two observer defects are resolved and the six source-case evidence gaps above are dispositioned. No browser or RF acceptance is claimed.
