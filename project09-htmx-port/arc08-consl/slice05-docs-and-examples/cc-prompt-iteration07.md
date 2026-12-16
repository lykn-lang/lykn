# Slice05 iteration07: exact lesson-fidelity dispositions

This preserves a narrow root-approved documentation refinement during the first
implementation. It is not a failed final review cycle; all initial and numbered
prompts remain intact. Same Sol6.1/high CDC, Luna6/high main CC and distinct
Luna6/high reviewer; no ownership or model change. Main CC owns all returned
Book worker files and must continue independent source commit/full-gate progress.

## Actual source and prescribed correction

CDC read the whole current `src/part2/chapter7/1-func.md` in the dedicated Book
worktree at c76ab71 plus current migration edits. Its clause and Void Functions
prose falsely says an unannotated single-clause func emits no return. Actual
accepted CLI output and source Guide00 say an unannotated single-clause func
returns its last expression, while explicit `:returns :void` suppresses that
return. Root explicitly approved this small touched-lesson fidelity repair.

In ONLY that chapter, correct both prose statements and the affected abridged
log-message JS display to show `return consl.log(msg);` for the unchanged
unannotated example. Explain that native log returns undefined, and explicit
`:returns :void` requests no last-expression return. Preserve greet-and-log,
its logging order, typed return lesson, attribution and all unrelated examples.
Do not change compiler behavior or imply that all unannotated constructs share
one rule. Compile the exact shown fence with the actual CLI and inspect emitted
output; exercise it through the same real staged consumer if any executable
example is changed. Existing focused Book gate and final whole-Book build/review
remain required. Record actual output and the correction in reproduction.md.

The language SKILL's old unsupported Counter `:args ((Counter c))` form was
corrected by CC to supported `:args (:Counter c)`. CDC/root accept this as a
narrow documentation fidelity repair only if the prose describes a typed
parameter binding rather than falsely promising constructor destructuring.
CC reports a real staged invocation yields `{ tag: "Counter", count: 42 }`
with two nonfatal constructor-shadow/unused-binding warnings. Preserve that
source/stdout/warnings, the original parser-error baseline, intermediate 9/3
and 10/2 SKILL results, and final12/0 result. Root independently established
baseline8/3; candidate outcomes are not baseline. No compiler/type-system fix
or unrelated runtime cleanup is authorized.

## Readiness, ownership and proof

Read this full refinement and both exact touched lesson sections before editing.
Existing plan/ledger/AGENTS and prior required guides remain binding; recover
contracts lost across compaction. Record readback in existing reproduction.md.
CDC inspected actual current chapter, the SKILL diff, actual Guide00 return
contract and the root-approved disposition. The design fixes observable claims
against real emitted code, not compiler semantics; checks distinguish the old
false prose from the preserved program. Source SHA and Book SHA are separate
review inputs. All four CD rows and whole-slice acceptance stay open until their
declared evidence is reconciled. Root-only release integration/push authority
and no Book promotion remain unchanged.

All helper/orchestration/validator/evidence/JSON/command logic stays Lykn. No
Python execution or authored JS/Node/Ruby/etc; shell only direct invocation and
simple lifecycle. No mocks/fake logger/CLI/services/harness or second repo
behavior implementation. No Git identity/config changes, contributor fetch,
rebase, merge, cherry-pick, push or release. Preserve others' work and commit
only explicitly owned source/Book paths with normal hooks and physical trailers.
