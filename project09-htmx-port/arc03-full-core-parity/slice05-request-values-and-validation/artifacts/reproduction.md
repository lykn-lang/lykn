# Slice05 CC reproduction record (C1 finite packet in progress)

## Scope and retained intake

C1 follows the issued `cc-prompt-iteration04.md` and the authorized markup-only
correction in `cc-prompt-iteration06.md`. The source lease is the canonical
worktree `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc03-core`, branch
`codex/project09-arc03-core-parity-values-verified`. Product source is unchanged
from `0d15c309a1c6a841217eadf50820cb053d563db9`; the latest fixture-only
correction is `1429f94103d9eca22afb4cffcf1a0010694c53e4` (parent
`daff71b8ba2eacd4aa2db2f4ffbfb02b682448f9`). No source branch merge or external
action is authorized.

Retained C intake covers upstream `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`
validation cases 15 and `hx-request` cases 2, plus `parameters.js` 203, 220,
231, 337, 365, 392 and the called validation/collector/multipart/request
helpers. The implementation follows native `willValidate`, check/report
validity and form submission, source-ordered FormData collection, actual XHR
options and actual browser FormData. The implementation-specific timeout and
failure lifecycle remains Slice06-owned. C2 source cases `hx-confirm` 7 and
`hx-prompt` 2 were read but are not executed by this C1 packet.

## Source and fixture changes

Product changes are limited to `lib/htmx/runtime.lykn` and the truthful
`lib/htmx/README.md`, committed at `405c44f4`, `e13a0ada`, and `0d15c309`.
These implement the C1 validation/error collection, native multipart path,
`hx-request` credentials/timeout/noHeaders and method-parameter behavior.
The static `hx-include` root guard accepts only actual Element, Document and
DocumentFragment/ShadowRoot roots. No unsupported-root negative input was
created. A real valid Element-root control is present in the fixture.

The five Lykn modules under `examples/htmx/arc03-validation/` were first
committed in `daff71b8`. The exact upstream `test/core/validation.js:55`
reference run then revealed that the adapted `type=button` plus form
`hx-trigger=click` request happened before submitter tracking: it produced no
request for `formnovalidate`. Iteration06 preserved that failure and changed
only the form markup in `cases.lykn`: it now uses the source-default form
submit trigger and an actual `type=submit formnovalidate` button. This is
`1429f941`; no runtime, runner, denominator, or other fixture change was made.
The first corrected run is now complete. Root reports 25/25 checks passed on
upstream, ESM and classic, with identical vectors. The prior 24/25 upstream
failure remains preserved below; it is the reason for iteration06, not a
candidate failure.

The runner currently declares 25 subchecks per page and 19 receiver keys per
mode (17 expected sends; the report-only and prevent-report keys remain zero).
One root-controlled native `Run validation witnesses` click is planned for each
of upstream, ESM and classic. The runner itself makes 27 real programmatic DOM
clicks per mode: 17 owner clicks inside `request-result`, plus 10 direct
clicks for invalid/report probes. It also calls the Run button's real `focus()`
twice per mode to capture report-focus effects. The page's native root click,
these programmatic clicks and the two focus calls are distinct inputs.

Original/source-shaped checks include required, pattern, custom validity,
checkbox/radio, noValidate, formNoValidate, indirect form, hx-validate,
validation event/halt ordering, first-error report focus and prevented first
report; noHeaders and actual XHR options; actual named File/enctype/blank
filename multipart; and DELETE body/query method configuration. Disclosed
adaptations are the ordinary native listener for the upstream Hyperscript hook
at validation.js:141, a valid Element-root include regression, a separate
native FORM-enctype multipart control, and the native GET limitation at
parameters.js:203. For GET, the runner records actual `useUrlParams=false` and
observes that the browser omits the GET body; it does not claim a mock-XHR body
assertion as native wire evidence. `parameters.js:392`'s imperative ajax caller
remains Slice09-owned; this C1 run addresses native File collection only.

## Pinned commands and output identity

Pinned CLI: `/private/tmp/lykn-p09-a03-tools.eZbgXx/lykn`
(SHA256 `419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034`);
pinned Deno 2.9.6: `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`; real cached
esbuild inputs: `/private/tmp/lykn-htmx-baseline.nAtBUK1S/bundler-preflight/deno-cache`.
The full five-module fixture compile and the corrected cases-only compile both
exited 0. The CLI emitted unused-binding warnings for server and runner helper
bindings (including nested-use helpers); no compile error remained. `lykn
build` exited 0. The first sandboxed `lykn dist` write was denied; the identical
pinned command under the already authorized managed escalation exited 0 and
staged the package. Genuine classic IIFE generation used:

```sh
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno bundle --no-config --no-remote --platform browser --format iife target/lykn/dist/htmx/browser.js -o target/lykn/s05-c1-validation/htmx.iife.js
```

The staged product inputs are unchanged by the fixture-only commits:

| Asset | SHA256 |
| --- | --- |
| `mod.js` | `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc` |
| `browser.js` | `8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b` |
| `runtime.js` | `ac02cae565a42128f4c882d7854657918e96caca68c0a9b0faa997b57a463c51` |
| adapter-derived `classic.js` | `5070416d9cc69adc4e2bbb102830649bf188249602a7670dcc990ce8085f92ea` |
| pinned `upstream.js` | `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717` |

The corrected HTTP server runs from the assigned source worktree at
`target/lykn/s05-c1-validation`; its owned process is PID 65110, exec session
5763. All nine actual HTTP assets returned success and were hashed. Only the
corrected `cases.js` differs from the preceding frozen candidate: SHA256
`196eb0fe1e8032e4f439ded3894bd83677cf4d20f0fdc59ad98bb0da200f1b8d`. The
remaining served fixture assets are runner `59bedccb76f0f1f1e6d869d82202b6cd107db71b0004cc3e53824b0d25b44a51`, driver ESM
`4c77ac2cb0fde946a068c568a1c0c19d97c0d8519e2f6c3291b568c78f420d7d`, and
driver global `c4df83a0b1f27cb816e9f01cace4c07f4ea2e986089a9efa7b0f892a250801fd`.

From isolated scratch `/private/tmp/lykn-p09-s05-1429f941`, the full concrete-
reload ESM graph bundled five real modules and the global graph bundled three;
there were no externalized runner/case/package dependencies. The output hashes
were `5a341838b797118627b54d68a3579214b18e37ef84e72d2c8f24b32639083809` (ESM)
and `8c3921014452a586531162edb742ed9cba6801c09c24373cd93e42553f1c6e6e`
(global). Exact command URLs and the complete served manifest are retained in
the root-owned receipt at the source SHA listed below. After root released the
browser lease, I stopped only this listener with normal SIGINT (exit 130); port
8118 is free and the source worktree remained clean at `1429f941`.

## Retained first reference failure and remaining evidence

Root's first upstream run on exact `daff71b8` was 24/25, not the initial
misstated 24 total. Only `validation-formnovalidate` failed; the other 24
passed. Across all three modes, root read all 57 terminal keys: upstream had
16 requests; both report-only keys stayed zero; all 38 unvisited ESM/classic
keys stayed zero. Root preserved the actual DOM receipt and raw histories.
This first run is not candidate evidence and is not erased by iteration06.

Root ran one native `Run validation witnesses` click per mode, upstream first,
then ESM and classic. All 25 checks passed in each mode. The 57 mode-qualified
receiver keys were read at zero before the run and reconciled after: each mode
sent exactly 17 requests (14 POST, one GET and two DELETE); the two report-only
keys remained zero. Root reports all nine served assets byte-identical in
postflight and no captured console errors. The run IDs were
`s05-1429f941-validation-upstream-01`,
`s05-1429f941-validation-esm-01` and
`s05-1429f941-validation-global-01`. The root-owned detailed receipt is
`artifacts/root-ui-receipts.md`, SHA256
`657192f84ae1595bf8c99f58b1e32d9da27b3393632b8de819ff2976b67b7491`.

Root also reports exact-candidate absent-dist `make test-suite` passed
1,662 tests / 76 steps and canonical `make check` passed with 482 documentation
checks, both exit 0 and clean. These checks apply to the exact candidate
runtime and fixture tree at 1429f941. Earlier actual package staging and
adapter-IIFE hashes remain applicable by unchanged runtime and stage inputs;
this record does not claim a fresh generated-manifest consumer beyond the
separate root evidence.

Native and repository-gate evidence is complete for this bounded packet, but
independent review and the CDC reconciliation are still distinct. All RV-01
through RV-06 ledger rows remain open.
A remains 68 primary declarations; B remains 49; C2's seven confirm and two
prompt declarations remain pending; C1 does not close the remaining C/mixed
allocations or complete the 143-row source map. Public values, proxy/coercion,
all include/params rows and B expression/header rows stay in their assigned
owners.

The in-app browser's actual pinned-upstream `prompt() is not supported.` result
is documented in [native-prompt-blocker.md](native-prompt-blocker.md) and its
root receipt. The browser bridge did expose and accept a native confirm in a
separate upstream-only readiness check, but no C2 candidate was run and native
prompt acceptance remains blocked. No variant, browser substitution, built-in
override or invented result is permitted. The finite C1 packet is the bounded
work authorized before a durable hold; it is not full Slice05 completion.

Root-owned current receipt: `artifacts/root-ui-receipts.md`, SHA256
`657192f84ae1595bf8c99f58b1e32d9da27b3393632b8de819ff2976b67b7491`. Independent review is
owned by `artifacts/reviewer-report.md`; CDC owns the map, verification and
retrospective. CC does not claim those independent findings.
