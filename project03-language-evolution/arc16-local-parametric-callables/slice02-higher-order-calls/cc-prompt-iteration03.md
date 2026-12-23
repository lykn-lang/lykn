# Correction 03 · preserve guard effects on both continuing paths

The integrated build of `68dd2efa` passed 347 of 350 new independent
build observations. The native checker and both native compilation
modes accepted a stale payload after a `cond` test wrote through
the callback parameter. Checked execution failed and stripped
execution printed the mutated string. Public rejected correctly.
Two independent generic definitions that hold A across `(visit value)`
as their `if` or `cond` test were also accepted by native.

Luna native CC owns the bounded Rust correction in
`crates/lykn-lang/src/analysis/parametric_construction.rs`. Work in
scratch until coordinator clearance. Carry guard effects to the arm,
later tests and fallback where the guard ran. Isolate sibling bodies.
Check all relevant normal alternatives including constant tests in
generic bodies. Preserve existing ordinary behavior. Require the
mutation negatives, uncalled generic guards, and a known-number
positive. Run focused checks. No JS, Book or Git changes by CC.
The coordinator verifies the committed candidate and full suite.
Sol CDC repeats the independent consumers, including fall-through,
on all final products. Use the [original tool policy](cc-prompt.md),
Lykn for all authored tooling, no Python or other scripts.
