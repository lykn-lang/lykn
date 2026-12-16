# Runtime skip call sites (static source only)

The eight call sites are separate from the two lexical `it.skip` declarations
and from the 1,846 lexical declaration denominator. The source query is
`v4-runtime-skip-query.txt`; full enclosing bodies were read in the pinned
release tree. A skip call does not establish that a test was executed or
skipped in a particular run.

| Runtime call site | Enclosing case ID and title | Condition/reason | Owner and re-entry |
|---|---|---|---|
| `test/tests/end2end/basic-history.js:378` | `test/tests/end2end/basic-history.js:377` — “boosted back restores content, then the browser restores scroll” | `!hasNavigationAPI`; enclosing binding at `:361` requires `typeof Navigation === 'function'` and excludes user-agent strings containing Firefox/. | Arc09 history/browser coverage. Re-enter on an explicitly supported browser with Navigation API and non-Firefox UA; otherwise retain as environment-limited case. |
| `test/tests/end2end/basic-history.js:405` | `test/tests/end2end/basic-history.js:404` — “back returns to the latest scroll position after re-scrolling” | Same `hasNavigationAPI` predicate. | Arc09 history/browser coverage, same re-entry. |
| `test/tests/end2end/basic-history.js:439` | `test/tests/end2end/basic-history.js:438` — “back to an entry created by an anchor jump still restores content” | Same `hasNavigationAPI` predicate. | Arc09 history/browser coverage, same re-entry. |
| `test/tests/end2end/basic-history.js:472` | `test/tests/end2end/basic-history.js:471` — “restores horizontal scroll as well” | Same `hasNavigationAPI` predicate. | Arc09 history/browser coverage, same re-entry. |
| `test/tests/end2end/basic-history.js:505` | `test/tests/end2end/basic-history.js:504` — “ignores hash-only traversal” | Same `hasNavigationAPI` predicate. | Arc09 history/browser coverage, same re-entry. |
| `test/tests/unit/swap.js:274` | `test/tests/unit/swap.js:273` — “triggers CSS transitions during swap” | Unconditional `this.skip()`; inline source comment says it fails on Firefox. | Arc09 transition delivery/browser coverage. Re-enter only with a supported, meaningful browser oracle; do not count as an executed pass. |
| `test/tests/unit/swap.js:385` | `test/tests/unit/swap.js:383` — “triggers view transition events with transition:true” | Conditional `this.skip()` plus return when `document.startViewTransition` is absent. | Arc09 view-transition contract. Re-enter in a browser exposing the API; otherwise keep capability gap. |
| `test/tests/unit/ajax.js:208` | `test/tests/unit/ajax.js:207` — “ajax works with no options (defaults to body)” | Unconditional `this.skip()`; inline source comment says it would replace the body and remove the test runner UI. | Arc09 public `ajax` body-target behavior. Re-enter in a separate browser page/fixture whose body replacement cannot destroy the runner. |

The first five are conditional on one shared Navigation API/non-Firefox
predicate, the view-transition case is separately feature-conditional, and
the CSS-transition and body-replacement cases skip unconditionally. Thus the
eight runtime sites comprise six conditional and two unconditional call sites.
The separate lexical skips are `it.skip` at
`test/tests/attributes/hx-get.js:19` (“GET does not include surrounding data by
default”) and `test/tests/end2end/basic-history.js:149` (“should use innerHTML
swap when restoring history even if default swap is none”). They remain exactly
two declaration skips and have not been promoted to runtime outcomes.
