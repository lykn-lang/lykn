---
project: project03-language-evolution
arc: arc13-local-parametric-construction
slice: slice01-local-construction
status: complete
version: "1.1"
planned-release: null
---

# Constructors and expected instances

[Verified privately](../closing-report.md) at compiler `c11e41bf` and
Book `60da4c0`.

Follow the [accepted contract](../../../project11-adt-research/arc03-parametric-type-contract/slice02-type-constructors-and-parameters/artifacts/contract.md).
Run a baseline on L1. The tests must distinguish a rejected existing
annotation from a constructor that reached the new checker.

**C1.** Admit qualified construction and applied typed `bind` for local
top-level families. Test `Option:Some 0` with inferred `:number`,
`Option:None` with an expected instance, and both partial `Result` cases
with a complete expected instance. Check every concrete payload before
erasure in native checked, native stripped, Public strict and browser routes.
Reject missing type parameters at the use that needs them. Prove wrong
arguments, arity, wrong owner, shadowing and forbidden escape paths.
Print real values and verify one erased singleton per owner. On this
checkpoint run the unchanged full browser recipe with the temporary
96 KiB (98,304-byte) limit, compare to L1 at 92,144, and record the margin.

**C2.** Carry owner and argument identities through nested and regular
recursive fields, direct checked local evidence and branch joins.
Use simultaneous substitution. Test separate declaration owners with
same-spelled binders. An unreachable or throwing branch contributes
no normal result. When normal branches conflict, show which constructor
or branch introduced the conflict. An explicit `:any` gives only the
relationship the programmer wrote. Missing facts never select it.
Preserve exact owner and invariant instance checks when reusing evidence.

Keep type arguments erased at runtime. A token or tag alone cannot prove
an instance. Reject use of unproved or potentially changed payloads
when an applied type would otherwise be claimed. Defer generic matcher
substitution, write/foreign revalidation, generic callable binders, imported
generic owners/exports and the frozen producer transition to their own
slices. Preserve valid monomorphic forms, erased output and local
runtime behavior. Check emitted declarations for unresolved binders
and unsupported generic interface claims.

**C3.** Complete the parameter and return cells of the
[24-case matrix](../../../project11-adt-research/arc03-parametric-type-contract/slice02-type-constructors-and-parameters/artifacts/construction-matrix.md).
Resolve only direct local functions of concrete signatures that use
applied ADT boundary annotations. Check the actual arguments and every
normal return before claiming the applied result. Generic callable
binders and imported or opaque callees retain their separate scopes.
If either compiler cannot provide the required local evidence, record
the open matrix cells before any closure decision.

**Book.** Replace L1's stage callout in §10.8 once the implementation
passes. Show absence with an explicit expected type, success with a
known payload but missing error type, and its corrected program.
Expand to nested and branch examples when their real checks pass.
Keep §10.2's lexical introduction. Execute the positive programs
and replay the skipped errors in both compiler families. Inspect HTML
and EPUB. Update the guides from accepted source and paired evidence.

See the [assignment](cc-prompt.md) and [ledger](ledger.md).
