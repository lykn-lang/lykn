# Iteration09 final `make check` shadow-warning diagnosis

Date: 2026-12-18. CRC read-only source/emission review; no patch, test, server,
protocol or browser action.

## Exact gate and source state

Final source HEAD is `d0fc91e26bccb57dc633d8caab341cd01812b205`, tree
`11c293975bb440ac773114d7e4e4ae82dbe296bb`, clean. The full `make check`
session29164 exited2. Saved stdout SHA-256 is
`a2786ff6650e5880160889554c42360c8254c746c36667dfc4a740f728159f72` and
stderr SHA-256 is
`3ac0c78befc6ffe674c154aee49f3bba1acb46a55d28c7b42338032714eb4049`.
The Lykn lint gate reported two shadowing warnings as fatal: inner `page-url`
at `response-server.lykn:360` shadows the outer binding at352; inner `nonce`
at361 shadows outer354. The lint output identifies no other error in this
gate; this record does not infer that unrun gates passed.

Exact source `examples/htmx-v4-host/fixture/response-server.lykn` SHA-256
`d313c5f33af67f8e94fcc1ca8c41dd50e950c9264092a21e360fb7ed13c5fd3d`;
normal emitted server `target/lykn/build/htmx-v4-host/response-server.js`
SHA-256 `92fc0a2023b0bbde4057fcd40180582a522b04907ba62e7faf871ede98b55bad`.

## Source cause and narrow proposal

In `handle-application`, the outer `page-url` is parsed once from
`entry:hxCurrentUrl` at352; outer `mode`/`nonce` are read from that same URL at
353–354. The synchronous `expected-case?` validity check is at356. Only when
it succeeds does the branch redundantly parse the same `entry:hxCurrentUrl`
again as an inner `page-url` at360 and read an inner `nonce` at361, then store
that nonce at364. Normal emission preserves the same two scopes at JS370–374
and379–382.

Static source review supports deleting just those two inner binds and keeping
the existing `accepted-applications:set` value reference to outer `nonce`.
The URL source is the same immutable string in the same `entry`; the page URL
and nonce are only read; `expected-case?` and its URL validation are
synchronous and do not mutate `entry`; there is no `await` or asynchronous
interleave between validation and the accepted branch. The reparse therefore
produces the same page URL and the same nonce string. This removes only a
redundant URL allocation/rebinding and the two lint shadows. Renaming inner
bindings instead would retain needless work. This is a proposal only; CRC did
not change source or authorize new scope.

## Existing evidence applicability and next gates

The four-mode native matrix remains valid retained evidence for the unchanged
browser behavior: each valid application traverses this branch, but both old
and proposed code set `accepted-applications` from the same run's exact
`entry:hxCurrentUrl` nonce. No status, response body, event, target, ACK
progress, page input or runtime behavior depends on whether that identical
value was parsed a second time. This is static semantic applicability, not a
fresh execution under the changed source hash. The existing real IAB notes and
final raw HTTP captures stay distinct and retain their original run identity.

The real protocol run's invalid method/type/current-URL app requests return
422 at the failed `valid` branch before the two inner binds; ACK controls use
`handle-ack`, and health/receipt routes are separate. Those negative witnesses
are unaffected by this deletion. The protocol run's valid application request
and the four-mode valid requests do enter the branch; their stored nonce is
statically identical, so the old positive evidence can be retained only by
this explicit semantic argument, not relabeled as rerun evidence. Unchanged
protocol, reader, route inputs and root bytes remain identified in the existing
guard manifests.

If an Operator authorizes this narrowly scoped cleanup, the affected next
checks are: focused Lykn check/lint/compile/build of `response-server.lykn`,
inspection of the full emitted `handleApplication` chain and map nonce use,
then the required final exact-tree `make check` once. The passing four-mode
browser matrix and protocol negatives need no replay on this source-only
equivalent change; retain old commits, outputs, primary notes and raw captures
without replacing their provenance. The failed `make check` itself remains a
real final-gate failure until a new authorized candidate passes. All eight S3
RFs stay OPEN; the approved two-sentinel correction does not authorize this
additional server-source edit.
