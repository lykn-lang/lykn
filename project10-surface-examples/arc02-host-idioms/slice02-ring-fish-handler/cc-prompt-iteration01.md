# Iteration 01: add lesson descriptions to two example headers

## Inputs and readback

Read this prompt, [the initial assignment](cc-prompt.md), [the slice
plan](slice-plan.md), [the ledger](ledger.md), source AGENTS.md and the
complete headers and lesson comments in the three final examples.
Use the reloaded collaboration-framework v3.2.0 and the source Lykn
guidance already studied. Identify text extents and restate the exact
two-source repair and the unchanged runtime contract before editing.

The existing managed `lykn-project10-surface-examples/lang` worktree
must be clean on `codex/project10-surface-examples` at
`05dc30a31ffefd9d79c2e6d7f981fbba61a9893a`. Own only the two
sources identified below. Other work shares the repository and must
be preserved.

## Repair and reason

The reviewer reproduced one low-severity instruction-fit defect
affecting RH-01 and RH-03. The initial assignment requires a run
invocation and lesson explanation in each header. The ring and
fish files place their explanations inside their bodies. A short
header sentence makes the purpose of each file visible before the
reader encounters the callback plumbing.

- In `examples/surface/message-ring.lykn`, add one comment immediately
  before the existing Run comment. Suggested text is
  `;; A six-hop relay over native MessageChannels illustrates a finite ring.`
- In `examples/surface/fish-messages.lykn`, add one comment immediately
  before Run. Suggested text is
  `;; A fish owns its child list and answers requests through a native port.`

The exact wording is a recommendation. The placement, lesson meaning
and one-line addition in each file are binding. Keep the original
notices, existing comments, executable text, formatting, invocation,
handler replacement file and fourteen approved goldens byte-identical.
Do not change behavior or include other edits. The independent reviewer
will assess whether the previous runtime and scope evidence carries
forward. RH-03 still requires Operator acceptance of the final source.

## Verification and return

Show the complete two-line diff and `git diff --check`. Compile each
affected source to separate ignored or temporary paths using the real
release CLI. Compare the generated JavaScript before and after without
altering prior source files. Run both final sources through real
`lykn check`, `lykn lint` and `lykn run` with Deno 2.9.6 and the
same normal permissions. Compare the exact stdout to the initial
oracles. Preserve actual exits and compiler advisories. Note new
hashes and run a read-only formatter preview for the final layout.
Return the candidate commit and evidence. CDC will recheck the full
and composed gates at the final pin, and the reviewer will issue
a separate correction disposition.

Commit only these two source paths locally with existing identity,
normal hooks, the two required trailers and linear history. Use Lykn
for any authored helper, script, orchestration, validator, evidence
processing, JSON or command-construction logic. Shell use is limited
to direct commands and simple filesystem lifecycle. No Python
execution, fake substrate, new runtime infrastructure, dependency,
permission grant, external action or formatter edit is authorized.
