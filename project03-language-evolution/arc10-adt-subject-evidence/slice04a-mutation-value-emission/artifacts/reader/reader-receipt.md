# S04a Chapter 13 reader receipt

## Scope and contract

This paired Book change starts at `c084a66e3c4a25b2a27d759dbfb23b66497efc80` and is committed as `845371499f840e74e993f9c99a499bdc4a5ef2db`. It changes only `src/part3/chapter13/2-cells.md`. The lesson shows value-position conditionals for `reset!`, `set!`, `set-symbol!` with a bound JavaScript Symbol target, and `swap!` with an extra updater argument. Effectful helper calls make the selected branch observable. State is read after each mutation. The prose distinguishes the value stored by `reset!`/`set!`/`set-symbol!` from the extra number that `swap!` passes to its updater.

Intake covered the S04a plan, ledger, assignment, S05 dispatch gate, Book AGENTS, Lykn skill/philosophy and relevant surface forms, the Chapter 13 cell pages, and the real before/after controls. No guide or compiler source was changed.

## Native and Public behavior

Exact reader fixture: `/private/tmp/lykn-p03-a10.ibqxv6jL/s04a/reader/book-2-cells.lykn`.

- On predecessor CLI `/private/tmp/lykn-p03-a10.ibqxv6jL/s04/target/end/lykn`, checked and stripped compiles returned JavaScript, but running either failed with `SyntaxError: Expression expected` at `progress.value = if (dispatchNow)`.
- On final S04a CLI pin `e699e8ee9a0e5be8172a03d84b235eef80494849` (`$Z/s04a/target/frozen`), `check`, checked compile/run, and `compile --strip-assertions`/run all passed. Both modes print:

```text
Dispatch branch selected
progress in transit
Pickup option selected
shipment awaiting collection
Locker option selected
destination Locker 12
Bonus scan selected
scans 5
```

- The strict Public docs route passed Chapter 13.2 with the predecessor S04 CLI and with the final S04a CLI: `lykn test --docs .../chapter13/2-cells.md --fence lisp` reports 2/2. The new annotated `lisp,run` block compares the actual output shown above.
- A scratch source with all four flags flipped passed `check` and ran the alternative effects and values: Hold/queued, Courier/delivered, Counter/Main desk, and No bonus/scans 2. The independent reviewer is checking individual flag flips on the frozen Book head.

## Render and links

Real mdBook 0.5.4 and mdbook-epub 0.5.4 rendered HTML and EPUB under `render/final/{html,epub}`. The Chapter 13 page contains the complete lesson and expected output in both editions. EPUB validation with `unzip -t` passed. The existing Chapter 10.6 link to Chapter 6 is page-level in HTML and EPUB, and the EPUB contains `OEBPS/part2/chapter6/5-conditional.html`. No link was added by this one-page change.

Independent CDC replay and final acceptance are pending. The Book commit is local only, and the Book worktree is clean.
