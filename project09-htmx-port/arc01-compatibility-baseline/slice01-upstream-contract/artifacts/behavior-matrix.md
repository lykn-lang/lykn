# Behavior and upstream oracle inventory

Static inventory against htmx commit
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1` and npm `htmx-ext-sse@2.2.4`.
No upstream tests were executed.

Core runner config selects exactly `test/attributes/**/*.js` and
`test/core/**/*.js`: 50 configured JavaScript files (33 attribute, 17 core).
The pinned source checkout has 54 test JavaScript files total (four support JS
files outside those globs) and 68 manual HTML files. The configured 50 files
contain 862 ordinary `it(` registrations and one explicit skip at
`test/core/shadowdom.js:1013`: “scripts w/ src attribute are properly loaded”.
No `.only` declarations were found in that configured population. These counts
are source census, not test results. The runner HTML loads `src/htmx.js`,
chai/chai-dom/sinon/mock-socket and utility code. Package scripts declare lint,
types-check and Chromium runner; `test:all` adds Firefox and WebKit. None ran.

SSE npm package contains the package runtime, README and LICENSE, but omits test
sources. Its package metadata declares `mocha-chrome test/index.html`. The
matching official extension source/test receipt is commit
`82db5bce51d2a255f0bcc6b93da5dd35130a296d`: source is byte-identical to the
published package and downstream application script; the associated test file declares 28
`it(` cases and has no detected skip. Registry metadata reports a different
`gitHead` that could not be fetched. We do not claim commit ancestry or test
execution from that mismatch.

## Contract coverage matrix

Rows identify source declarations and primary test files. Named case examples
in the next section are individual test declarations read from source, not
results. Coverage remains open where the entire population has not been traced
back to each contract or where browser execution is required.

| Surface / contract | Source / declaration | Oracle population | Remaining evidence gap |
|---|---|---|---|
| Request verbs, URL/body encoding | `src/htmx.js`; `hx-get`, `hx-post`, `hx-put`, `hx-delete`, `hx-patch`; README and type `HttpVerb` | Attribute `hx-{get,post,put,delete,patch}`; core `{verbs,parameters,ajax}.js` | Map all 862 declarations to contracts and execute the subset relevant to downstream application query/form encoding. |
| Parameter and selector collection | `hx-include`, `hx-params`, `hx-vals`, `hx-vars`, `hx-select`, `hx-select-oob` | Matching attribute tests; core `parameters.js` | Selector edge cases and filter/serialization case trace. |
| Inheritance and extension opt-outs | `hx-inherit`, `hx-disinherit`, `hx-ext`; public extension contract in `.d.ts` | `hx-inherit.js`, `hx-disinherit.js`, `hx-ext.js`, core `extensions.js` | Enumerate precedence and config-disabled inheritance cases. |
| Trigger syntax and modifiers | `hx-trigger`; parser and typed `HtmxTriggerSpecification` | `hx-trigger.js`; core `tokenizer.js`, `events.js` | Static case list spans filters, `from` selectors, timers and queues; no browser results. |
| Swap, timing, OOB, preservation | `hx-swap`, `hx-swap-oob`, `hx-preserve`; typed `HtmxSwapSpecification` | `hx-swap.js`, `hx-swap-oob.js`, `hx-preserve.js`; core `extension-swap.js`, `regressions.js` | Map all nested/multiple target and settle lifecycle assertions; execute in a browser. |
| Targeting and partial response selection | `hx-target`, `hx-select`, `hx-partial` | Corresponding attribute files | `hx-partial` is version-specific. The consumer selects fixed fragment IDs. Trace exact version cases. |
| Request concurrency and abort | `hx-sync`, `htmx:abort`; request API | `hx-sync.js`; core `ajax.js`, `events.js` | Full queue/abort cases known by source, not executed. |
| Headers, request config, response status routing | `hx-headers`, `hx-request`, public `config.responseHandling`, request/response types | matching attribute files; core `headers.js`, `config.js`, `events.js` | Map status patterns and events/payloads against the downstream application's per-page tables. |
| Lifecycle events and callbacks | `htmx:*`, `HtmxResponseInfo`, `HtmxBeforeSwapDetails`, extension event API | core `events.js`, `api.js`, `extensions.js`, `regressions.js` | Full exported/runtime event payload inventory; event order and event-specific cancellation cases not executed. |
| History and private history | `hx-history`, `hx-history-elt`, history config/events | `hx-history.js`, `hx-history-elt.js`; core `api.js`, `events.js`, `regressions.js` | Browser storage failure, restore headers, cache-miss behavior and downstream application private-view profile. |
| Boosted navigation and URL state | `hx-boost`, `hx-push-url`, `hx-replace-url` | matching attribute files | The scanned templates exercise URL push. Boosted navigation remains in the upstream inventory. |
| Validation, prompts, disabled controls, indicators | matching attributes | `hx-confirm.js`, `hx-prompt.js`, `hx-disabled-elt.js`, `hx-indicator.js`; core `validation.js` | Test-case trace and consumer relevance; downstream application write controls add app-specific policies. |
| Security and constrained execution | eval/script checks, URL validation, `selfRequestsOnly`, disable selector | core `security.js`, `validation.js`, `config.js` | Explicit `allowEval` static source/config behavior needs its named test path traced; no execution under downstream application flags. |
| DOM contexts | DOM traversal and swap source | core `shadowdom.js`; configured Chromium tests | One src-script Shadow DOM case is explicitly skipped; browser matrix not run. |
| SSE connect, trigger, swap, messages, cleanup, close, reconnect | npm `sse.js`, README, package distribution; byte-matching official source commit | 28 declarations in matching `ext/sse.js`; fixture `index.html`, `util.js` | Map all 28 declarations to the extension contract; execute with a real browser/EventSource service. Registry gitHead ancestry remains unresolved. |

## Explicit source case oracles read

| Requirement | Declared oracle name(s) |
|---|---|
| Basic GET, form serialization, existing query, anchor | `hx-get.js`: “issues a GET request on click and swaps content”; “GET on form includes its own data by default”; “GET on form with existing parameters works properly”; “GET on form with anchor works properly”. |
| Trigger modifiers, selectors, event filtering and queue | `hx-trigger.js`: “changed modifier works along from clause with single input”; “once modifier works”; “parses spec strings”; “filters properly compound filter spec”; “from clause works with body selector”; “from clause works with document selector”; “event listeners on other elements are removed when an element is swapped out”; “consume prevents event propagation”; “delay delays the request”; “queue:all queues all requests”. |
| Request sync and cancellation | `hx-sync.js`: “can use drop strategy”; “defaults to the drop strategy”; “can use replace strategy”; “can use queue all strategy”; “can use queue last strategy”; “can use queue first strategy”; abort strategy variants; “can abort a request programmatically”. |
| OOB response handling | `hx-swap-oob.js`: multiple OOB swaps; nested swaps with `allowNestedOobSwaps` true/false; selector target matching; `htmx:oobErrorNoTarget`; special-character IDs; duplicate IDs. |
| Extension public boundary | `hx-ext.js`: simple extension invocation; extensions merged; comma lists; data-attribute form; namespaced trigger event; selector selection; ignored extension; inline swap and exception cases. |
| Downstream application policy config | `core/security.js`: cross-site egress allowed when `selfRequestsOnly` is false and rejected when true; URL rejection via `htmx:validateUrl`; disabled response script tags. `core/config.js` / `events.js` include config and event behaviors. The matrix's exact `allowEval` case remains to be traced before any execution claim. |
| SSE named events, selectors and triggers | matching commit `ext/sse.js`: “correctly subscribes to events”; “correctly behaves when ignored”; “handles basic sse triggering”; multiple trigger syntax; ignores unnamed/out-of-descendant events; naked `hx-trigger`. |
| SSE startup and cleanup | `ext/sse.js`: EventSource creation for `sse-connect`; initialization in swapped content; source close after node removal for trigger/swap listeners; removed-node listeners no longer fire. |
| SSE close and reconnect | `ext/sse.js`: named close event including nested/non-nested content; reconnection; retry timeout increases across attempts and resets after successful connection. |
| SSE swap and event lifecycle | `ext/sse.js`: swaps content; handles swapped-in content; child of `hx-ext="sse"`; `htmx:sseBeforeMessage` and cancellation; `htmx:sseMessage` after processing. |

## Reconciliation limits

Forward direction: broad contracts point to test populations and specific case
examples, or state an explicit next evidence step. Reverse direction: the
configured population denominator is 50 files / 862 ordinary registrations plus one explicit skip.
The full trace from each of those 862 registrations to a contract
is not complete; parameterized tests may also expand dynamically. The matching
SSE population is 1 test file / 28 lexical registrations. Neither test suite
was executed, and no browser behavior or pass/fail result is claimed.

`case-index.tsv` stores the exact source declaration line. Quoted test titles
are literal source strings retained to make the index reproducible; they are
not claims that the named behavior passed or that the test is a complete
contract. `test-file-behavior-map.md` is the reverse file-to-family map.
