# CC correction 01 · Grouped statements in checked public functions

Start from `07c3e61c60238ad45630ced94fe4f51e484fb425`. Required-full sections
are this correction, original S03 prompt, slice plan and ledger. The original
S01 statement contract and Book parser at `0cf05779` are governing inputs.
The minimized real public failure is a typed function with a loop body
containing `(multi-set! ((box:x 1)))` followed by the function's array result.
The equivalent `multi-swap!` failure occurs in the shipped parser doctest.
The native compiler ran the exact Book listing.

`funcBodyProtectsStatementExit` selects Protected; the public group guard
conflates this expansion policy with a consumed-value role. Keep checked
function semantics. Make grouped statements legal in genuine statement
slots, including checked function prefixes and loops, and reject them in
actual consumed positions. Prefer retaining an explicit compiler-owned
statement representation through expansion and checking actual position
in the public code generator. A scoped role-based repair is acceptable
if its real controls cover both cases without changing unrelated forms.
Keep the ordinary unit semantics, shadowing and native behavior. Do not
alter the Book to weaken the return annotation. Match the embedded mirrors.

Execute genuine public regressions for a typed function prefix, a typed
loop with a group, and invalid grouped values in a typed initializer/return.
Keep the callback, nested, throw and ordinary form controls. Refresh staged
package identities and run the real parser Book doctest. Root owns canonical
whole-gate reruns. Commit only changed files with contiguous trailers.
Research tooling is Lykn. Use shell/CLI for direct invocation and simple
filesystem lifecycle. No Python execution or alternate scripting research
tools are authorized.
