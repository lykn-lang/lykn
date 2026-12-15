# Source correction02/5 — existing logical result-tail compositions

2026-12-14, current assignment after correction01/iteration04. Same approved
Sol6.1/high CC and separate CDC reviewer; original semantic/helper/gate contract
unchanged. Repair baseline clean ef8598bc6a8268d12beabdad6cb1359595aee1b6, same
task branch/worktree. CDC commands are complete, no process in flight; CC owns
source/index/build again after this handoff. Do not wait for another permission.

Required-full: this prompt, current plan/ledger, cdc-verification.md and latest
source/return evidence; reload applicable existing source/domain sections before
edits. Preserve all prior prompts/failures and0/5→01/5→02/5 history.

## Concrete failure and recipe

CDC's actual native specimen:

```lykn
(func logical-tail :returns :number :body (or false (try 42 (finally 99))))
(console:log (logical-tail))
```

Compile0 emits `const result = false || try { ... }`; Deno2.9.6 exits1 with
Expression expected. Files/stdout/stderr are in target/cdc-tail-try-review/.
The last logical operand has a function-result-tail role. An earlier operand
must be value-tested first and is NOT newly promoted. Assign/call arguments
and other general expression try remain excluded.

Use the existing native emit_direct_logical and public logical ReturnOperand
adapters, not a new transport/IIFE. Verify actual supported spellings/roles for
surface and/or and nullish/logical kernel equivalents; align native has_tail_try,
public mayHaveTailTry and normal-value summaries with the LAST operand only.
Do not execute macros to detect syntax or twice during planning. Preserve source
short circuit/evaluation order, source target boundaries, settled checks and
Normal(NoValue) versus explicit undefined. Include normal/abrupt prefix effects
when determining whether a missing last value is reachable.

After the bounded fix, do ONE compact source-guided census: list existing
Return-destination dispatch arms and which structural result children they use,
then map each to native/public admission and NoValue handling. Check already
supported terminal return/kernel-escape wrappers as applicable; do not invent
new control forms, scan quoted/property/pattern data or nested semantic funcs,
or broaden unrelated P03 I4. Close any actually admitted result-tail composition
missed by predicates. Record the small mapping in existing cc-execution.md with
source symbols, disposition and finite discriminators. This is readiness
conformance within the approved contract, not a new investigation campaign.

## Tests and delivery

Actual checked/untyped native/public/JSON controls must force truthy/falsy/
nullish taken and untaken cases to differ, with exact values/effect sequences.
Use numeric0/7 where useful for checked number routes, null/undefined versus0
for nullish, and a cleanup/call effect that must not run on untaken last branch.
Include last NoValue diagnostics/explicit undefined, always-abrupt control and
macro-produced last-tail try (one expansion). Earlier operand/Assign controls
must retain exclusion. Existing valid/catch-shape, scope, async, replay and
generator tests/oracles stay intact; don't weaken snapshots or normalizers.

Expected edits are existing native admission/summary helpers, canonical public
classifier/expander as needed, their tracked embedded mirrors and existing Lykn
fixtures/test. Report exact changed paths before explicit --only local commit;
both trailers required. No new dependency/public API/cache redesign. Refresh
payload and use a NEW OWNED XDG cache after changed JS (version/config/lock-only
readiness does not refresh an old same-version cache); prove actual materialized
bytes and cold macro behavior. Do not clear global caches.

Run meaningful red/green focused controls, complete tail suite, mandatory final
make check and committed citations on repaired source; package/browser proofs
where their inputs changed. Retain prior evidence with applicability, warnings,
selection denominators and actual failures. Update allowed execution/proposed
and canonical closing reports with correction02/current source, preserving old
sections; don't edit plans/ledger/reviewer record or commit shared planning.
Return clean exact commit and ownership only after processes finish.

All authored helper/script/orchestration/validator/evidence/JSON/command logic
MUST be Lykn; native CLI direct invocation/simple lifecycle only. No Python
execution/parity exception. Product compiler Rust/JS edits permitted, runtime
test/helper logic Lykn; generated outputs ignored target/. No integration,
rebase/cherry-pick/push/remoteCI/GitHub/publication or model fallback. Persist
through bounded implementation and gates; surface only a concrete material
counterexample if broader scope truly becomes necessary.
