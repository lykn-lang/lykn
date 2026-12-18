# Iteration03 control-oracle clarifications

2026-12-18. Companion to the preserved continuation prompt committed at 13b31a45.
These source-grounded details were resolved during initial control authoring,
before any residual candidate freeze or browser release. They do not change
product scope or charge a third review return; actual count stays 2/5. Runtime
a445de4b/emitted4777917f remains frozen, now committed in interim source
af8012d6d7400c8b18eb999a21af94732ae58549. All eight RFs remain open. Root alone
operates IAB. CC records the clarifications in its changed-input intake.

## Real cleanup and listener removal

Pinned upstream b3ad39a9 `src/htmx.js:1007–1023` ordinarily removes actual DOM
listeners and the power marker but retains `_htmx` and its listener/triggerSpec
arrays. Original `src/ext/hx-sse.js:348–364` separately closes once and deletes
`_htmx.sse`. Array emptiness is not a cross-mode native oracle. Preserve actual
node/cache/connection identity, removed marker and observed close separately.

A detached submit-button click may never submit its form. Even a real click on
a click-powered detached node cannot establish listener removal by zero ingress:
core `__handleTriggerEvent` at474 and the candidate's corresponding function both
return immediately when the source is disconnected. A bookkeeping array check
also does not establish actual native listener removal.

Binding same-case discriminator, explicitly confirmed by root: first observe
actual removal, original SSE close, original detached-source internal finally,
document-fallback DOM finally and settled restoration. Then reattach the exact
saved click-powered node without `process`, force, reinitialization or a live
processing observer. Expose actual `isConnected===true`, absent power marker and
same `_htmx` reference. Its actual native click must increment a separate
non-htmx click witness while authoritative application-attempt delta stays zero.
A leaked htmx listener on this connected node would reach the real request path.
Keep the earlier detached state as an intermediate observation rather than
claiming the node remains detached at terminal. This changes no production code.

## Actual rejection observation

Both real cores suppress ordinary AbortError events. Status text or finally
alone cannot establish the actual native error name. Root approved an
observation-only before-request wrapper around the exact already-bound `ctx.fetch`:
forward the identical original function, receiver and arguments to real transport,
record its actual rejected error object/name, then rethrow that same object.
Never fabricate a response or substitute transport. Without this observation,
qualify the result as actual no-Response/finally/signal evidence and leave the
rejection-name claim open. Ownership-promise rejection remains a separate case.

## Counter and mode-specific observations

- Exclude only exact known static/control method+path tuples from the attempted
  application counter. Unknown or wrong-method attempts must remain visible.
- Upstream has 15 real init API fields; the candidate finite cut exposes 4. Check
  same cached API reference across two successful real registrations in each
  mode, while keeping key inventories mode-qualified and all15 owners explicit.
- A reserved built-in style can succeed natively upstream and produce the
  candidate's explicit unsupported-style error. Require no custom-handler call
  in both, and declare exact mode-specific expected outcomes before release;
  this is not a full-style parity claim.
- `ctx.status` away from issuing guards retarget/reselect/reswap and swap. It
  does not suppress the independent finally HX-Trigger path. Do not create a
  blanket all-header-effects-suppressed oracle.

All authored fixture/helper/protocol/validator/JSON/command logic remains surface
Lykn. No Python execution or exception, handwritten JS/Node/Ruby/Fennel/shell
program logic, mocks/fake transport/host or second implementation is authorized.
Actual tool inspection, native DOM/HTTP, compiler output and direct filesystem/
CLI lifecycle remain the permitted substrates. Existing prompt/gate/stop and
no-publication/no-integration rules remain unchanged.
