# Bounded generator iterator typed-discard assignment

Start from released `90c0a9a6`, using the recorded Luna 6 High CC
and Sol 6.1 High CDC. Read the repository AGENTS, Lykn skill,
and applicable Rust, JavaScript/Deno and testing guidance.
Use Lykn for evidence helpers and shell for direct calls and file
lifecycle. Preserve first attempts in ignored `target/`. Root owns
commits and remotes.

Compose the existing one-selection generator projection from
[D24](../slice10-typed-boundary-prerequisites/artifacts/generator-iterator-projection-delivery.md)
and the private discard transport from
[D22](../slice10-typed-boundary-prerequisites/artifacts/generator-discard-delivery.md).
Admit at most one explicit typed positional discard in the one
fixed crossed array, before or after one static typed parent whose
leaf object is nonempty and flat. Apply the same proved geometry in
the admitted named and anonymous sync and async generator routes.
Preserve type checks, receiver, arguments, original generator
instance and effect phase. A bare array elision advances without
reading a value. Explicit `:any _` reads the value without a
resume guard. Typed discards remain private and diagnostics name
`_`. The exact discarded value and selected parent must reach the
existing guard when needed. Setup and close occur during the call,
and explicit return or cancellation before first resume skips the
guards and body. Guard order follows the original formal pattern.

Keep the engine's iteration, getter, exhaustion and close/error
semantics. Preserve original stripped reads and failure identities.
Retain prior opaque, strict, collision and body-overlap holds.
Hold two selections combined with a typed discard, multiple
discards, typed property discards, defaults/rest in the crossed
formal, and broader iterator geometry. Keep D28 named synchronous
two-selection behavior and D27/D29 ordinary and selected-clause
admission. No grammar, API or runtime dependency changes.

Prefer reuse of the existing generator frame identity transfer.
Native should retain the private completion marker through setup
and guard restoration. If using the existing live generator setup
for this geometry, retain the iterator body's stricter overlap
boundary and call the existing setter setup, preserving its original
initializer kinds. Public should opt in only on the one-selection
generator path and retain the existing per-occurrence discard
filtering. Keep canonical and embedded helpers byte-identical.

Use a shared instrumented Lykn fixture under `test/fixtures/`
with visible call-versus-resume effects, checked and stripped
comparators, one positional numeric discard on either side of
selection, explicit any versus elision, invalid discard and parent,
throw and close precedence, receiver and cancel. Include async
resume/return and an adjacent two-selection-plus-discard hold.
Use existing public/browser suites and actual native/KJSON transport
population. Preserve old test and step expectations where unchanged.
Independently run canonical `make check`, six M6 populations with
20 byte comparisons, an initially empty-cache actual transport,
DD-37, and focused real native/public/browser/KJSON and embedded
replays. Report scope and exact evidence, including how named and
async cases discriminate setup effects from first-resume effects.

Native owns Rust and Rust transport coverage; public owns the
canonical/mirrored JS helper, shared Lykn fixture and public tests.
Coordinate prospective traces and counts. Preserve narrow source
scope and return leases before independent acceptance.
