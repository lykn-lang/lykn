# Native lexical await correction01 (prepared)

Base candidate `05aeddae4f161a54469449d1d8da30ba30538f0f`,
tree `7e1a06e5c4d3d2f206186938f3ee7fa9aef4cda6`.
Sol 6.1 High completed and released the exact candidate
[review](cdc-verification.md), HOLD NA-01–03 for the consolidated
computed-key projection defect. Luna 6 High CC on main task source
checkout; root owns commits.
Preserve initial candidate and full gate receipts.

Independent review identified a shared executable-pattern projection
gap. Actual admitted raw formal `(object (alias (computed (await
"answer")) answer))` inside `(async (kernel:=> ...))` passes
check/compile then emits a JavaScript forbidden formal initializer;
ordinary Source bind and kernel const patterns also omit computed
executable key expressions. The problem includes resolver/pass2
handling (unexpanded macro in key and bound-name handling), not only
direct diagnostic head text. Use final CDC verification and real
source receipts as the frozen correction contract.

Inspect native lexical_regions.rs raw/typed pattern collector,
function/class layouts and all shared consumers, including resolver,
expander/pass2, binding/shadow walkers, classifier validators and
match_subject/lexical_owners analysis. Public lexical-regions.js
already projects raw alias computed keys; inspect current exact shape
and order. Distinguish true default expressions from computed binding
key expressions. Both are executable within the appropriate parameter
or calling-body region; computed keys evaluate in source order,
and before a nested target/default when JS semantics apply. Keep
typed/static keys as data, never treat a static name `await` as
suspension. Prefer a precise shared projection carrying semantic role
where default-specific analysis requires it, with deliberate handling
of raw-lowering retention and parameter-default locator labels.
Do not introduce duplicate event evaluation or changes to unrelated
dispatch/lowering.

At minimum, replay all eight affected independent cases (raw formal,
ordinary bind, kernel const, async class method formal, loop raw
pattern, macro-produced formal, resolved bound key call, numeric
key macro). Check direct/macro-computed key invalid in prohibited
slots, formal vs async body legal/illegal roles, actual existing
resolved bound callable references in computed key, nested default
and static key controls, raw/lax and build/dist native paths, and
existing exact binding/macro identity and typed guard regressions.
Prove preservation of seeded output on rejection. Re-run S01's
complete frozen scope, full canonical gate, cold CLI and size checks.
Keep prior valid and invalid source fixtures, with explicit source
and expected output provenance. Independently accepted candidate
required before public S02. If the reviewer records additional
substantive lexical findings, consolidate them in this correction
prompt before implementation.

Existing typed yield-await, ungrouped class await base and quote
emission observations remain separate codegen findings unless exact
review evidence changes that contract. Do not alter those sources
or infer an admission correction from invalid historical output.
