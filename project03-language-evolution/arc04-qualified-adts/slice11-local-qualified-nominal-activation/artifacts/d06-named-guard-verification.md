# Slice 11 named annotation guard verification

2026-12-17. [Delivery 06](../cc-prompt-iteration06.md) pairs compiler
`ce45825269290288f3f117d3f568bdff4b4f7753` with Lykn Book
`ff5d438984111d050e67e5e2c6b513618538a6d6`. The work began on the
[verified private rebased pair](d05-rebase-verification.md). Luna 6 High
implemented the separate native and Public legs. Sol 6.1 High independently
reviewed the results. No Python was used.

## Guard semantics

An annotation occurrence has its own exact owner identity after expansion
and lexical resolution. A checked annotation for an active local ADT
verifies the actual selected value's private owner token and declared case.
It then reads and checks the immediate typed fields of that case. A field
whose annotation resolves to another active owner is tested for that
owner and a declared case. This limits each boundary to its immediate
fields and avoids recursive payload validation. An unconstrained field
such as `:any` is not read for an assertion.

The checkpoint retains qualified-use activation. An annotation alone
retains the legacy flat construction and structural guard behavior.
Builtin annotation keywords keep their precedence, including when a
same-spelled local ADT namespace is active. Raw and explicit kernel
routes retain their prior behavior. The existing multi-clause dispatch
selects a clause before its argument checks.

Source-side selection and completion semantics remain in place.
Initializers, iterator selectors and defaults retain their existing
effects. Guards run against the actual selected formal, binding,
constructor field, exit or yield value. Checked returns in protected
completion run after cleanup. Stripping removes these assertions
and preserves nominal match dispatch.

## Evidence

The [frozen baseline](d06-named-guard-baseline.md) reproduced the
permissive tagged-object guards. The [Lykn witnesses and runtime oracles](witnesses/d06-named-guards/)
exercise real valid values, zero cases, foreign owners, plain tagged
objects, invalid tags, bad immediate fields, original getter failures,
scope and builtin controls, local and grouped binds, selected formals,
typed discards, checked completion, rest and yield, and stripped match
selection. The macro witness uses one passed keyword in two lexical
owner scopes. The compiled checks distinguish the two occurrences.

Thirteen sources passed 104 exact stdout replays across eight routes.
Those are checked and stripped native emission, the maintained JavaScript
writer reading checked and stripped native kernel JSON, Public Source,
browser wrapper, browser expander, and checked cold materialized Public.
The 21 previous D05 runtime witnesses also passed the five representative
native, writer and Public routes, and all 39 native D05 diagnostic
replays passed. The optimized compiler SHA-256 is
`436c26752278613ed7b85eaffe62da1385fd89af54e40970167a86607304727c`.

Final `make check` passed 2,219 Rust tests in 62 groups, 1,793 JS/Lykn tests
with 98 steps, and 490 documentation tests. The retained cold Public
suite passed 108 tests with six steps. A fresh real macro materialization
and dedicated embedded D06/D05 run passed 12 tests. The composed gate log
SHA-256 is
`31b007ff922ef5dc03058770c83dc5051e0d2fd27bcccbec18d60d840c0e8707`.

The [independent review](d06-named-guard-independent-review.md) records
the reproduced mode and scope controls. Public completion-aware and
iterator-formal paths now forward the guard's Source mode. An early
Public candidate rebuilt a typed discard guard using a stale
compiler-private operand after the deferred exit transformation.
The repaired guard carries its selected operand through the
transformation and reads the formal that the callable actually binds.
Retained prepared inspection keeps its original request projection.
Existing legacy and builtin diagnostics keep their original source spans.

## Paired Book

Lykn Book §10.2 shows a lowercase namespace alias in a named annotation.
Its example distinguishes a same-tag foreign count from a genuine count
whose payload has changed. It demonstrates that assertion stripping
leaves the nominal match in place. The final CLI ran 10 Chapter 10
fences with no skips. The configured HTML and EPUB render contains
the new lesson and the EPUB archive passes integrity verification.
Book tooling passed 15 protocol tests.

The private branch checkpoint remains under the planned promotion hold.
Corpus migration, removal of temporary activation and S12 ABI composition
remain separate work.
