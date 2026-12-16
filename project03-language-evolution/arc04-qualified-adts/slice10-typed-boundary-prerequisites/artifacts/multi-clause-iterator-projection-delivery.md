# D26 bounded iterator projection in multi-clause callables

[Delivery 26](../cc-prompt-iteration26.md) extends the accepted
iterator setup to a single bounded array formal in the winning clause
of a multi-clause `func`. Sol 6.1 High independently accepted
`d7ab04f41c6e3b52706956a65ff3a0fb457fa457`, tree
`c1d424be5c702231be101e2bc3e83812ad6626ac`, on the linear task
branch `codex/adt-typed-boundaries-19` based on published
`67f0e90d2786e5e11a3dda74db5191329407ae7d`.
GitHub serves the accepted [task branch](https://github.com/lykn-lang/lykn/tree/codex/adt-typed-boundaries-19)
at that exact tip.
The implementation commit is `bfc8bdf1ff2e587dc1e531755dcbe608e9beaf62`.
Its first independent canonical run stopped at source lint because
a fixture helper's parameter shadowed the intentional outer selector
sentinel. The successor renames only that parameter and its use.
The original failure and the exact fixture diff are preserved.

## Dispatch and guards

Dispatch still uses the original arity and type checks. The array
formal still selects real arrays. The winning clause's real
destructuring assignment advances and closes its iterator. Its
private setter captures the original selected object and reads the
leaves before the next advance. Source-visible bindings keep their
original `const` declarations. All setup finishes before checked
guards, precondition, body and postcondition. A throwing setup or
guard propagates out of the chosen arm. An alternate clause or
no-match call leaves the projected arm's iterator untouched.

Native uses the existing prepared-parameters and clause-block
lowering. Public records the original declaration and guard prefix
on the clause block, uses the expanded writer binding projection
for eligibility, and rewrites only the admitted prefix. It leaves
the expanded clause intact when the eligibility proof fails.
Canonical public and embedded mirrors agree byte-for-byte. Native
stripped output keeps the original destructuring and dispatch.

## Baseline and root verification

On released `67f0e90d`, a primitive selected parent reached the native
body and contracts. Public and browser guarded an unrelated outer
binding and rejected the valid parent. Alternate/no-match and generic
iterable controls already left the iterator getter untouched. The
baseline replay preserves these outputs and the original immutable
binding error. The candidate's existing nested clause suite covers
13 observations in each public compiler and includes native and KJSON
comparators for checked and stripped modes.

A separate nominal parent uses a Proxy and an encoded property key.
Advancing the iterator swaps the current getter result after leaf setup.
After close, the guard observes the original Proxy and preserves the
original guard exception. A failed descendant check precedes the
parent check. Root's Lykn auditor passed 32 independent observations
over native checked/stripped and their actual KJSON/public writer
outputs. The initial auditor preparation used an unsupported call on
a parenthesized expression. Its source and diagnostic are retained.
The repaired auditor rejects the released checked baseline exactly
where the selected parent guard effect is missing.

## Independent verification

Fresh `make check` on the final commit passed 2,173 Rust tests across
59 result groups, 1,755 JS and Lykn tests with 94 steps, and 486
documentation tests. The six materialized M6 populations and 20
parity comparisons passed. The empty-cache transport test passed
92 generated-module evaluations across 23 fixtures and both
assertion/output modes, plus the strict `arguments` compile-negative.
The browser bundle measured 77,587 gzip bytes against the
81,920-byte DD-37 gate.

The independent value audit passed 20 Source, 10 native KJSON
through public writer, and three standalone embedded evaluations.
Its dispatch controls isolate the winning clause's selector,
preserve exception identity without falling through, and keep the
alternate clause and no-match calls from reading the iterator.
The typed-discard hold preserves its original first-value read.
Four additional compile-only observations retained the original
direct and macro-expanded body-overlap lowering.

The first independent competing-clause probe used overlapping
source signatures and was rejected. The revised probe used distinct
dispatch types and kept a separate allowed array/object overlap
control. Another probe used a `try` initializer that produced invalid
JavaScript. The exact same input reproduced the failure at the
released parent. The final probe used statement-level observation
and passed the original value and trace checks. These attempts
are preserved alongside the final evidence.

Wider iterator geometry, formal defaults and rest, typed discards,
overlaps and unproved binding roles remain open under TB-02. Final
boundary composition, guidance and the S11 handoff remain under S10.

## Replay evidence

The [replay packet](multi-clause-iterator-projection-replay.tar.gz)
contains 886 files verified byte-for-byte after extraction.
Its SHA-256 is `0597264f5b02d8ae0272ce4049397fda455ab8942be3e24233d26b8db859ac04`. Start at `cdc/review.md`
for the independent commands, outcome counts and scope.
