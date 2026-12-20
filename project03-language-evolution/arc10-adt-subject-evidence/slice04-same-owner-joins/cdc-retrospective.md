# S04 CDC retrospective

2026-12-20. Accepted locally at compiler a38dcf43 and Book c084a66e after the
independent exact-head rebuild, 256 controls and paired Book checks.

The useful split was between a value's evidence token, its possible source
origins and the declared owner family. A join is not an equivalence class:
escaping the result must reach all nested sources, while escaping one source
must preserve an independent alternative. Tests of both directions, stale-source
re-escape and mutually exclusive effects exposed mistakes that a complete
runtime example alone would not reveal. Exact diagnostic locations prevented a
swapped single error from satisfying the correlated/directional controls.

All-case pattern checks needed positive controls too. An uncertain field read
must decline proof; a field shared by all actual cases and a protected tag read
must preserve it. A blanket conservative decline would have hidden both lost
diagnostics. The existing local CaseRef metadata supplied this check without
inventing a second coverage classifier.

Keep panic receipts separate from semantic discrepancies. Clearing the initial
borrow panic did not repair the three outstanding transfer cases. Subsequent
source review added explicit throws before dead do/let tails, then four capture
isolation controls. They remain in the preserved Lykn suite. An unrelated
throw-as-let-initializer emitter defect was minimized on the predecessor and
routed separately; it was not silently normalized into an acceptance oracle.

Compare exact fixture source when contributors disagree. An apparent durable
Rust regression used literal backslashes from string continuations and had
lost its foreign-owner tail. The real CLI agreed on the independently retained
source. The durable test now uses raw source and matches those controls.

The paired lesson improved the review: nested ?, if and cond required actual
scope propagation, and deleting one sibling row tested the taught obligation.
Real EPUB inspection caught a .md cross-reference that HTML alone could hide.
Warm isolated clones kept rebuild costs low while exact pins, own binaries,
Lykn replay logic and actual native/Public routes preserved independence.
