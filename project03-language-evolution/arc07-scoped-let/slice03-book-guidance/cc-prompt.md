# Implement the Book binding revision

Implement the [slice plan](slice-plan.md) and verify [the
ledger](ledger.md). Your source ownership is the dedicated local
`codex/scoped-let-book` branch at Book baseline
`ee850eab204d43ffe431f9813ba1913495b3e214`. CDC assigns the exact
accepted language checkout separately. Respect the Book's AGENTS,
existing edition structure and use of lisp fences. Review the full
`src/` candidate inventory and update the affected files. Work
in Chapter 4, its navigation, and connected chapters that contain
misleading guidance or teach groups that benefit from local scope.
Update the Book AGENTS authoring guidance for the new `let` policy
while preserving its canonical file and symlink.

Keep the chapter's narrative voice and filenames where that preserves
published URLs. Explain one surrounding binding, sequential local
bindings, patterns, typed entries where useful, the value returned
by the last body form, the timing of an initializer's own visibility,
legal outer shadowing and reserved names, and module scope. Reconcile
closure claims with object and cell mutation. Use one explicit
comment on a related module-level group when the wider scope is
genuinely required. Show an outer `bind` with a `let` initializer to
keep the derived values local. Preserve direct examples whose intent
is to teach declarations, objects, effects, interoperability or
conditional bindings.

At the first introduction of `let`, use a sidebar with runnable
examples sharing the same name. A verified native example begins
`(bind count 10)`, computes a local `count` from the outer one, and
prints both results. A distinct program begins `(kernel:let count 10)`,
updates it with `(kernel:++ count)`, and prints 11. Explain the
power to reassign the JavaScript variable in its enclosing
JavaScript block and both forms' lexical scope. A real cell example
can use `(cell 10)`, `(swap! count (fn (:number n) (+ n 1)))` and
`(express count)`. Show the fixed object reference and mutable
properties separately. End the sidebar with the overloaded `bind`
destructuring conflict and historical Lisp spelling choice,
including the accepted kernel/JavaScript name collision. Check the
rendered sidebar and concrete outputs.

Verify the full actual `lykn test --docs src --fence lisp` at the
exact accepted language input, real focused runnable cases, and
`mdbook build` with the book configuration and necessary installed
renderers. Existing docs gate annotations stand unless the example
itself warrants a different annotation. Compare any failures to the
current pinned upstream Book on the same language binary/packages.
Fix affected instruction within scope. Route genuine unrelated
compiler/toolchain defects in planning with exact cases; do not
skip valid exercises or change feature behavior to get a green test.
If using the Book's normal EPUB build, check its renderer/preprocessor
dependencies, record outcome and distinguish fallback evidence.
Give per-path audit dispositions, link/render checks and exact
verification commands and results. No fake tools or fixtures, no
Git identity changes. Commit explicit paths with both contiguous
trailers. CDC owns all planning worktree artifacts, close and
separate independent review.
