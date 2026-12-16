# S03 ordinary swap and settlement — proposed closing report

CC proposes all SW-01–05 pass at exact source
`b1c16c1c27cc9656d3dd2fb7a31ed8cba28501ff`. The fresh independent reviewer
passes SW-01–05 and Arc02 CR-01–05 at b1; CDC accepts the technical slice and
arc. CDC is committing the closing ledger, retro and evidence metadata
separately from this CC attestation.

## Proposed row dispositions

| Row | Proposed result | Evidence and limit |
| --- | --- | --- |
| SW-01 | Pass | Root compared fifteen named style/timing cases × upstream/ESM (30 native actions), including single/multiple outerHTML, detached delete, configured fallback, all four adjacent placements, none and textContent; empty outerHTML was verified separately. Final classic afterend and three-mode composite also passed. `BODY` outerHTML is source-only: dispatch delegates to innerHTML; no direct BODY case was run. |
| SW-02 | Pass | Native MutationObserver reconstructed class transitions from `attributeOldValue`, and actual event callbacks captured phase classes/targets. 30ms explicit and modifier-only swap, default 20ms settle and zero settle matched upstream ordering with observed positive/tolerant intervals. Empty/none phases were distinguished from accepted no-swap. |
| SW-03 | Pass | Three real self-target form POST→outerHTML replacement→settled inserted form→native GET sequences passed in upstream, ESM and classic. The inserted control was processed by settlement without a post-insertion fixture `process` call. Each POST and follow-up GET counted once. The observer exposed an inter-stage marker only after the replacement's afterSettle. |
| SW-04 | Pass | At b1, root reports clean no-dist `make test-suite` and canonical `make check`: 1662 tests/76 steps; canonical check also covered 482 docs, Rust, build, lint, citation and remaining gates; both exit0 and clean. Root directly verified the staged ESM and served actual classic IIFE hashes, HTTP200 JavaScript MIME, and package-backed native interactions. Normal selected-CLI `build` and `dist` completed before the final IIFE bundle. Independent final package reproduction passed generated-name Deno workspace export consumption, no-import/core graphs, and the true IIFE. |
| SW-05 | Pass | Root's final whole-arc batch reran affected form/config/status/cancellation cases and the three-mode multi-step flow at b1. Root reports 16 action keys, 15 requests and one zero-request cancellation; six served hashes matched. The independent final whole-arc reviewer and CDC rowwalk pass CR-01–05. |

## Exact source and toolchain

Implementation started after accepted S02 predecessor
`880cb7289aacf26875c759b7d074eeb075345b3d`; the bounded S03 intake had begun
at `5fe51453ab4f331346213474f062495091d86ed4`. S03 source snapshots were
`c1b9d87ead9bbd26aa33ca249a059fe2d6a7f510` (runtime/style engine),
`5460bf82e42a041c93c8d2d2e3a1155146b4b1c3` (matrix/observer),
`113e0e3f0b06841961cd0e2e6018da4a1f2bc7d2` (distinct single/multiple outer
payloads), `599efb5e38f7b58a4d281a5eac925155bc82a44a` (empty and composite
routes), and final `b1c16c1c27cc9656d3dd2fb7a31ed8cba28501ff` (README and
distinct connected-ancestor identity). Product changes are in
`lib/htmx/runtime.lykn` and `test/fixtures/htmx-browser/` in source worktree
`.worktrees/project09-arc02-core`, branch
`codex/project09-arc02-core-request-swap`.

The selected Lykn CLI was `/private/tmp/lykn-p09-a02-toolchain.MPvGlT/target/debug/lykn`,
SHA `a925ff8b51e11e9d25a47af216f7f082d2941c9d16d6e84a0541cef8dfd749eb`;
Deno2.9.6 was `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, SHA
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`. Exact
runtime/mod/browser hashes were
`5d38e7e30c124d46eeba8fd96f164e216cb38dbf4465af92fede942bf8e2a9ae`,
`89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`, and
`8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b`. The
actual staged browser IIFE was built with Deno's contributor-only bundler,
verified as an IIFE with no top-level imports/exports, and served at HTTP200
with hash `1e53971428ed7a45d8b0b4547fb861b92b54fd8d38b3b4ddd10b30085bc1782f`.
The bundled tool emitted its experimental-warning; there were no generated
package edits. Exact asset batches and root's raw observations are preserved in
[`reproduction.md`](reproduction.md) and [`root-ui-receipts.md`](root-ui-receipts.md).

## Explicit boundaries and handoffs

- Pinned upstream's initial BODY-only `htmx:load` startup event was absent from
  this candidate; inserted `htmx:load` was observed before afterSettle. Retain
  startup-event parity as an Arc03 follow-up.
- Matching-ID `attributesToSettle` preservation for class/style/width/height,
  full title/focus/scroll behavior, extended modifiers, OOB/partials/history,
  redirects, extension hosts, broader configuration, SSE, published typings,
  licensing/release, and whole-core/downstream application acceptance remain outside S03.
- `BODY` outerHTML's delegation to innerHTML was checked in pinned source and
  candidate source; direct BODY behavior remains source-only, not browser-proven.
- S03 evidence alone does not establish the whole arc: Arc02 closes through
  the separately recorded final composition review and CDC ledger acceptance.
  Project obligations and downstream Arc03/04/05/07/08 handoffs remain open.
