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

## C2 iteration07 intake and implementation boundary

Iteration07 resumes original C2 on clean source `1429f941`; the approved
iteration06 formnovalidate-only correction and finite C1 packet remain intact.
The new source allowlist is only `lib/htmx/runtime.lykn`,
`lib/htmx/README.md`, and the five new Lykn modules in
`examples/htmx/arc03-dialogs/`. I re-read the complete immutable upstream
`hx-confirm.js` seven bodies, `hx-prompt.js` two bodies, `getHeaders`, and the
`issueAjaxRequest` path from live/target/submitter checks through confirmation,
prompt, headers and input collection. I also checked current `request`,
`get-request-headers`, `trigger-event`, `invoke-trigger-action`, README's
incomplete-dialog statement, the C remaining-batch contract and the actual
native-prompt blocker approval addendum. The compiler remains audited CLI
419ea3e from opening compiler `fede5999`; no compiler change is in scope.

Source order retained for the private route: validate connected element and
target; resolve submitter path/method; emit cancelable `htmx:confirm` before
path normalization, headers or collection; if not canceled, run native prompt
when inherited `hx-prompt` is truthy, then emit cancelable `htmx:prompt`; null
or event veto stops before config/send, while empty string is accepted; then
run native confirmation unless the callback's strict skip flag is true; finally
merge headers and collect values. `issueRequest` re-enters the same helper with
the original triggering Event and same `etc` object; it does not create a
second request engine. `getHeaders` adds literal `HX-Prompt` whenever the
response is not `undefined`, including empty string, after `hx-headers` merge.
No partial sync/queue/XHR-lock implementation is added; that full interaction
stays Slice06-owned. Public `htmx.on/off` method-call obligations remain Slice09;
native listeners here observe the underlying event semantics as an explicit
adaptation.

Root must prove the pinned upstream prompt lane on its authorized real
prompt-capable browser before any candidate prompt controls run. Candidate
prompt controls then use that permitted browser, upstream before ESM/classic;
all other C2 confirmation checks remain in the in-app browser. Existing
in-app `prompt() is not supported.` evidence and the prior hold remain true.
No fake dialog results, built-in replacements, alternate unapproved browser,
Python or handwritten JS are used. This is original C2 scope, not a reset of
the existing 2/5 corrective count. No source edits or C2 acceptance are claimed
by this intake note.

## C2 candidate packet preparation

The C2 product candidate is source commit `4d3cca7aba5a88c2a0b23488155bdf72a0160d22`;
the five Lykn dialog fixture modules are commit
`b8c2fc92c2770f9393381104c924b20fd734e6bf`. The product route preserves the
actual triggering Event and `etc` identity when `issueRequest` re-enters the
private request helper. Its strict `undefined` and `null` branches were checked
in emitted output. The prompt header is defined only when a response exists,
so an accepted empty string produces an own `HX-Prompt` field with empty value.
The fixture has bounded receipt states: `afterRequest` records
`response-seen-awaiting-origin`; only the subsequent real `/counts` read marks
`response-complete`, while a positive origin count without a response reaches
the bounded three-second `response-swap-deadline` state.

The original nine upstream declarations are represented individually:

| Original test | Candidate control and native disposition | Expected request |
| --- | --- | --- |
| `hx-confirm` accepted | `confirm-accepted`; Accept | 1 |
| `hx-confirm` canceled | `confirm-cancelled`; Dismiss | 0 |
| `hx-confirm` question text | `confirm-question`; Dismiss after inspecting question | 0 |
| `hx-confirm` handler calls `issueRequest()` | `confirm-handler-issue`; Accept; disclosed additional accepted-send branch beyond the source's callability assertion | 1 |
| `hx-confirm` event question | `confirm-event-question`; Dismiss | 0 |
| `hx-confirm` handler calls `issueRequest(true)` | `confirm-skip-native`; no dialog | 1 |
| `hx-confirm` absent | `confirm-no-attribute`; no dialog | 1 |
| `hx-prompt` value enters request header | `prompt-header`; enter literal `foo` | 1 |
| `hx-prompt` canceled | `prompt-cancelled`; Dismiss | 0 |

Two separately named controls supplement those nine declarations: `prompt-empty`
accepts the native empty string and checks an own empty `HX-Prompt`; `prompt-veto`
accepts its native prompt then exercises the real cancelable `htmx:prompt`
listener and expects no send. A prompt-capable browser is required for the
candidate prompt controls. Root owns the frozen browser packet and must first
prove the pinned upstream prompt lane; candidate prompt acceptance is still
pending. No native action has been performed or accepted in this record.

Pinned compile, package staging and concrete-reload HTTP graph preflights are
currently green: five ESM modules and three global modules linked with no
externals; the nine current served assets matched their local hashes. Bundle
SHA256 values were `e999b1bcef8f39fbd874219ae1b26af6a3fa4955092ad6daeae801e87c0d69c0`
(ESM) and `d494a1409f4aaa3cc07f4c54ee6b89efa376c470df4db83ea29f4c67a315bb67`
(global). The frozen native packet uses separate confirm and prompt run IDs,
11 receiver keys per run, and one root-controlled click per selected control;
the fixture itself performs zero clicks and zero focus calls. These preflights
establish source compilation, served-file identity and complete graph linking,
not dialog behavior or candidate acceptance. Historical compile diagnostics
and their source repairs remain in the work record; they were not runtime
trials or corrections to a frozen browser packet.

## B08 request-value census packet

Iteration08 is active on the unchanged C2 source base `b8c2fc92` and product
commit `f417026e1d07245e9d16c6db7d3b95260e7d1348`. That product commit changes
only `runtime.lykn` and the truthful HTMX README: it appends literal
`org.htmx.cache-buster` after filtering for configured strict lowercase GET,
using the actual target id or source `|| "true"`; it moves empty/null path
fallback to the current URL until after value collection/filtering and just
before request-options. The confirm event still sees raw path. Pinned runtime
compilation succeeded with existing unused-binding warnings. Emitted output
shows filter → cache-buster → path fallback → request-options. The exact
product was built and staged with the real CLI; its staged package hashes and
genuine adapter IIFE match root's recorded inputs.

The five new Lykn fixture modules are committed at
`1e1c932d4519bd885a925e758b5c2fefdc0b8442`, exactly the authorized
`arc03-expression-census/{cases,server,runner,driver-esm,driver-global}.lykn`
scope. The catalog contains all49 original declarations (26 vals, 11 vars,
12 headers) plus three GET cache-buster cases: 52 keys and 51 expected sends
per mode. `vals-330` is the single zero-send case; it retains the actual
10-millisecond delay and cancels the real delayed configRequest after capturing
the triggering Event, target id and parameter. Each row records source path/line,
actual body pairs and headers, event/error fields, DOM completion and origin
history. The server's Lykn `/snapshot` derives all52 keys from the same case
catalog and actual receiver state. Its upstream preflight returned 52 zero rows.
There have been no B browser actions in this record yet.

The full immutable upstream bodies and relevant helpers were read. Source traps
retained include vals48's harmless `window.foo()` data; vals318/330 real Event;
vals368 dataset with only source `data-i1`; actual evalDisallowedError at
vals272/295 and vars155 (whose literal body uses `hx-vals`); and headers69/139
body `i1=test` with independent custom header `i1=best`. The headers69/139 body
correction comes from iteration13 and is included in the first fixture commit;
the other ten header bodies are empty. GET88 has no cache value; GET105 has
id-less target `true`; GET122 has target id `foo`. The fixture provides one
root-controlled Run then 52 actual programmatic clicks, with zero fixture
focus calls.

### Preserved preflight failure and repair

The first full concrete-reload ESM5 and global3 bundles both reached the actual
served runner and failed before any browser action. The original uncommitted
Lykn callback excerpt was:

```lykn
(set! window:foo (fn () (obj :v1 "test" :v2 42)))
```

Pinned CLI419ea emitted an unparenthesized object literal as a function body.
The actual linker diagnostic from both graphs was:

```text
error: SyntaxError: Expected ';', '}' or <eof>
211 |     window.foo = () => { v1: "test", v2: 42 };
    |                                        ~
    at http://127.0.0.1:8118/runner.js:211:40
error: bundling failed
```

This is a Lykn emission/graph preflight failure, not a browser behavior trial
or a compiler change. The callback now returns the object through a native call
expression:

```lykn
(set! window:foo (fn () (Object:assign (obj) (obj :v1 "test" :v2 42))))
```

Both full graphs subsequently linked with no externals: ESM5 SHA256
`1ec88fcd4069b0e257e66c61d1c0d8c331a082b752c42e6328c3d8cf79b4c780` and
global3 `0d510bb520bc4aa30d78a7e99661fb2d0b4f5469b481374f956bf68cdca984c7`.
The nine served assets matched local bytes: runner
`40dd67d141027fb8a4866c7a8b40f7594394c44d9ce9137953b7ea44b51349c3`, cases
`49380c8fc0b162892ebb626b8f74db459edbe56fb558a8ffd18fea221e8a51c7`, ESM
driver `7588a55fd3fb1711c768182e77bd30207e129a8c5066c6396113f3844cc3715f`,
global driver `cf00b3813e5fd448667db21de1e1fe73b2fabf7854e80c40e85bfc7da9f66563`,
mod `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`,
browser `8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b`,
runtime `ea8fee65a70160caee5a8e3a10a1bbbf3f021a22f6228577e875c5db0216ec82`,
genuine IIFE `d7fb3d53c56c8c02f5fa68e9d5abc596c9e45c23cc8cf3ce63a98c206afe9138`,
and pinned upstream `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.

Root owns the frozen native packet at exact fixture pin `1e1c932d`, with one
Run per mode. All runs are in-app. The actual native prompt limitation remains
isolated: pinned in-app prompt again reported `prompt() is not supported.` with
no modal and empty receiver history. No prompt override, outside browser or
retry is authorized. Four unvisited prompt keys per mode (two original
declarations and two controls) remain unexecuted, not prompt evidence. A and
mixed assertions retain their existing allocation; no RV row closes from this
preflight.

## Root result after B08 browser packet

The root-owned in-app packet used
`s05-b08-1e1c-upstream-01`, `s05-b08-1e1c-esm-01` and
`s05-b08-1e1c-global-01`. Each mode completed 52/52 source cases and root read
all156 initially zero keys plus all156 terminal per-case histories. There were
51 actual requests per mode: 48 POST expression/header cases and three GET
cache controls; vals330 was the sole zero in each mode. For headers69/139 the
actual POST field was `i1=test` and independent custom header `i1=best`. The GET
cache parameter was absent at88, `true` for the id-less target at105 and `foo`
at122. The eval-disallowed bodies each emitted one expected event and no added
value fields; upstream logged the three expected diagnostics, while ESM/classic
had no warnings or errors.

The in-page `case.passed` predicate does not compare `actualMethod`. Root
independently matched actual method in every raw receiver history; the POST/GET
split and total request count above come from those histories rather than an
assumed in-page assertion. Native event listeners stand in for the source
public `htmx.on/off` callers, so those API09 method assertions remain open.
Raw mode snapshots/assets are at
`/private/tmp/lykn-p09-s05-confirm.YuNSdd/b08-native/`; the root receipt records
the corresponding terminal manifest hashes.

The earlier seven original confirmation declarations passed in the in-app
upstream, ESM and classic packet. The four unvisited prompt keys per mode (two
original cases plus the two controls) remain unexecuted. The Operator's current
direction is all-in-app; the fresh pinned upstream prompt call again reported
`prompt() is not supported.`, with no modal or origin request. No prompt
override, outside-browser action or retry is authorized. Prompt acceptance
remains open, but does not block independently runnable A, B or remaining mixed
work. All six RV ledger rows remain open pending the complete source map,
independent review and exact final gates.
