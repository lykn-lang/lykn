# S03 CC return — candidate, not acceptance

## Candidate identity

CC returned source branch `codex/cli-plugins-local` at
`dacb3a7968c367995a6ed15f0cfff75694019cb8` in
`.worktrees/0.6.x`. Release ref is unchanged at
`82f1b65b92529979afd6c624183912ca31453927`. Source worktree was clean at
return. Source commits:

- `76d4c4fb1ea8761673c720d0347a0564ffa6075f` — lifecycle test, Lykn fixtures,
  paired provider/consumer example and linked docs.
- `e8e3e7a60a9e1d2c27e876cd6702557546969b51` — corrected example grant text.
- `dacb3a7968c367995a6ed15f0cfff75694019cb8` — qualified command error to the
  provider-no-numeric-exit case.

All commits used explicit source paths and actual LF-separated Codex/Billo
trailers. No production behavior, dependencies or generated output changed.

## Evidence and dispositions

All rows below remain **open** for independent CDC review; CC attests the
following observations only.

| Row | CC attestation | Remaining independent evidence |
|---|---|---|
| S03-01 | Both adapters: live READY and stderr before input, echo payload, exit23. | CDC reproduction. |
| S03-02 | macOS process-group SIGINT: cleanup marker, provider termination, host signal2 for both adapters. | Actual macOS foreground PTY Ctrl-C and Linux population. |
| S03-03 | Direct selected-child SIGTERM: exact named host diagnostic and exit1 for both adapters. | CDC reproduction. |
| S03-04 | Mixed catalogue: valid providers execute; duplicate, malformed and core-collision names disabled; help, escaped core, and invalid core args preserve core ownership. | CDC reproduction. |
| S03-05 | Copied tracked example: help/run, exact native tail and five-field context, helper edit-rerun, broken consumer build, NotCapable denial and scoped read grant. | CDC reproduction. |
| S03-06 | README, CLI guide, Lykn skill and example describe the reproduced workflow and bounded lifecycle behavior. | CDC documentation review. |
| S03-07 | Local macOS process-group signal evidence as above. | CDC PTY and separately authorized Ubuntu/Linux exact-candidate evidence remain open. |
| S03-08 | Focused tests passed 207/5/8/4/16/1. `make check` exit0 on `76d4c4fb`; final-doc HEAD citation check passed64 documents/601 historical citations. | CDC full gate on exact final source HEAD. |
| S03-09 | Scoped source commits, preserved fixtures and this row walk are returned. | CDC verification/retrospective and fresh Arc01 composition review. |

`make check` output is preserved in ignored `target/lykn/s03/make-check.log`;
it belongs to product/test candidate `76d4c4fb`. The final two commits change
only example README wording and did not receive another broad CC gate. Final
HEAD `dacb3a79` did pass `make check-cited-paths` (64/601). Do not conflate
these identities. The Unix group witness is not a PTY witness, and no Linux
VM, workflow, remote CI or other external action was run.

Initial fixture mistakes and their corrections are recorded in
`artifacts/execution-notes.md`; all current focused routes pass. No acceptance,
waiver, row closure or next-slice work is asserted.

## CDC current disposition — local review complete, slice open

The CC attestations above remain historical and accurately attributed. CDC now
independently reproduces finaldacb3a79 focused207/5/8/4/16/1, canonical full
gate (JS1578/67, docs482, Rust workspace) and citations64/601. Both actual
persistent-shell PTYs show source/executable READY→CLEANUP, shell130 and absent
provider PIDs. The fresh no-edit reviewer independently reproduces all six
native populations, reviews the real assembly/workflow and finds no actionable
issue; its actual report is ../artifacts/fresh-review.md.

Seven S03 rows are done; S03-07 Linux and S03-09 final closure remain open.
Local validationa0e0e559 contains only the reviewed workflow above product
dacb3a79; source task branch was restored clean. Exact proof/refspec/effects
are in ../artifacts/ubuntu-witness-proposal.md for root's Operator approval
routing. No push/CI execution occurred. Retrospective remains explicitly
interim; neither S03 nor Arc01 is closed. No later arc started.
