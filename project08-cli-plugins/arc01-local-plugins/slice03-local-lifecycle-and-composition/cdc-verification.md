# CDC verification — Slice03 local candidate

2026-12-08. CDC /root/cdc_arc01 requested gpt-6.1-sol/high independently
reviews CC /root/cdc_arc01/cc_arc01 requested gpt-6-luna/high. Requested
settings are not claims about unreported backend identity. CDC wrote no
production implementation or repair. Candidate source is
dacb3a7968c367995a6ed15f0cfff75694019cb8; CC planning return
4dee47b3ac55c36756f411f657f10536df491d04. Both were clean at handback;
release/0.6.x remains82f1b65b92529979afd6c624183912ca31453927.

## Scope and independent checks

CDC loaded the complete592-line native harness, both new Lykn fixtures, all
eight example files, all three final public-doc additions, actual source/gate
commit history and complete CC planning return. Early working-file/doc reads
were followed by the final committed diffs. Exactly14 source paths changed in
the main S03 commit76d4c4fb; production code/dependencies/compiler are unchanged.
Two later same-README-only commits e8e3e7a6/dacb3a79 clarify grants and the
no-numeric-exit condition. All three messages have real contiguous trailers.
CC's full gate belongs to76d4c4fb; CDC's gate below is the final docs identity.

CDC independently ran focused207 binary/5 lifecycle/8 project/4 executable/
16 permissions/1 scaffold, all zero failed/ignored/filtered, exit0. Original
output: ignored source target/lykn/cdc-s03-focused.log. Canonical make check
on finaldacb3a79 used the known narrow network route from outset and exited0:
Rust workspace including99 CLI-lib/207 binary/1217 language-lib, JS/Lykn1578
tests/67 steps, docs482, normal dependency/build/lint/format/syntax gates.
Original output: target/lykn/cdc-s03-check.log. Committed-HEAD citations reran
64 documents/601 historical citations, exit0. No gate was weakened.

Actual lifecycle tests observe ready and distinct stderr before sending input,
then echo and exit23 for both adapters. Independent reader events are retained
across stream ordering; post-SIGINT cleanup may arrive after host exit. The
owned group guard cleans even after leader exit. SIGINT checks provider PID
disappearance before guard teardown and host signal2. Child-only SIGTERM waits
for the exact command-specific stderr and host1. Rust's safe process_group
API/native kill are Unix-gated; no custom product handler or dependency exists.

Copied delivered example tests start from its actual consumer registration,
inspect all five context fields and exact tail, helper edit/rerun, NotCapable
without grant, scoped allow success and a positively failed consumer build.
Mixed executable/source catalogue, core escape/argument and invalid-entry
controls also independently pass. Existing S01/S02 gates preserve their
stronger exact-context/parser and config/import/lock/source-failure controls.

## Public workflow and actual foreground PTY

CDC copied the delivered provider/consumer into owned ignored source
target/lykn/cdc-arc01-example-dacb3a79. Actual absolute target/debug/lykn
list/help/normal command succeeded with the distinctive helper, consumer cwd,
five-field JSON context/actual host and exact two-words argument. PATH lykn
was not used. A second explicit executable registration pointed at the actual
installed /opt/homebrew/bin/deno and the Lykn-built program, with only explicit
context env grants; its normal invocation gave command exec-tool in context.

Initial direct tool-owned PTY source invocation reported ready/PID99268, but
Ctrl-C returned only^C and tool exit1, without an observed cleanup marker;
kill0 found that PID absent. It also emitted these Deno cache observations:
CannotOpen node_analysis_cache_v2, retry, then in-memory-cache fallback. This
limited observation is retained and is not claimed as cleanup success or a
diagnosed product defect. No causal explanation for the cache messages is
asserted.

CDC then used a persistent actual interactive /bin/bash --noprofile --norc
PTY so the terminal remained open when the foreground Lykn host exited.
Through public CLI, source-provider watch printed READY/PID2778, Ctrl-C printed
LOCAL_TOOL_CLEANUP, shell echo $? reported130, and native kill0 reported no
such PID. The explicit executable-provider watch likewise printed READY/PID3241,
Ctrl-C cleanup, shell130 and absent PID. Both owned shells were exited normally.
This is actual terminal input, separate from automated process-group signals.
No whole-descendant or host-only-kill cleanup guarantee is inferred.

## Row accounting and remaining gate

| Row | Independent evidence / current disposition |
|---|---|
| S03-01 | Reproduced both-adapter live stream/echo/23, current focused/full gate. |
| S03-02 | Reproduced both-adapter group cleanup/host signal2/provider disappearance and both actual macOS PTY cleanup/shell130. |
| S03-03 | Reproduced selected-child SIGTERM with exact named abnormal-child stderr/host1. |
| S03-04 | Reproduced mixed catalogue/core/duplicate/error controls plus accepted S01/S02 regression routes. |
| S03-05 | Reproduced copied actual example, context/tail/cwd, helper refresh, permission contrast and broken consumer; manual public commands too. |
| S03-06 | Complete final additions read; actual public workflow and final accurate selected-child/grant wording reproduced. |
| S03-07 | macOS population independently witnessed; Linux exact-candidate population remains open and requires separately authorized route. |
| S03-08 | Current final-HEAD focused/full/citations independently green above. |
| S03-09 | Scope/identity/intake/return/ownership inspected; retrospective/final closure and fresh arc review pending remaining gate. |

S03 and Arc01 are not accepted yet. Linux cannot be replaced by host-only
evidence; no remote/environment action is authorized. The separate Ubuntu
proposal is prepared for fresh independent review and Operator approval.
No Arc02 or later arc started.
