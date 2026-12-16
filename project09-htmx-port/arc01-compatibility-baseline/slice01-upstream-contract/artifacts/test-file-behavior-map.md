# Test-file to behavior-family map

This is the reverse map for [`case-index.tsv`](case-index.tsv). Its rows assign
every declaration in the selected source files to a behavior family. The path
and line in the case index resolve forward to exactly one row here. Grouping is
by upstream test source topic; it does not attest each assertion's complete
contract or result. Core source is commit
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`; SSE tests are from the official
byte-matching source commit `82db5bce51d2a255f0bcc6b93da5dd35130a296d`.

## Core configured runner population: 33 attribute files

| Test file | Behavior family |
|---|---|
| `test/attributes/hx-boost.js` | Boosted navigation, link/form behavior and partial response handling |
| `test/attributes/hx-confirm.js` | Confirmation lifecycle and cancellation |
| `test/attributes/hx-delete.js` | DELETE verb and request response behavior |
| `test/attributes/hx-disabled-elt.js` | Disable/enable request-associated elements |
| `test/attributes/hx-disinherit.js` | Explicit inheritance opt-outs |
| `test/attributes/hx-ext.js` | Extension selection, composition, dispatch and swap hooks |
| `test/attributes/hx-get.js` | GET requests, form values, query encoding and anchors |
| `test/attributes/hx-headers.js` | Header values, inheritance, configuration and request mutation |
| `test/attributes/hx-history-elt.js` | History element selection and snapshots |
| `test/attributes/hx-history.js` | History push/cache/restore, exclusions and storage settings |
| `test/attributes/hx-include.js` | Additional request-value source selectors |
| `test/attributes/hx-indicator.js` | Request-indicator lifecycle/classes |
| `test/attributes/hx-inherit.js` | Inherited attributes and precedence |
| `test/attributes/hx-on-wildcard.js` | Declarative wildcard event handlers |
| `test/attributes/hx-params.js` | Include/exclude/none request parameter filters |
| `test/attributes/hx-partial.js` | Partial response handling and parsing |
| `test/attributes/hx-patch.js` | PATCH verb behavior |
| `test/attributes/hx-post.js` | POST requests, forms and response handling |
| `test/attributes/hx-preserve.js` | Preserve elements across swap |
| `test/attributes/hx-prompt.js` | Prompt values and cancellation |
| `test/attributes/hx-push-url.js` | History push URL behavior |
| `test/attributes/hx-put.js` | PUT verb behavior |
| `test/attributes/hx-replace-url.js` | History replacement URL behavior |
| `test/attributes/hx-request.js` | Request credentials, timeout and request options |
| `test/attributes/hx-select-oob.js` | Select specific out-of-band response fragments |
| `test/attributes/hx-select.js` | Select response fragment for normal swap |
| `test/attributes/hx-swap-oob.js` | Out-of-band swap targets, nesting, modes and cleanup |
| `test/attributes/hx-swap.js` | Swap styles, modifiers, timing and lifecycle |
| `test/attributes/hx-sync.js` | Request synchronization, queue policies and abort |
| `test/attributes/hx-target.js` | Target selector forms and invalid targets |
| `test/attributes/hx-trigger.js` | Trigger grammar, selectors, modifiers, filters, queue and polling |
| `test/attributes/hx-vals.js` | Explicit request values and inheritance |
| `test/attributes/hx-vars.js` | Legacy variable values and request expression values |

## Core configured runner population: 17 core files

| Test file | Behavior family |
|---|---|
| `test/core/ajax.js` | Ajax/request lifecycle, abort, timeout and response pipeline |
| `test/core/api.js` | Public API and helper contract |
| `test/core/class-cleanup.js` | Indicator/request/swap class cleanup |
| `test/core/config.js` | Configuration defaults and overrides |
| `test/core/events.js` | Event dispatch, details, ordering and cancellation |
| `test/core/extension-swap.js` | Extension-owned swap behavior and event integration |
| `test/core/extensions.js` | Extension callbacks, API and error containment |
| `test/core/headers.js` | Request headers and response status handling |
| `test/core/internals.js` | Internal helpers and exposed internals |
| `test/core/parameters.js` | Parameter collection, filtering and encoding |
| `test/core/perf.js` | Performance/scaling scenarios |
| `test/core/regressions.js` | Version-specific regression behavior |
| `test/core/security.js` | URL/origin policy, disabled behavior, script handling |
| `test/core/shadowdom.js` | Shadow DOM traversal/events/swaps; one src-script case skipped |
| `test/core/tokenizer.js` | Trigger/attribute expression tokenization |
| `test/core/validation.js` | Native/custom form validation and events |
| `test/core/verbs.js` | Request verb configuration and methods |

## SSE matching source population: 1 file

| Test file | Behavior family |
|---|---|
| `src/sse/test/ext/sse.js` (copied as `ext/sse.js` in the evidence scratch) | SSE event subscription, named triggers, EventSource startup, swapped content, close lifecycle, reconnect/retry timing, swap delivery and SSE event cancellation |

All 862 ordinary core case declarations plus one explicit skipped case resolve
through the 50 core rows; the 28 SSE declarations resolve through the SSE row.
The declaration index records source line, making each entry auditable against
the pinned source checkout. A family label is a navigation aid and explicit
contract grouping; individual behavior can cross families and requires later
human-reviewed assertion coverage.
