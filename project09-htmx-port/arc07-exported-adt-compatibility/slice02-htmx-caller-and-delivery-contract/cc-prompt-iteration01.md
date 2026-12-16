# CC refinement 01 — execution preflight correction

This is the current Slice02 assignment, refining `cc-prompt.md` without changing
its reference/readiness scope or acceptance criteria. Required-full: this
prompt, original prompt, current slice plan and ledger. Continue the original
two-case upstream assignment after coherent preflight; do not ask for the same
authorization again.

The CC initially treated default filesystem read-only roots as a categorical
bar on canonical artifact writes and did not try the supported escalation flow.
Use `tools.exec_command` with `sandbox_permissions: "require_escalated"` for
the actual scoped planning write/build/server operation. This is the normal
approval mechanism required for outside-root writes, not a safety bypass.
Existing Operator authority covers this exact slice artifact home. If automatic
review actually rejects an action, preserve its stated reason and report it;
do not substitute unauthorized output locations or claim a rejection from a
read-only preflight alone.

CDC explicitly dispatched the CC using `model: "gpt-6-luna"`,
`reasoning_effort: "high"`, `fork_turns: "none"`; the tool accepted that
configuration. Distinguish applied dispatch settings from backend self-report,
which remains unknown if the context cannot inspect it. Do not infer that
defaults were used merely because self-report is unavailable; no substitution
or fallback is authorized.

CC also claimed complete source AGENTS coverage at lines 1–124. The immutable
`72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830:AGENTS.md` is 197 lines, independently
confirmed by CDC. Load it in bounded contiguous ranges (e.g. 1–120, 121–240
through EOF), recover other known truncations, and preserve the inaccurate
claim plus its correction in the intake record. Counts alone are not reading.
Then record a source-cited readback and proceed under the unchanged contract.

You own only Slice02 `artifacts/` and fresh scratch `target/` output. CDC owns
plans, ledger/status and Git. No actual Arc02 caller is available, so product
adoption/no-op, product code and candidate parity remain held. No Python
execution is permitted. Helper/script/orchestration/validator/evidence/JSON/
command logic must use Lykn; no alternative handwritten scripting is authorized.
Use native shell/CLI only for direct invocation/simple filesystem lifecycle.
No mocks/fakes, generated-output hand edits, Git identity edits, gate bypass,
remote mutation, merge/push/publication or separate Arc02 implementation.

Return this preflight correction and all original bounded readiness/oracle
evidence to CDC. This is the first refinement; preserve the five-iteration
limit and independent-review boundary.
