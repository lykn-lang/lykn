# S10 delivery 03, native nested-default binding ownership

Continue TB-02 in Autonomous Mode. The implementation lease belongs
to Luna 6 High. Sol 6.1 High independently verifies. Use
`.worktrees/contract-predicate-lowering` on
`codex/adt-typed-boundaries-06` at published release
`1f538e33443e1cbddd1355b0cfa7da295337d434`, tree
`71300cac7d9f604a0de27cd09fba768f3966ecb6`.

Read this assignment, [plan](slice-plan.md), [ledger](ledger.md),
[formal-parameter proof](artifacts/formal-parameter-proof.md) and
source `AGENTS.md` in full. Use installed Rust and testing guidance
for pattern matching, error handling and validation. Inspect native
`NamePlan::visit_function`, `visit_callable`, pattern binding and
default visitors, `declare_var` and `declare_body_function` in
`crates/lykn-lang/src/emitter/runtime_names.rs`. Compare public
`hasParameterDefault` and its coupling consumer in
`packages/lang/binding-projection.js`. Confirm actual kernel pattern
emission through the native writer before classifying expression
positions. Report exact source readback and any unsupported shape.

The existing native callable checks each formal's immediate head for
`default`. A default inside an object or array still makes the
parameter environment distinct from the body var environment. Native
must represent that distinction before it can drive staged lowering.
Use one role-aware parameter-pattern walk or reuse the existing pattern
visitor. Inspect actual binding defaults in nested branches, including
an alias's fourth default payload and the applicable object shorthand.
Keep the same emitted spelling for an implicitly copied parameter and
body var. Their binding identities differ when an admitted formal has
an expression. With no parameter expression, preserve the existing
shared identity. A property label named `default` and a default inside
the body provide neither signal. Keep computed-key and destructuring
admission consistent with the actual writer.

At the binding-plan boundary, test distinct identities coupled to one
physical spelling for nested object and array defaults, with an
expression-free destructure and body-only default as controls. Exercise
the named and anonymous entry points where they use different visitors.
Keep fixture count proportionate to the structural cases. Confirm any
new diagnostic or writer effect using a real Lykn source program.
Document if the correction only changes binding facts. Keep prior
successful runtime evidence, including the actual generator mechanism,
at its historical revision.

The source scope is `crates/lykn-lang/src/emitter/runtime_names.rs`,
including focused unit tests in that file. This prerequisite does not
change formal projection, source admission, public runtime output,
generator behavior, or iterator traversal. Run exact focused tests,
`make check` and `make check-cited-paths`. Preserve failures and
validation logs under ignored `target/`. Commit only the named file
with both repository attribution trailers and return the exact clean
candidate for independent verification.

Author any evidence helper, command construction, validator, JSON
handling or orchestration in Lykn. Shell is for direct invocations and
basic filesystem operations. There is no Python execution exception.
Do not substitute Ruby, Fennel or handwritten JavaScript/Node.
