# D11, inventory actual nested formal behavior

Which nested typed formal shapes work end-to-end on the native and public
compiler routes, and exactly where do they diverge? Answer this question only.
Do not propose or implement a lowering mechanism.

Use a fresh Luna 6 High Rust CC and Sol 6.1 High CDC independent review.
Source is `/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering`,
`codex/adt-typed-boundaries-11`, clean `70db112d703b360a7735f8223c42ad25c674974b`.
It preserves accepted D08 atop release `425d4c2d`. Book stays read-only at
`/private/tmp/lykn-p03-a04-s10-book`, `72fd7b4b`.

Read this brief, the current [plan](slice-plan.md), [ledger](ledger.md), source
AGENTS and relevant actual parameter classifier/emitter and public writer
sections. Consult source Lykn guidance and applicable Rust/testing guidance.
Historical D09 and D10 are paused, not active instructions. Give a short
readback of the observed-position contract before running the inventory.

Inventory object-to-object, object-to-array, array-to-object and array-to-array
nested selections using the actual admitted grammar. Cover single-clause
func/fn, async func/fn, genfunc/genfn and their async wrappers. Distinguish
typed parent aliases from positional nesting rather than treating them as
equivalent. Record rejected grammar instead of repairing it. Use a small
adjacent default/rest control and retain the established multi-clause boundary.

For each cell, distinguish native checked, native stripped and actual public
Source compile/run. Classify compile rejection, invalid generated output,
wrong runtime behavior or pass. Pair a valid selected value with a wrong
selected value that exposes the parent check, keeping outer same-named values
distinct. Batch cells in modules where useful and isolate any compile failure.
Record callable kind, exact source pattern and emitted position for every cell.

Settled observables are selection once, original getter/default/exception order,
the actual selected value at the established check point and no body after its
failure. Generator parameter setup occurs at call and checks/body at resume.
Stripping removes checks, not setup effects. Preserve real iterator advancement,
closing and thrown identity. Do not infer support from classification alone.

Root's frozen generator, live-formal and iterator-crossing witnesses are in
`/private/tmp/lykn-s10-root-review/target/`. Treat their receipts as attributed
independent evidence and fill unmeasured cells without gratuitous duplication.
Inspect source as needed to explain each divergence. Do not start mechanism work.

Own only ignored `target/s10-formal-inventory/` evidence. You are not alone.
Preserve other work. No tracked source, Book or planning edits, commits, push,
integration or S11. All authored helpers, orchestration, JSON processing and
command construction must be Lykn. Shell is direct invocation/lifecycle only.
No Python execution, handwritten JS/Node, Rust research harness, mocks or new
dependencies. Use the real CLI and Deno, not replacement implementations.

CLI `target/release/lykn` has SHA-256 `a2b16b1a0086f30dd3c9bc19c550fcb09d7011f85187941242feae20b7930c3f`.
Deno is `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`. Clone caches from
`/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/{deno,xdg}` into your target.
No rebuild or whole make check is needed for read-only evidence.

Return `target/s10-formal-inventory/report.md` with the complete bounded matrix,
fixture/helper paths, exact tool pins, commands/exits and unresolved positions.
Send the first technical findings promptly. CDC and root compare independently
before any subsequent candidate design or emitter mutation.
