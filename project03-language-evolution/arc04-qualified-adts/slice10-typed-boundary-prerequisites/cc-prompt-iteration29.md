# S10 delivery 29, a typed positional discard in the winning clause

Continue TB-02 on `codex/adt-typed-boundaries-21` in
`.worktrees/contract-predicate-lowering` once the exact D27 rebase
`5c53f3f7721961c0f46778e9b4232b2d7e202aa9` has passed independent
review on GitHub release parent `c1b83f6447b218b747432f16ab1e0fb44c5e91d0`.
Duncan authorized resumed work in Autonomous Mode. Luna 6 High implements
the native and public paths. Sol 6.1 High independently reviews the exact
combined commit. Root owns source commits and remote operations.

## Scope and semantics

Compose [D26 selected-clause projection](artifacts/multi-clause-iterator-projection-delivery.md)
with [D27's single fixed positional discard](artifacts/ordinary-typed-iterator-discard-delivery.md).
Admit one explicitly typed positional discard in the existing single
crossed array of a selected multi-clause `func` arm. Permit it before or
after the one selected nested parent. Explicit `:any _` consumes its
value and has no guard. Bare `_` remains an elision. Reuse the exact
private identity and diagnostic `_`; the discard never becomes a Source
binding. Continue to use the real array destructuring assignment.

Do setup only inside the winning arm, after unchanged arity and type
dispatch. `Array.isArray` still governs an array formal. Alternate and
no-match clauses must leave the iterator getter untouched. Keep exact
source const bindings, receiver, arguments, selected getter identity,
iterator advancement/close, error precedence, and guard order before
pre/body/post and deferred tail exits. A failing type check or abrupt
completion in a selected arm never falls through. Native stripped output
keeps the original destructuring and reads. The separate ordinary and
generator admissions stay as they are.

Hold a second positional discard, typed object-property discards,
defaults/rest, wider geometry, unproved roles and all prior overlap,
opaque and emitted key exclusions. D28's separate generator/Book work
retains its own branch and approval history. Keep this increment on the
existing D26 selected-arm route without adding a new runtime ABI.

## Implementation and verification

Native and public should share their existing one-discard shape check,
configured for the selected-arm staging path. Native reuses existing
parameter completion identities, checks and immutable clause snapshots.
Public should opt in at initial clause preparation and expanded block
settlement, keeping the marked original discard identity through the
private assignment target and its guard. Leave the standalone reusable
generator admission unchanged. Keep canonical and embedded source bytes
identical. Preserve D26 saved one-discard hold as historical evidence.
Use two typed discards for a newly exercised nearby hold.

Use actual arrays with private synchronous iterator accessors. The shared
Source fixture adds selected-clause cases for a discard before and after
the chosen parent, one bare elision, explicit `:any _`, valid and invalid
numeric discards, observed read order, close, exhaustion, original
getter/close error identities, intact immutability and dispatch isolation.
Include a selected tail-try arm to exercise composition with the latest
release. Verify original receiver and argument count, actual alternate
and no-match calls with a throwing iterator lookup, and a nearby held
signature without lowering it. Each case preserves the original peer
D26/D27 traces. Run checked and stripped native, actual public/browser
and native KJSON through public writer, cold materialized embedded
Source, canonical `make check`, six M6 populations and 20 parity
comparisons, cold actual transport, and DD-37.

Native owns Rust emitter and transport checks. Public owns canonical
JS/mirror, shared fixture and focused public/browser checks. Coordinate
the expected output values and fixture path before adding tests. Root
commits only the changed paths. Read AGENTS, Lykn and applicable
language/testing guidance. Use Lykn for evidence tooling and shell for
direct commands and file operations. Preserve original attempts and exact
receipts under ignored `target/` and return leases for exact review.
