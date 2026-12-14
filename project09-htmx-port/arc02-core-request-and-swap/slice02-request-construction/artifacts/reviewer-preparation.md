# Independent reviewer preparation: Slice02 and Slice03

Prepared by the independent Luna 6/high reviewer against pinned upstream
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1` (`src/htmx.js`). This is static
source preparation only: not an implementation review, browser receipt, or
acceptance finding. I did not inspect mutable Slice02 product files.

## Slice02 request-contract review

The issued Slice02 plan/ledger and the two Arc02 source-contract artifacts
faithfully bound the selected native form/request/status path. I found no hard
scope blocker. Preserve these execution nuances in the eventual row walk:

- Submitter priority comes from the remembered clicked submitter, not merely a
  `SubmitEvent.submitter` read. Its raw `formaction` and supported `formmethod`
  override the request path/verb (`src/htmx.js:4347–4364`); priority submitter
  name/value overrides ordinary form data (`3656–3706`). Drive the actual
  submit-button click and ensuing native submit.
- Successful-control extraction excludes unnamed/empty-name, disabled,
  disabled-fieldset, submit/button/image/reset/file controls and unchecked
  checkbox/radio values (`3505–3519`); multiple selects and repeated names are
  retained (`3525–3532,3556–3566,3575–3608`). Observe the exact received body;
  do not collapse repeated pairs in the receiver or observer.
- URL-mode methods default to GET and DELETE (`235`). The engine applies
  `encodeURIComponent` to each name/value, appends pairs to an existing query,
  strips the fragment from the request URL and sends `null` (`3715–3737,
  4562–4581,4693–4695`). Preserve raw bytes so `%20` versus `+` spelling is
  observable. POST/PUT/PATCH use the URLencoded body path; non-GET methods,
  including DELETE, get the URLencoded Content-Type unless FormData/multipart
  applies (`4482–4486,3875–3903`).
- `configRequest` receives the live requestConfig as detail. After dispatch,
  source rereads `path`, `verb`, `headers`, `parameters`, `errors`, and
  `useUrlParams` (`4522–4559`). However headers/content type and initial form
  values were constructed earlier using the original verb (`4482–4500`). A
  test that mutates verb should assert the actual reread behavior; do not imply
  this event recomputes verb-dependent headers or re-extracts controls.
- Cancellation phases differ materially: canceling `configRequest` exits
  before XHR open/send (`4541–4545`); canceling `beforeRequest` happens after
  open/header configuration but before send (`4590–4602,4674–4678`); the
  return from `beforeSend` is ignored and the request is sent (`4693–4695`). A
  canceled `beforeSwap` is post-response: it exits before `failed`/
  `successful` assignment and responseError dispatch, while normal XHR load
  completion continues (`4932–4947,5018–5021,4620–4629`).
- Selected default status handling is 204 no-swap/nonerror, other 2xx/3xx swap,
  and 4xx/5xx no-swap/error; unmatched statuses default to no-swap
  (`264–268,4791–4816`). `beforeSwap` still fires on no-swap. Accepted no-swap
  errors still take the error path; canceled error responses do not dispatch
  responseError. Keep those outcomes separate from request/pre-send
  cancellation.

No other contract correction is required before S02 implementation. The
planned real same-origin receiver, exact request-byte capture, and native
interaction provide a proportionate substrate. Broader trigger grammar,
inheritance, full validation, multipart/files, synchronization, and full
configuration parity remain explicitly outside this slice.

## Pinned ordinary swap, settlement and inserted-processing contract for S03

This is preparation for the next slice, not S02 work. It covers ordinary
in-band swaps and settlement only; OOB/partials, history, redirects, extension
host behavior, and full configuration remain in their owning scopes.

### Defaults and phase order

- Defaults are `innerHTML`, swap delay `0`, settle delay `20` ms; class names
  are `htmx-added`, `htmx-settling`, and `htmx-swapping`
  (`src/htmx.js:96–112,132–148`). `getSwapSpecification` starts from those
  values and parses `swap:`/`settle:` overrides (`3818–3838`). The timer is a
  lower bound subject to browser scheduling; compare order and a positive
  default interval, not an exact 20.000 ms wall-clock promise.
- For an accepted swap, response handling adds the swapping class to the
  selected target before invoking `swap` (`4961–4985`). `swap` performs the DOM
  change synchronously when delay is zero; it removes swapping, adds settling
  to the settle elements, and dispatches `afterSwap` before starting the
  settle phase (`1924–1953,2033–2045`). At settle time it runs queued tasks,
  removes settling, dispatches `afterSettle`, then resolves the phase
  (`2047–2075`). A nonzero swap delay defers that initial phase
  (`2104–2109`). No-swap response routes should not acquire swap/settle
  classes/events.
- For ordinary innerHTML, the target is the initial settle element
  (`3911–3913`). Newly inserted top-level element nodes receive `htmx-added`
  when inserted; text/comment nodes do not get load tasks
  (`1601–1610`). Existing target children are cleaned and removed after new
  nodes are inserted (`1774–1784`). The target then receives `afterSwap` and,
  after the settle delay/tasks, `afterSettle` (`2033–2057`).
- Settlement tasks remove `htmx-added`, process each inserted subtree so its
  native htmx attributes activate, apply focus handling, then emit `htmx:load`
  on that inserted top-level node (`1575–1581`). Processing scans the supplied
  node and eligible descendants, then initializes them (`3056–3079`). Prove
  inserted-control activation with a later real user click/change and a real
  receiver hit, after settlement; do not call `process` from the fixture to
  mask missing automatic inserted-content processing.

### Ordinary in-band style boundary

The pinned built-in `swapWithStyle` dispatches `none`, `outerHTML`,
`afterbegin`, `beforebegin`, `beforeend`, `afterend`, and `delete`; `innerHTML`
uses the standard insertion path, and an otherwise unrecognized style falls
back to configured default after extension lookup (`1774–1843`). `textContent`
is handled directly in `swap` (`1953–1961`). The S03 matrix should enumerate
only the styles it actually implements and observes; do not let a default
innerHTML pass imply the whole style set. Extension handling is not an
advertised contract unless a real extension host is separately approved.

### Proportionate genuine-browser evidence

Use pinned upstream and staged ESM with identical Lykn-authored markup and
responses; replay representative changed-style and inserted-control behavior
through the generated classic IIFE. A compact matrix can establish:

1. Default innerHTML: real response replaces target children; target event
   sequence is `afterSwap` before `afterSettle`; settling/add classes are
   present/removed in their source-defined phases; measured delay is positive
   and consistent with the configured 20 ms default within timer tolerance.
2. One non-default in-band style (or one independent case per style the plan
   commits to support) checks exact node placement/removal and event targets.
3. A response inserts a new htmx-native control. Its `htmx-added` phase ends at
   settlement, it is initialized by product settlement work, and a later
   native interaction makes exactly one real request without explicit
   reprocessing.

The `htmx-swapping` class is added and removed within the synchronous swap
phase, before public `afterSwap`; checking only event-time class state cannot
prove that transient class occurred. Use an actual browser `MutationObserver`
or another faithful native observation that records the class-attribute change
sequence. Do not infer it from final DOM or a hand-built simulated lifecycle.

Static source references above all resolve at the immutable upstream commit;
this note does not prescribe the final S03 denominator or implementation
architecture.

## Per-style lifecycle targets for the S03 matrix

Under the stated ordinary case (live target and live parent, no extension
claim, no exceptional DOM mutation), `makeSettleInfo(target)` begins with
`elts:[target]` (`3911–3913`). `swap` dispatches `afterSwap` and `afterSettle`
once for each element left in this array (`2033–2039,2047–2057`). The concrete
style path then determines which elements remain:

| Style | Final `settleInfo.elts` and count | Connected at lifecycle dispatch? | Observable route |
| --- | --- | --- | --- |
| `innerHTML` | `[target]`, one each | Yes; target is retained | Inserted children are inside target; events target the container, not each child. |
| `outerHTML` | Target is filtered out; each inserted top-level `Element` is appended, so one event per inserted element; zero if none | Replacements are connected; original target is removed before events | Put listeners on the live parent/document for replacement events. `BODY` is a special case and delegates to `innerHTML`, so it remains the one connected target. |
| `beforebegin` | `[target]`, one each | Yes | Inserted siblings do not become settle elements; lifecycle targets remain the original target. |
| `afterbegin` | `[target]`, one each | Yes | Lifecycle targets remain the original container. |
| `beforeend` | `[target]`, one each | Yes | Lifecycle targets remain the original container. |
| `afterend` | `[target]`, one each | Yes | Inserted siblings do not become settle elements; lifecycle targets remain the original target. |
| `delete` | `[target]`, one each | **No.** `swapDelete` cleans and removes target, but does not remove it from settleInfo | Attach a non-canceling native lifecycle listener directly to the original target before interaction. A document/parent listener will not see bubbling from a detached node. |
| `none` | `[target]`, one each | Yes | No DOM insertion/removal, but the normal swapping/settling classes and afterSwap/afterSettle events still run on target. |
| `textContent` | `[target]`, one each | Yes | Direct `target.textContent = content`; ordinary fragment insertion and `htmx-added`/load tasks are bypassed. |
| Unsupported style | If no extension handles it, follows configured default style. With default `innerHTML`, `[target]`, one each | Same as the selected fallback | The upstream extension hook can change behavior; only claim this fallback in a no-extension/default-innerHTML case. |

Source: style operations `swapOuterHTML`, `swapAfterBegin`, `swapBeforeBegin`,
`swapBeforeEnd`, `swapAfterEnd`, `swapDelete`, `swapInnerHTML` at
`src/htmx.js:1692–1784`; dispatch table and fallback at `1794–1843`; direct
textContent path at `1953–1961`; post-swap iteration at `2033–2057`.

For accurate event attribution, instrument ordinary native listeners without
dispatching synthetic lifecycle events. A stable document/parent listener sees
events from connected inserted replacements, while a direct listener attached
to the original target before action is necessary for `delete`'s detached
`afterSwap`/`afterSettle`. Record `event.target`, `event.currentTarget`,
`event.detail.elt` (when present), IDs and `isConnected` at callback time. The
upstream `triggerEvent` dispatches the event on each settle element; never infer
that a container event stands in for per-child events. `outerHTML` especially
differs from adjacent insertion styles: replacements become the event targets,
but before/after-begin/end styles keep the original target as event target.
