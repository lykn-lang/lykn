# Generator rest parameters in checked formal projection

[Delivery 21](../cc-prompt-iteration21.md) continues TB-02 from
published release `c04a4660ccdf5e906ecc0884c2e096b47074105c`.
Luna 6 High implemented the native and public routes. The candidate is
`3243dd68cc74b948f7c1da0a285377236ad87116` with tree
`293fb1916f389d4a2711bd53b45fb11fbd8303bb`.

Earlier defaults can edit the visible `arguments` object while
the source rest parameter still receives the original extra values.
Checked projection now captures those original values before any user
initializer runs and initializes the live rest binding after the earlier
source formals. Earlier defaults still see the rest binding's temporal
dead zone. Default closures and the generator body share the rest
binding after setup, including writes and rebinding on either side.

The original generator owns the call and resume, with the same receiver,
arity and prototype. Rest is a fresh dense array, including an own entry
for explicit `undefined`. The existing protected own-property operation
creates it without invoking inherited descriptor getters, numeric
setters or iteration. Checked rest element and selected-parent guards
run on first resume. The public compiler change has a byte-identical
embedded mirror.

A nested array rest keeps its original iterator when checked projection
can inspect the selected parent outside that iterator. The release
baseline wrongly accepted a string at such an `:array` or `:object`
boundary. The new checked path reports the mismatch at first resume.
Stripped output runs the original parameter pattern without these guards.

TB-02 remains open for generator discard staging, owned formal/body
redeclarations, typed projection through iteration and unproved
binding roles. Wider composition and guidance remain in TB-04.

## Independent acceptance

Sol 6.1 High reviewed the exact clean commit. Fresh `make check`
passed on its first attempt. It covered 2,173 Rust tests in 59 groups,
1,754 JS and Lykn tests with 91 steps, and 486 documentation tests.
Six cold M6 populations and 20 byte comparisons passed. DD-37 measured
75,662 gzip bytes against the 81,920-byte gate.

The independent replay compared 40 Source attempts and 20 native kernel
JSON transports. Source produced 32 expected traces, four duplicate
binding SyntaxErrors and four rejected `arguments` bindings. Kernel
transport produced 16 expected traces, two duplicate binding
SyntaxErrors and two rejected `arguments` bindings. It included original
rest values after argument repair in an earlier getter, external live
rebinding, and both immediate and escaped rest TDZ. The public/browser
and fragment suite passed two tests with two steps. From an empty Deno
cache, the focused transport test passed with 56 module executions across
14 fixtures, two compiler modes and two execution routes. The packet
retains the reviewer's corrected duplicate-binding fixture alongside its
first authoring attempt.

GitHub verified the independently accepted repair on
`codex/adt-typed-boundaries-14`. The published `release/0.6.x`
tip is `c04a4660`.
[Accepted task commit](https://github.com/lykn-lang/lykn/commit/3243dd68cc74b948f7c1da0a285377236ad87116)

## Replay evidence

The [replay packet](generator-rest-replay.tar.gz) contains 1,348 files
with SHA-256
`52e88626a09c1a44758a3d7436d441536e771fac7976a281d2ca535cc65e50dd`.
All packaged files matched byte-for-byte after extraction. Start at
`cdc/review.md` for the exact commands, inputs, outputs and acceptance
rows. The packet includes the cold-cache inventory and omits the
downloaded cache payload. It also preserves the release mechanism
witnesses and implementation receipts.
