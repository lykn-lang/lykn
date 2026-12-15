# S09 delivery 03 — observe the actual single-value initializer

Start from clean `8d081a7442de05d8cefcfe4b4d38b5354a80215c`, tree
`bc880e9939aba5c86696edefce6f34da9c4d9b35`, atop synced release
`7fb021a3`. Luna 6 High implements and Sol 6.1 High reviews. Delivery 02
fixed the original three alias roles. The independent review held one
remaining result-shape case covered by this correction.

A macro can return a JavaScript array of Source results to the compiler.
The actual `expandSingle` consumer of a scoped-let initializer admits one
result and uses its sole item. That item can be an exact lexical owner
reference. The current private observer sees the array before the
consumer forwards that item and consequently misses the alias. Preserve
the current emission and admission semantics, using the original incoming
scope when observing the actual forwarded item. Prefer joining the
existing once-expanded observation to the successful single-result
normalization boundary. Do not evaluate the initializer or macro again.

The independent 24-cell route census distinguishes the cases. A
direct-statement or direct-grouped bind treats arrays, even singleton
arrays, as statement-valued results and assigns undefined. Their lone
item cannot become an owner alias. Ordinary, grouped and inline-export
statement routes retain their current rejected shapes. Scoped let rejects
empty, multiple and nested arrays as it currently does. Keep exact
literal, contextual, builtin annotation, ordinary member and barrier
behavior from delivery 02.

Add the narrow real Source scope regression and a direct-statement
negative, checking actual macro counts and preserved normal runtime
behavior. Replay the archived routes with patch-equivalent admission
and product output, retaining their generated outputs and both
candidate states. Run focused public and scoped-let tests, mirrors,
updated cold M6 actual count, full standard-workspace `make check`,
cited paths and whitespace. Fetch before the named source commit through
root, preserve both repository trailers, then return the clean source
and build lease for Sol. No later slice opens under this correction.
