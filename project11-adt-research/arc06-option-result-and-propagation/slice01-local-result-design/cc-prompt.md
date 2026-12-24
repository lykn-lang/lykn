# S01 · Produce explicit controls for the Result decision

Use [slice plan](slice-plan.md), [ledger](ledger.md), the
[parent matrix](../arc-plan.md#propagation-contract), [proposal](../../artifacts/option-result-api-proposal.md),
prior [Arc05 trial](../../arc05-parametric-callables-and-modules/artifacts/acceptance/README.md)
and AGENTS.md. Dedicated branch and worktree in the plan. Retain
durable evidence under this slice's artifacts/ through coordinator import.
CC writes only target/local-result/cc, CDC only target/local-result/cdc.
No contributor Git writes, shared builds, package creation or compiler edits.
Use Lykn for all research tooling, scripts, validators, command construction,
JSON and evidence processing. No Python execution or parity exception.
No Ruby, Fennel, handwritten JS, Node or shell logic. Direct CLI calls and
ordinary filesystem operations only. Preserve failed attempts.

**Luna 6 High CC.** Implement LR-01/02 as private Lykn controls. Begin
with a concrete local nominal Result and explicit match in a function.
Use the real fs macro from target/fs/current, a finite numeric n and
value-first synchronous helper calls. Compare successful zero and 41,
unreadable or absent path, malformed JSON, non-record, absent n, explicit
null, wrong type and failed validation. Preserve source path, field,
original exception and stage. Distinguish expected host failures from
unrelated thrown values. Record which stages ran. Test skipped branches,
eager vs lazy fallback, callback failure propagation, nullish adaptation
and wrong-family behavior. Use actual outputs and assertions. The
existing generic example may supply a separate helper control. Limit
to the private read path. Use both native modes for files and exercise
the pure control on Public and browser checked APIs as feasible. Use
explicit returns at source callable boundaries. Do not invent try!
support. Keep the source readable and report unsupported cases.

**Sol 6.1 High CDC.** Independently test LR-03 against actual compilers.
Use separate controls for statement return, return inside an initializer's
value match, nested callback, and ordinary try initializer. Compare native
checked and stripped and Public/browser checked routes. Record compile,
parse, run, downstream effects and actual lexical target. Check concrete
Err identity, skipped effects and positive control. Preserve diagnostics.
Review the draft contract, prelude baseline and CC results independently
once ready. Reproduce representative positive and negative cases.
Report row-by-row with limitations and Operator holds.

Use isolated generated paths, the provided bin/lykn, current project.json
and cached-only Deno. A compile pass alone cannot settle a runtime row.
Report exact commands, versions, attempts and findings in report.md.
Routine fixture authoring may continue while preserving errors. Stop
at a genuine design conflict or after five corrective cycles. No S02.
