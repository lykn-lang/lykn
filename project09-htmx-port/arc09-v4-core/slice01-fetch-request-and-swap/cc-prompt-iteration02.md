# CC refinement02 — gate captured identity and event order

2026-12-17. Execute Project09 Arc09 Slice01's second refinement and return to
the assigned independent CRC. Predecessor
[cc-prompt-iteration01.md](cc-prompt-iteration01.md) and initial prompt are
preserved. Baseline is committed clean
`c91d03ebbf423e8a8af0bf303865ccac0d5f2910`, branch
`codex/project09-arc09-core`, in the existing app-managed source worktree
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`.
This is refinement02 of five, not a reset. All RF01–07 remain open; no IAB run
or native-readiness release has occurred.

## Authority and intake

The Operator's Arc09 Autonomous Mode and endpoint remain unchanged. CDC
`/root/htmx_v4_cdc` retains Project09 canonical planning/index and design;
Operator-selected Sol6.1/high is the requested profile, not backend proof.
CC `/root/htmx_v4_cdc/v4_a09_s01_cc` and distinct independent CRC
`/root/htmx_v4_cdc/v4_a09_s01_crc` retain their explicit GPT-6 Luna/high
assignments. Root exclusively operates IAB. You are not alone in the codebase:
preserve others' edits, never reset/stash/revert them. No source integration,
remote action, other arc, compiler repair or dependency upgrade.

Allowed authored repair: `examples/htmx-v4/fixture/observer.lykn` only, plus
existing ignored output/implementation record and owned scratch. Other example,
server/protocol, product and test bytes remain unchanged. Report an actual
additional defect before expanding this repair. Keep all original inputs,
failures, issued prompts and earlier source identities.

All authored helper/script/orchestration/validator/evidence/JSON/command logic
must be surface Lykn. No Python execution is permitted; no temporary exception.
No handwritten JavaScript/Node/Ruby/Fennel/shell-program replacement, mock/fake
service/Fetch/DOM/CLI, fabricated events/receipts, generated-file edits, package
installs or second htmx implementation. Native direct Git/CLI/cmp/shasum and
simple filesystem operations remain allowed. Use explicit cwd, correct existing
Cargo+Deno PATH and absolute owned cache/lock/output paths; no safety-bypass flags.

Required-full before edits: this prompt, sibling slice-plan/ledger, and
[c91 independent readiness return](artifacts/refinement01-crc-readiness.md).
Required-section: initial prompt §§C–E (public lifecycle, native oracles and
return); refinement01 authority/policy, literal HTTP table and remaining gates;
source AGENTS; c91 observer's module state, `phase-*`, `witness-passes`,
`ref-snapshot`, `post-ack`, `capture-event` and listener wiring (read complete
function bodies/dependencies). Required-data: enumerate the observer's eleven
subscribed lifecycle names and map each to ctx identity or task-only correlation.
Read relevant source Lykn guidance on values/references, strict `=` equality,
cell/express and native receivers; reload lost contracts. Record actual loaded
ranges/query results and a source-cited contract readback in the existing
`target/lykn/arc09-s01/implementation-record.md` before dependent edits. Recover
truncation; a hash or another context's summary is not a full text read.

## Findings, binding behavior and worked repair

The unchanged [CRC report](artifacts/refinement01-crc-readiness.md), SHA-256
`55ee31e6858b93102326d9ab8fc785b403d35e8a1008b5db5053bbfb2a1dd435`,
finds RF02 terminal-only identity gating and RF04 count-only phase gating in c91.
`ref-snapshot` captures actual strict sameCtx/sameRequest against config-held
objects, but `witness-passes` checks only its terminal snapshot. Existing counts
do not check arrival order. These are observer oracle gaps, not product findings.
The e250→c91 change was only the 24-line local shadow-name rename; it repaired
lint and did not resolve either gap.

Binding: every captured ctx-bearing lifecycle phase for the same request key
must have sameCtx===true and sameRequest===true. False, null or missing fields
fail. Task-only before/after:settle retain the actual task correlation; do not
invent ctx/request fields for those events. Preserve every existing phase count,
missing-shape, FormData, bodyUsed, cancellation, DOM, task, indicator/control,
terminal cleanup and sticky failure check. A later valid terminal snapshot or
HTTP ACK cannot erase an earlier bad observation.

Recommended private implementation: fold the existing captured `events` array
for the current key in arrival order. Retain the first actual ctx-phase snapshot
whose strict identity fields are not both true; preserve its phase/fields for
diagnostics and require no such failure in the existing `witness-passes` result.
Also compare captured lifecycle names with the following fixed case sequences.
Private names/local loop mechanics are discretion; no generalized verifier or
new fixture/test framework. Use a cell only for genuine evolving fold state,
read it with `express`, and inspect emitted strict checks and actual array/cell
receivers. A mere count of true values or truthiness test is insufficient.

Use these exact observed-event sequences (all names prefixed `htmx:`):

- Ordinary non-204/non-418: `config:request`, `before:request`,
  `before:response`, `after:request`, `before:swap`, `before:settle`,
  `after:settle`, `after:swap`, `finally:swap`, `finally:request`.
- HTTP418: insert `response:error` immediately after `after:request` in that
  sequence. Existing response/status/body/DOM witnesses still apply.
- HTTP204: `config:request`, `before:request`, `before:response`, `after:request`,
  `before:swap`, `after:swap`, `finally:swap`, `finally:request`; no settle events.
  Keep actual target content unchanged from that request's config-time baseline.
  Do not require bodyUsed=true after reading a bodyless204 Response.
- Before-request cancellation: `config:request`, `before:request`,
  `finally:request`; retain actual preventDefault/held controls then cleanup.
- Config cancellation: `config:request` only; no issue/finally or application HTTP.

These are the already listened-to phases, not a claim that upstream emits no
other public events. Pinned b3ad39a source grounds the sequence: config return
515 before issue try568, request events586–631, swap1268–1325, none-style early
return1369, settle1486/1502 and default noSwap203. Both normal settle events are
task-only. Capture the first observed order mismatch/missing phase and expose it
through existing failed-terminal/receipt diagnostics; never sort the trace.

## Proportionate proof and return

The old predicate could accept an intermediate clone or reversed phases with a
valid final snapshot. CRC must inspect the new source/emission path showing why
that observation now fails, including false/missing fields, missing/duplicate/
out-of-order phases and legit task-only exclusions. Do not fabricate browser
events/ctx or add a synthetic replay suite. Existing real native runs provide
actual positive phase values; root/CRC will additionally inspect raw ordering.
No new browser page, stimulus, server route or extra acceptance gate is requested.

Build the actual example with the pinned source-built CLI; inspect generated
registration, strict equality, fold results/cell reads and fail-closed terminal
path. Commit only the observer path with `git commit --only` and both contiguous
trailers below. Run required full `make check` on the exact committed candidate,
capturing actual stdout/stderr and exit in owned target logs from the start.
Do not chain test-docs again, weaken lint or change dependencies. Preserve any
failure and report the exact cause before a scope change.

Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>

Propose retaining unchanged package/server/protocol evidence by exact byte
comparison: c91 independent build/dist5, cold1/1 and IIFE are narrow reproduced
checks; eight real HTTP predicate controls have separately been reproduced.
CRC decides applicability. The c91 full make success is CC-attested with a
truncated tool transcript/no complete make log; do not invent historical logs.
Keep first PATH/installer failure and digest-transcription correction explicit.
Observer emission/served bytes must be rebuilt and re-reviewed at the new commit.
All four real browser modes and independent RF dispositions remain required.

Return exact commit/diff/status, commands/exits/log paths, generated identities,
first-failure diagnostic shape, retained-evidence comparison and unrun claims.
Do not start a browser or serve mutable targets while checks regenerate them.
Freeze an owned byte-compared actual served copy only after final outputs are
ready; send CRC exact source/output/route inputs for readiness. Root receives the
precise upstream-first IAB packet only after independent clearance. Stop at the
returned candidate pending that review; no push/integration/row closure by CC.
