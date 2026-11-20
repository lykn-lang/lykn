# S07 core refinement 01

Luna 6 High CC. Repair the independent source-proof findings at clean
`91e6df7b15edfb49ded5b6dcd6a207020f12ad93`. Previous issued assignment is
cc-prompt.md. The source and role ownership stay as in that assignment.
This pass counts as one of five formal refinements. Final NI rows remain
open and production activation follows separately.

Read this prompt, the prior prompt, current slice plan and ledger, the
independent `artifacts/cdc/core.md`, and current runtime_names.rs in full.
Read the live writer's `emit_if`, `emit_if_branch`, `emit_list`,
`emit_ternary`, `emit_assignment`, and compound assignment sections,
plus applicable retained Rust and test guidance. Record scoped readback
and outputs in `artifacts/cc/core-refinement01.md`.

Edit only runtime_names.rs.

1. An implicit if arm is its own sequence of one emitted statement. Use
   the arm occurrence's existing path, enter one block and predeclare the
   directly consumed lexical statement before visiting its initializer
   or body. Preserve the existing var hoist and avoid a second implicit
   block around an explicit block. Use the actual writer's minimum of
   two operands before treating if as executable. Prove both implicit
   and explicit arms with real generated JS. Use outer `some-name=41`,
   inner `(const someName some-name)` and a following read observing 41,
   plus a same-exact self-initializer negative with actual ReferenceError.
2. For an already ordinary call, if the callee is an atom route through
   the existing callee-role logic. Otherwise visit the actual computed
   callee expression recursively before its arguments. Use the real
   immediate callable example `((=> () someName))` beside `some-name=1`
   and a foreign `someName=41`. Assert exact console output `41 1`.
3. Match the writer's actual minimum operand checks for `?`, `=` and
   compound assignments. Incomplete inert operands must neither add a
   definition nor reserve or rename a free target. Assert actual chosen
   name in the resulting plan for a colliding ignored reference. Keep all
   initial tests and their semantics. A scalar `(default item)` lacking
   its initializer is also inert under the writer. It must neither declare
   nor introduce parameter expression splitting.
4. Body-hoisted named declarations and `var` use the same binding identity
   as an exact simple parameter where actual JS instantiation does so. Use
   the existing callable environment and split-default coupling. Preserve
   block-local named declarations. The fixture `(function owner (item)
   (function item () (return 7)) (var item) (return (item)))` must return
   7 and show one binder ID for that exact simple-parameter spelling.
   Add actual async declaration and nested branch var hoist controls using
   the real writer. Use the actual unwrapped first async callable and preserve
   separate branch/var ownership.
5. `undefined` is a valid spelling for ordinary JavaScript lexical
   identifiers. In this planner it can be an exact local or a free name.
   Clarify the initial literal boundary accordingly. `this`, `super` and
   the Boolean/null literals stay special. Prove exact lookup with an
   outer `undefined!` binding and an inner actual `undefined` parameter.
   Keep the free `undefined` fallback in a separate fixture. Audit any
   compiler-created semantic undefined sentinel during later activation,
   when both source and generated value producers are in scope.

Run the focused runtime-name tests and current production check, formatting
and diff gates. Commit only runtime_names.rs with both adjacent coauthor
trailers per AGENTS. Preserve the first candidate and all dispositions.
Return exact pin and terminal results for Sol. Python/Ruby/Fennel/Node,
handwritten JavaScript and awk helpers are outside scope. Use Lykn for
helper, script, orchestration, validator, evidence-processing, JSON and
command-construction logic. Rust product tests and direct tool invocations
remain authorized. No Python execution or parity exception.
