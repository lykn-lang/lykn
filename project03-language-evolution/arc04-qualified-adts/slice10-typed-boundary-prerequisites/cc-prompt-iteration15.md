# D15, compare designs from the measured failures

Which smallest source-owned designs can fix the measured typed-parent failures
without changing existing observable semantics? Compare, do not implement.
Use a fresh Luna 6 High Rust context and Sol 6.1 High independent review.

Source remains `70db112d703b360a7735f8223c42ad25c674974b`,
`codex/adt-typed-boundaries-11` in the assigned contract-predicate-lowering home.
Read this brief, current plan/ledger, source AGENTS, the concise
[accepted inventory](artifacts/formal-inventory-acceptance.md) and its relevant
exact Lykn witnesses. Inspect actual writer and binding-ownership seams as
needed. No broad historical intake or emitter mutation is assigned.

Treat generator capture/checking and typed-parent iterator crossing as separate
problems. Explain at least two materially different plausible constructions
where they exist. If only one survives inspection, explain why. Do not manufacture
alternatives or silently choose a new admission policy to make a design work.

For generators, locate call-time parameter/default effects, retained selected
value, delayed guard/body and per-call live bindings. Account for arity/rest,
receiver/arguments, unopened return and original iterator kind/prototype. Use
existing scope ownership, not printed names. Do not precompute an effectful
guard at call. Identify exact supported/held source forms and new compatibility
decisions, including opaque interop if relevant.

For iterator crossing, keep descendant getter/default work inside its original
binding step before next2 and close. Capturing a child and destructuring it only
after outer iteration finishes changes ordering and abrupt-completion priority.
Root's real partial/abrupt-close witness supplies that independent discriminator.

The async delegation witness shows extra prototype dispatch and settlement
steps from naive inner-generator yield*. Equal yields alone are insufficient.
Preserve accepted ordinary/async paths and positional leaves. Direct array alias
remains excluded. Do not generalize unmeasured cells into proven support.

Derive candidates from the measured contracts first. D02's formal-parameter
proof is historical feasibility evidence available afterward, not a preferred
construction. Give a worked control/data-flow sketch per viable alternative,
actual source integration points, consequences and the decisive missing proof.

One bounded comparison pass is authorized. Where inspection cannot settle a
specific claim, at most one small decisive real witness per alternative may use
existing compiler APIs from Lykn. Do not build a general research compiler,
walker or iterator implementation. Stop at an unresolved language decision
instead of authorizing it yourself. Clearly separate observed from proposed.

Own only ignored `target/s10-candidate-comparison/`. You are not alone. No tracked
source/Book/planning edits, commits, push, integration or S11. All new helpers,
orchestration, JSON and command logic must be Lykn. No Python, handwritten
JS/Node, Rust research harness, mocks, new dependencies or broad Deno grants.
Use the actual pinned CLI/Deno/caches from the accepted receipt and earlier
source target, with a separate writable cache copy if needed.

Return a short report with viable alternatives, recommendation, exact proof
obligations and any Operator decision. No product implementation is assigned.
