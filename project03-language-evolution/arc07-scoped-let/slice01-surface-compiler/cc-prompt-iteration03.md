# Correct legal surface let targets at the kernel boundary

Read the earlier [assignment](cc-prompt.md), [iteration 01](cc-prompt-iteration01.md),
the [updated design](../artifacts/scoped-let-design.md#surface-contract), the
[slice plan](slice-plan.md) and [ledger](ledger.md). Work only in
`codex/scoped-let` at clean `0065d26f5e359cbb401d917534eb134896ff5b20`.
Keep the earlier candidate and the strict scalar-diagnostic test-only
follow-up. The task base remains `0ad98903`. Other work is present.
Do not rebase, integrate or edit the release branch.

SC-01, SC-02 and SC-03 remain open. The reviewer reproduced
`(console:log (let (array (array 6)) (array 7)))` taking a kernel
declaration route in a value slot at `15196ca1`. CDC independently
compiled the top-level form below at that pin. It exited 1 with the
legacy kernel declaration diagnostic.

```lykn
(let (array (fn (:number n) (+ n 40)))
  (console:log (array 2)))
```

The cause is the first-member peek in both native
`classifier/forms.rs::is_legacy_kernel_let` and JS
`expander-core.js::enforceStrictTopLevel`. A list headed by
`array` or `object` is a legal sequential surface binding list.
Recognize the list structurally in surface positions. Preserve the
migration diagnostic for a bare scalar legacy form such as
`(let x 1)`. Keep declaration-pattern interpretation on explicit
`kernel:let`, raw-kernel and existing kernel declaration operand
paths. Do not infer a kernel intent from a legal local name.

Own only the implicated classifier/dispatch sites and exact embedded
JS mirrors, any necessary existing role routing, and focused tests
needed to prove this correction. Retain all prior semantics, including
reserved `do`, immutable bindings, staging, diagnostics, type checks
and completion. Add real native and public-JS witnesses for one-pair
`array` and `object` binds, including statement and value positions.
Prove incoming `array` dispatch in the initializer and local dispatch
in the body with distinct observable values. Verify
`(kernel:let (array first) #a(42))` and equivalent raw kernel input,
the scalar escape, and raw loop declarations through actual compiler
entry points. Record all exits, old full-gate results and resulting
candidate SHA. Re-run focused tests and the full `make check` at the
final exact pin. Independent review will assess retained evidence.

Use Lykn for authored research helpers, scripts, orchestration,
validation, evidence processing, JSON and command construction.
Shell is for direct invocation and simple filesystem lifecycle.
No Python execution, fake substrate, safety bypass, added
permissions, external actions or Git identity changes are authorized.
Use existing hooks, exact-path local commit and both required trailers.
