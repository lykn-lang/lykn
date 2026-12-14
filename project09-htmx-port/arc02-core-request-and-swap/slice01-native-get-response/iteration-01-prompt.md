# Pre-freeze correction — normal entries and real browser observation

This preserves the CDC/root feedback already issued to the Luna 6/high CC
during the first mutable Slice01 implementation. It does not restart intake,
widen Slice01, or accept a candidate. Keep the original assignment, source
home/branch, exact compiler, ownership and verification gates.

- Preserve ESM automatic initialization without assigning the classic global.
  Actual staged browser.js owns the classic htmx global; bundle that product
  entry as a real IIFE. A module script assigning a global is not classic
  bundle acceptance. Do not expose an invented browserHtmx API. Remove the
  incorrect onLoad-to-initialize alias rather than claiming callback support.
- Bootstrap at DOMContentLoaded while readyState is loading. A parsed body
  alone is insufficient. Document the actual native click subset until the
  next slice implements form/input default triggers.
- Use public defaultSettleDelay=20 and honor the accepted innerHTML
  swap:0ms settle:0ms markup. Process inserted nodes during settlement,
  after afterSwap. Emit innerHTML afterSwap/afterSettle on the target once,
  not on every inserted child. Retain actual responseInfo identity at
  beforeOnLoad and later completion; beforeSwap retains ordinary mutable
  details and cancellation's early return.
- Record actual event.target, detail.elt and detail.target so the observer
  cannot hide target-versus-child dispatch. Observe native bare-button
  defaultPrevented, real XMLHttpRequest identity and actual server method,
  HX headers and body presence, in addition to the accepted Arc07 projection.
- Ensure the observer starts once on every mode, with a real async finish
  body that runs and awaits the quiet window. A function returning an uncalled
  async closure does not establish completion. Preserve failed compile/run
  attempts and restart/reset cleanly before a new observed browser batch.
- Keep generated HTTP fixture modules outside actual build/htmx. Clean and
  rebuild owned package outputs before final build/dist and enumerate intended
  stage contents. Consume the generated package export map in a fresh consumer.
- The source allowlist additionally permits deno.lock only for its observed
  two generated empty local links: jsr/npm @lykn/htmx@0.0.0-dev. No unrelated
  lock drift, compiler edits or licensing choice. Correct historical intake
  wording: e50f08dc independently accepted Arc07 HC-01/02 readiness; actual
  caller/delivery HC-03–05 remain open.

Root owns actual in-app interaction. Send final stable loopback URLs, ready/
click/completion instructions, clean counters and served asset hashes before
UI. Keep the server and bytes stable until root/reviewer are finished. After
focused checks, freeze the scoped source commit for independent review and
root's isolated canonical make check; report exact failures and unrun rows.

No Python execution is permitted. All authored helper, orchestration,
validator, evidence-processing, JSON and command-construction logic remains
Lykn; no handwritten JS/Node/alternate scripting, shell-logic replacement,
fake DOM/XHR/service/CLI, generated-byte edits, Git identity changes, permission
or safety bypass flags, unrelated writes, merge/rebase/push, remote CI,
publication or other-arc implementation. Preserve concurrent Arc08 work.
