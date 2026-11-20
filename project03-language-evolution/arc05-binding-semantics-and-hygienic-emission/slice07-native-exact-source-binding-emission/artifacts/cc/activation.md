# CC activation assignment receipt

Root transcribed the Luna 6 High CC's readback after activation intake.
Issued prompt `cc-prompt-iteration02.md` is at planning `0e7fb5a4`.
CC checked the clean source pin `44b158c9` and tree `86ccf22d`, read
the active prompt, slice plan, ledger, activation design and entire
independent refinement report, then inspected the live writer and
planner for the retained condition finding.

CC's readback places the plan after completion marker finalization and
before protected validation, host invocation materialization and reference
lowering. The classifier's pre-strip Source root decisions use exact
lexical identity. Finalized kernel host checks use physical JavaScript
names. The plan mirrors actual writer slots, derives edits from stable
paths and finishes structural rewrites before collecting host anchors.
The remaining assignment includes opaque/eval diagnostics, member data,
stable exports and DTS, private generated undefined values, actual
kernel-JSON consumers and native package gates.

CC reports the one-operand plain `if` control passed in local focused
proof. A false foreign condition skips the following console call.
Raw direct codegen does not dispatch a literal `kernel:if` atom as
the canonical native classified form. The escaped spelling still
needs the native CLI witness. The zero-operand inert case stays distinct.
No final source pin or NI acceptance is asserted here.

## In-progress native interop checks

At the uncommitted activation candidate, CC reports an actual native CLI
test rejects `box[someName|0]` when a live free `someName` forces
the visible parameter `some-name` to move. The diagnostic reports the
Source span, suggests structural `get`, and leaves no output artifact.
The structural control executes as `[1,41]`; the quoted bracket key
control executes as `[1,0,33]`. The focused writer test distinguishes a
no-conflict direct eval from one that would see a renamed local.

The prior focused sweep had seven passes and one obsolete negative:
`while` had become implemented, so it could no longer witness an
unsupported writer role. CC replaced that interim witness with `break`
and reran the individual case successfully.

The next focused sweep passed nine tests. The near-binding opaque
control now executes as `[0,7,7]`, with a same-key outer binding
renamed and the nearer observed binding unchanged. A disjoint-scope
writer control also passes. CC reports that this version still
coallocates distinct declarations of the same raw spelling, so a rename
forced in one function may still affect a different function. Root
requested per-identity allocation with explicit coupling only when the
writer requires shared spelling. CC reports the allocation now uses
binding IDs and explicitly couples distinct parameter and default-body
bindings where JavaScript depends on the shared spelling. The nine
planner tests pass after the change. Module, label and other outstanding
role coverage remains in progress. CC still owns the source checkout
and build.

CC added explicit JavaScript declaration constraints for parameter names
against direct body declarations and for catch parameters against direct
catch-body lexical declarations. The same-key parameter and direct body
constant test executes and reads the parameter value `41`. Exact-free
callees that emit `eval` also participate in the ambiguity check, even
when a differently spelled declaration would have captured the callee
before allocation. CC's focused witnesses include escaped
`\u0065val`, a live no-conflict eval, and a forced conflict with
`eval!`.

The native emitter now carries a private marker for its generated
`undefined` values. CC tested actual emitter and writer output for
an empty-body Source function with a parameter named `undefined`.
The generated JavaScript uses `return void 0;`, and Deno prints
`undefined`. User atoms still participate in ordinary exact binding
lookup. In the unshadowed control the generated fallback keeps its
ordinary spelling. The independent native CLI and serialized consumer
checks still await the immutable candidate.

CC ran native `.lyk` compile and check on
`(const Reflect! 1) (kernel:= Reflect:apply 9)`. Both reject the
write to the free protected `Reflect.apply` slot. The paired
`(const Reflect 1)` input passes both entrypoints. A first
attempt to reach JS-backed `lykn test` discovered zero tests
because the file name missed the test convention. With
`foreign_test.lyk` the launcher reached its stale-binary guard.
Selecting the current `LYKN_BIN` then reached actual preflight,
which rejected the protected write and reported the DD-58 kernel-only
validation failure. The integration test now selects
`CARGO_BIN_EXE_lykn` to exercise the intended binary.

The earlier lower-level probe used prefixed `kernel:const` and
`(kernel:= (kernel:get Reflect "apply") 9)`. It returned `Ok`,
and does not establish the behavior of the valid kernel fixture.
The corrected classifier-level input uses bare `const` with
`(kernel:set! Reflect:apply 9)` and distinguishes the free and
bound roots as intended. CC continues to own live source and build.

The durable test-runner assertion now uses `lykn test --compile-only`
and a test-owned output directory. It reaches the same kernel-only
classification preflight as the normal test command. The same focused
test run also passed the native bare and escaped one-operand `if`
controls and a raw `.lyk` callable witness.

The first export witnesses exercised an unchanged inline declaration
and a renamed local with an explicit public alias. The stronger test
forced the exported binding itself to move and found an ABI mismatch:
Source lowered an exported binding to a declaration followed by
`(export (names some-name))`. The draft renamed the local and its
public shorthand, while the declaration file still used `someName`.
CC is repairing the shorthand export and checking actual post-import
updates. The early inline and alias witnesses do not settle that check.

CC reports the strengthened test now compiles both modules, checks the
original JavaScript and declaration-file export name, and observes the
same exported cell change from `41` to `42` through the importer.

The actual `--kernel-json` public-writer consumer is still red in the
next checkpoint. It prints `[1,2]\n[ 40 ] 41\n` instead of
`[1,2]\n41 41\n`. The genuine early array form works and the bare
callback alias still invokes the function. The bound `array` call is
redispatched as array construction after serialization discards its
private resolution tag. The plain-kernel spelling repair is in progress.

## Candidate handoff

Luna 6 High pinned `62229a8c85aaff332dd7249ebf995747f2976082`,
tree `cd8cc2da37e4b01d36218e9e1e301c0db789fd05`. Parent
`44b158c9`. The checkout was clean on `codex/qualified-adt-core`
at transfer. The seven paths are the existing CLI
`generated_name_hygiene.rs` test, and `ast/sexpr.rs`,
`classifier/mod.rs`, `emitter/forms.rs`, `emitter/mod.rs`,
`emitter/runtime_names.rs`, and `protected_host.rs` in the language
crate. The actual message contains both co-author lines with an
intervening blank. `git interpret-trailers --parse` sees only
the final Billo line. Preserve the observed commit unchanged.

The final CC focused suites passed planner 17/17, emitter 7/7,
protected-host unit 18/18, CLI generated-name 11/11, and CLI
protected-host 4/4. Formatting and diff checks returned zero.
The standalone transport fixture now passes through native
`--kernel-json` and the actual public writer with
`[1,2]\n41 41\n`. It retains the genuine array form, callback alias
and local array and lambda calls. The repair prefers a same-physical
inert spelling when it can retain the JavaScript name. A first
opaque-plus-callable fixture accidentally used the callable
`array` again as the output constructor and recursed. The corrected
control exercises an opaque index and return values `41` and `40`.
The strengthened forced-rename test observed the exported cell via
an importer and checked the original name in the declaration file.

The canonical `make check` passed dependency and cited-path checks
(64 documents and 601 historical citations) and built the release
binary. It stopped in Clippy on five needless range loops in
`runtime_names.rs` at 583, 715, 808, 929 and 942, a let-and-return
at 2316–2329, and a single-element loop at 2539. A separate
`make test` was interrupted at root's request to enable independent
defect reproduction. It returned 130 after the 99 CLI library tests
passed, while CLI main tests were beginning. Both logs are failed or
incomplete for aggregate acceptance. Full corpus, docs, materialized
consumer and size proof remain pending.

All seven NI rows remain open. The independent review records the
defects that block acceptance on this pin.
