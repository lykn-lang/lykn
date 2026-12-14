# Independent S03 review — configuration and startup

Date: 2026-12-14
Source branch: `codex/project09-arc03-core-parity-verified`
Reviewed source: `57b91ad06525380c4a8bb2a841a5bc4360663f16`
S03 entry: `388ce36794c6cf5127f8db61d6faa3ad1a717d96`
Frozen upstream: `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`

## Verdict

I accept the six bounded S03 criteria, CS-01 through CS-06, at the scope in
the current ledger and crosswalk. This accepts S03's configuration/bootstrap
and ordinary wildcard increment; it does not accept the full Arc03 arc or
full-core denominator. Deferred policy consumers and APIs remain with their
named owners.

The final source tree is clean at the reviewed SHA. Root's exact final gates
pass on that SHA: no-dist `make test-suite` reports 1,662 tests and 76 steps;
canonical `make check` reports the same plus 482 documentation tests. Both
exit 0. The root receipt totals 128 native clicks across frozen attempts, eight
separately labeled programmatic DOM actions, and 100 final direct receiver-key
reads. These are attempts and observations, not 128 claimed passes. The
receipt preserves failed fixtures and corrected reruns separately.

## Criterion findings

### CS-01 — exact defaults and live mutable configuration

Accepted. At `da7f4c32`, I independently ran pinned `lykn build` and `lykn
dist` from an isolated archive, then checked and ran a compiled Lykn consumer
inside a fresh Deno workspace that resolved the actual generated
`@lykn/htmx` manifest export. The consumer compared the serialized config
against all 36 exact source defaults, verified named `config` and
`htmx.config` initially share the same plain object, and mutated the shared
object to confirm the mutation is visible through the default export. Deno's
resolved graph was consumer → staged `mod.js` → staged `runtime.js`; it used no
handwritten import-map bypass. A no-import Lykn control checked and ran with a
zero-dependency graph. A real Deno IIFE bundle from staged `browser.js` also
passed. The experimental-bundler and Lykn consumer unused-binding warnings
were retained.

The final `57b91ad0` diff from `da7f4c32` changes only the five
`examples/htmx/arc03-config` fixture files; runtime, module/browser entries,
package manifest, and README are byte-identical. Therefore the independently
generated package and bundle proof applies to the final product artifacts.
The final runtime reads the canonical `htmx.config` at its active request,
inheritance, disable and swap sites. The browser's second native request after
whole-object replacement verifies that runtime policy sees the new public
object. The documented Lykn-only named export intentionally remains on the
prior object after arbitrary external replacement.

### CS-02 — metadata merge, identity and startup ordering

Accepted. The final native packets establish:

- A truthy first metadata element creates a new plain object by shallow merge,
  keeps the old object and nested defaults intact, preserves an unknown key,
  and is used before initial process/style/load. A second metadata element does
  not override the first. The metadata-selected `outerHTML` policy changes the
  actual request swap and target-node identity.
- JSON `false`, `null`, `0`, missing metadata, and malformed JSON retain the
  existing config identity. A truthy `{}` replaces it. Malformed input logs
  one parse `SyntaxError` per runtime, continues startup and its request, and
  emits no eval-denial event.
- In same-runtime `mod.js` plus `browser.js` ESM, the before/after object and
  bootstrap identities agree across the public default, browser entry and
  named config export. The root ESM route leaves `window.htmx` absent.
- A later external whole-object assignment is observed separately: the first
  request inner-swaps into the original target, then the replacement object
  makes the second request use `outerHTML`; the ESM named binding is stale only
  after that external assignment.
- The late package import occurs after `window.load` at `readyState=complete`;
  it immediately produces BODY process/load events and a real one-request
  interaction. The interactive startup captures and BODY load ordering are
  separately recorded.

The provisional `1c6fd5e8` candidate is not credited for metadata: generated
`getMetaConfig()` discarded `JSON.parse` and returned `undefined`, so valid
metadata was skipped even though build, package defaults and Make passed.
That report remains attributed to its exact failed snapshot. The captured-result
repair at `da7f4c32` is independently visible in generated output and has
matching native truthy and falsy/malformed observations.

### CS-03 — indicator stylesheet policy

Accepted. Native DOM reads distinguish strict false (zero inserted styles)
from numeric zero (one exact default style). The custom route inserts one
style with configured indicator/request classes and the `arc03-nonce` nonce;
the default style remains present for missing/falsy/malformed metadata. Root
observed style count, text, nonce property and nonce-attribute presence.
Request indicator lifetime/counting remains S06.

### CS-04 — wildcard discovery, handler semantics and cleanup

Accepted for the 15 current ordinary declarations and the criterion's scoped
process/event behavior. The source map below distinguishes current native
evidence from later trigger/API owners. Root paired upstream, actual ESM, and
representative genuine classic behavior where identified. Programmatic
`CustomEvent` dispatch and detached-element `.click()` are separately labeled
from native browser clicks.

| Upstream `hx-on-wildcard.js` line | Assertion disposition |
| --- | --- |
| 11 click-only handler | Native click in upstream/ESM runs handler; zero requests. |
| 18 dash delimiter | Native click of `hx-on-click` runs the same handler; zero requests. |
| 25 configRequest parameter | Actual POST body contains `foo=bar`; response path completes. |
| 36 htmx dash spelling | Separate actual POST demonstrates `hx-on-htmx-config-request`. |
| 47 double-colon shorthand | Separate actual POST demonstrates `hx-on::config-request`. |
| 58 double-dash shorthand | Separate actual POST demonstrates `hx-on--config-request`. |
| 69 cancel configRequest | Native clicks leave original target unchanged and receiver count zero; the source assertion is cancellation outcome, not an unobserved default-prevented scalar. |
| 79 data prefix | `data-hx-on:...` is independently exercised; POST body is `foo=bar`. |
| 90 handler `this` | Projected identity is the actual request button. |
| 102 multiline object | Projected object retains `foo=true` and `bar=false`. |
| 116 multiple handlers | Multiline object and independent after-request handler both execute once. |
| 136 load trigger | Ordinary handler registration belongs here; load-trigger delivery is Slice11 under current arc v1.5, formerly referenced as S04 in the original prompt. No S03 delivery claim. |
| 143 revealed trigger | Ordinary handler registration belongs here; revealed delivery is Slice11 under current arc v1.5, formerly referenced as S04. No S03 delivery claim. |
| 150 deinitializes swapped content | Two real replacement requests activate each inserted handler once; detached old-element native method probes do not change the counter. |
| 176 allowEval false | Native click emits one evalDisallowedError, handler body remains unexecuted, and the ordinary request still succeeds. |
| 194 innerHTML replacement | Old `foo` and inserted `bar` handlers each run on their actual clicks; before-cleanup is recorded. |
| 222 handler cleanup after DOM update | Current witnesses cover stable `process` twice with one invocation, real custom-event listeners, replacement teardown and detached probes. The upstream body's exact `make(AnotherDiv)` plus public `htmx.trigger` sequence was not executed; retain that method-specific assertion for Slice09 rather than labeling the complete body a pass. |

The actual open-ShadowRoot button is processed in upstream, ESM and the
genuine classic bundle; its native click runs the handler, issues the real GET,
and updates the connected shadow target. A separate actual `DocumentFragment`
with nodeType 11 is processed after BODY startup but before append; the
`beforeProcessNode` event and disconnected state precede append, and no later
startup processing rescues it. After append the connected action's native click
runs the handler and real request. Reprocessing stable nodes does not duplicate
the handler. Root's custom events were programmatic DOM `CustomEvent` dispatch,
not the unavailable public `htmx.trigger` call.

### CS-05 — dynamic evaluation and disable guards

Accepted. The static own and ancestor-disabled cases each had one native click,
zero requests and no author-body mutation. Dynamic own and ancestor sequences
each had two native clicks: the first real request completed and incremented
the handler; the observer then confirmed the actual button or ancestor carried
`hx-disable`; the second click caused no additional request or handler
increment. Source and generated code retain upstream guard order: live
`allowEval` is checked before the inner disabled guard. The false-allowEval
route separately emits the expected error event without running code. This
does not claim an exploit proof or a general evaluation API.

### CS-06 — package, startup and assertion ownership

Accepted at its written scope. Independent package/build evidence above is
retained to final because the only later source changes are fixture changes.
The exact final root no-dist and canonical gates pass. Actual native requests
also exercise the current default inner swap, metadata-selected outer swap,
target identity and insertion/load processing. Existing accepted S01/S02
behavior is retained only with its exact source input and applicability: S03
changes canonical config reads and adds wildcard processing, while S02
query/inheritance helpers themselves are unchanged; the S03 paired routes
prove default and replaced config policy through the live request path.

The 22 assigned case records are mapped above and below; this is not a claim
that all 22 upstream declaration bodies were executed identically or that the
full Arc03 denominator is closed. Exact public `htmx.on/off/trigger` assertions
and private `getMetaConfig` return assertion from `internals.js:212` remain
Slice09. All 11 `config.js` responseHandling cases remain Slice07. Ordinary
load/revealed delivery at lines136/143 is Slice11 after ordinary trigger
Slice04. Full core reconciliation remains open.

| Additional upstream record | Assertion disposition |
| --- | --- |
| `security.js:173` own static disable | Native click; zero GET and no handler effect. |
| `security.js:180` ancestor static disable | Native click; zero GET and no handler effect. |
| `security.js:188` own dynamic disable | Success first click, disable actual owner, second click no effect or request; intermediate state retained. |
| `security.js:201` ancestor dynamic disable | Success first click, disable actual ancestor, second click no effect or request; intermediate state retained. |
| `internals.js:212` absent meta | Real absent-metadata startup retains the config object; direct private-function return assertion stays Slice09. |

The frozen population here is 17 wildcard declarations + four security
declarations + one private metadata case (22 records). The source catalog's
36 configuration keys are not 36 policy implementations: responseHandling and
all other consumers outside this slice retain their assigned owners. The
Arc03 denominator remains 862 ordinary declarations plus one explicit skip
across 50 files; SSE28 is tracked separately in Arc04.

## Failures and limits preserved

- `1c6fd5e8`: all 36 defaults and preliminary Make passed, but the emitted
  metadata helper discarded its parsed value. No metadata behavior is carried
  forward from that candidate.
- An early `(kernel:= htmx ...)` attempt compiled to a strict comparison and
  left `htmx` null; replacing it with one ordinary `bind htmx` fixed the actual
  source issue. No compiler defect is inferred.
- `74ab0828`: browser observer forms shadowed the static/dynamic guard result
  branches; receiver counts alone did not prove suppression. Successful
  `8fbb9b4e` guard receipts supersede those assertions while retaining the
  failed attempt.
- `85e20574`: fragment insertion before BODY processing could be rescued by
  normal startup and is not fragment evidence.
- `b2e06708`: duplicate `driver` declarations made actual browser drivers fail
  to parse. Bare `deno check` exited 0, but actual browser bundling failed and
  root saw the browser syntax error. Corrected `57b91ad0` sources were bundled
  successfully; no generated JS was hand-edited.
- The exact public `htmx.trigger` call in case222, load/revealed trigger
  delivery, `internals.js:212` direct private API assertion, responseHandling,
  event/extension APIs and the wider Arc03 core remain explicit future work.

## Independent evidence provenance

My independent `da7f4c32` archive and generated package work is under
`/private/tmp/lykn-p09-a03-review-s03-da7-1EBVtO`: real CLI build/dist,
generated-manifest workspace consumer, no-import control, exact serialized
defaults, named/default object identity and mutation, Deno graph checks, and
genuine browser IIFE. Exact staged hashes were runtime
`d849eb581378f7d4f1c7e77d9ba10f143c72ae2d76db0e83372116a587ac806d`, mod
`89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`, browser
`8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b`, and
genuine IIFE
`ec9a666318c67f135f1be73d68307849ad43e40156f441c670529607f5d003c7`.
The generated-manifest consumer's `deno info` graph resolved only consumer →
staged `mod.js` → `runtime.js`; no-import had zero dependencies and a graph
containing only its own output. Pinned Deno `check` and `run` passed for both.
The Lykn consumer compile retained one `unused binding 'expected'` warning.
The `da7f4c32` → final `57b91ad0` path diff is exactly the five Lykn fixture
files listed above; no package input changed. Root's primary native/gate record
is the separately owned
`artifacts/root-ui-receipts.md` at SHA
`456d5ea83a7522143c02c085fdcafcc901de76e9026ba985b9e4802345c890f9`.
