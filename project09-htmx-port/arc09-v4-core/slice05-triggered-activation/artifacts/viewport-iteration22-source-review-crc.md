# Iteration 22 source/emission review — CRC

## Disposition

**Blocked; do not release the served graph or native matrix.** This is a
read-only review of the frozen candidate at `8962135d71f1649ce8ccf03eec04c46b12ed92ff`
(`d7b5ecd2d8aff83981b4024d54831035895d345d`, parent `47efa831`). The assigned
source worktree is clean. Exact reviewed host bytes are
`trigger-viewport-host.lykn` SHA-256
`61521d31a3e46955040f8f72f1a550980337cb73cbc26a2d32d3961b050fb37e` and normal
emitted `trigger-viewport-host.js` SHA-256
`4fd5393707c81c881850f11516a9e49730196458b21dfd0e9512060fa209a145`.
Reviewed prelude source/emission are
`b6c357afac87893a17735e52364ba94d374f60089530738d9b45a55deaca5c54` /
`817a90c247cfd21f10cd2c9abcbfe8bb51dc69e14d3bd260ba8b730009127f35`.

## Findings

1. **P1 — readiness rejects before the initial observer join can finish.**
   `pause` takes one `:number milliseconds` argument in source lines 89–95.
   `wait-ready` calls `(pause state 25)` at source line 382. The exact normal
   emission defines `pause(milliseconds)` at lines 193–199, with a generated
   number type guard at 194–196, and calls `await pause(state, 25)` at line
   529. When any readiness condition remains false, `pause` rejects because
   its first argument is the state object; no timer is scheduled. The
   activation promise then reaches the installed unhandled-rejection failure
   handler. This prevents readiness and Start for a reachable, expected
   asynchronous join. This is a source/emission finding; no native run was
   launched, so no browser result is claimed.

2. **Required request-phase evidence is incomplete for the configured body.**
   Pinned upstream `src/htmx.js` lines 1808–1831 constructs a native
   `FormData`; the selected HTML buttons are unnamed and outside forms, and
   the GET path at lines 523–539 later sets the same request body's value to
   `null`. The prelude stores the config body reference at lines 147–152, but
   records only `typeof` at line 167. The host likewise records only
   `typeof ctx.request.body` at line 976. Neither checks `instanceof FormData`
   nor that its entries are empty. The later before-request null check is
   present, but it does not supply the missing config-phase native-type and
   emptiness assertions. This is an evidence gap against the issued request
   phase addendum, not a claim that upstream constructs the wrong body.

3. **Required phase identity checks do not cover the actual target Element or
   phase-specific source Element.** Pinned upstream resolves `ctx.target` to an
   Element before config at `src/htmx.js` lines 418–421. The prelude's saved
   context at lines 147–152 omits `ctx.target`; its phase records at lines
   157–171 contain target IDs only. The host's config record at lines 974–978
   records the event target ID, and the host phase checks at lines 726–790 do
   not compare a saved target Element across phases. A same-ID replacement is
   therefore indistinguishable from the original target.

   The prelude also records `sameSource` and `sourceId` at each phase (lines
   157–164), but host finalization does not assert the phase-specific source
   contract. It checks the final source ID, and checks the final request event
   endpoint is `document` for cleanup. It does not assert original source
   ownership through config/before-request/before-response/after-request,
   rebind to the cleanup region at after-swap/finally, or ordinary-source
   continuity at each phase; it does not assert the saved config source ref is
   the retained cleanup owner. The prelude already retains those refs, so the
   missing checks are in-scope host predicates under the request phase
   addendum.

## Static case/source review

The HTML/source/program map was read against the issued nine-case contract:

- `threshold-crossing`: measured quarter geometry and 0/1 intermediate branch,
  with two mandatory full positives.
- `default-threshold`: one positive, then paired quiet checks around quarter
  and re-entry.
- `signed-root-margin`: three distinct roots/owners, exact margins and
  expected top positions.
- `delegated-target`: page-scrolls owner while the actual observed target
  remains clipped, then admits target-in.
- `first-entry`: one geometry change, one or two distinct direct target events
  and matching application pairs; product batch identity remains explicitly
  unmeasured.
- `revealed`, `intersect-repeat`, `intersect-once`: separate re-entry and
  once-listener event/application expectations.
- `cleanup-connected-target`: real region response removes owner while the
  observed target/root remain; later passive re-entry requires no second
  product event/config/request.

Static path/oracle mapping is coherent apart from the findings above. The
native matrix remains unrun, so none of the nine programs is reported as
browser-passed. The complete backend protocol's earlier accepted evidence
does not cure these host startup or request-phase proof gaps. Copied-root and
served-graph review were not performed because the frozen source candidate is
blocked.

## Review limits

Read the full frozen host, prelude, index, server and protocol sources, the
three entry sources, and normal emitted host/prelude outputs; inspected pinned
upstream request construction/target resolution and intersect/revealed
dispatch paths. This review did not edit source, run gates, launch a server,
or operate a browser. No native result, served-copy result or package
readiness is claimed.
