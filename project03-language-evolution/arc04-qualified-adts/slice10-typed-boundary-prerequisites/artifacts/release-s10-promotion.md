# S10 release promotion

On 2026-12-14 the operator authorized integration of the two accepted S10
checkpoints, followed by TB-02 formal-parameter work. GitHub release
`af817e59` included three intervening CLI commits, covering the command
catalogue, its test-scoped import correction, and native formatter routing.
Both S10 patches replayed unchanged. The builtin guard commit became
`0aea6e2b`. The selected clause-body projection commit became
`62120687d14f979787f9561bfc7dddc22a8f4897`, tree
`06ec841c9bb9c3df3efdc6b4b0309bf3faf939bf`. The published original task
branch preserves the original source receipts.

Sol 6.1 High independently accepted the exact replayed candidate. Full
`make check` passed, including 1,732 JS/Lykn tests with 80 steps and 485
documentation tests. The record retains 15 skipped documentation blocks
and an initial sandboxed file-read failure before the authorized retry.
Native checked and stripped fixture runs passed. Focused public/browser
runs covered 31 builtin guard and nine selected projection observations.
Cold copied-CLI M6 passed 20 byte comparisons, the 103-test retained
population with six steps, and both separate focused populations. Four
formatter integration tests and a standalone release binary smoke passed.

The local and GitHub `release/0.6.x` refs fast-forwarded from `af817e59`
to `62120687`. Direct GitHub ref readback confirmed the exact tip.
[Release commit](https://github.com/lykn-lang/lykn/commit/62120687d14f979787f9561bfc7dddc22a8f4897)

The hosted [release CI run](https://github.com/lykn-lang/lykn/actions/runs/49415260073)
completed successfully at this commit.

The [independent replay packet](release-s10-promotion-replay.tar.gz) contains
the reviewer disposition, exact commands, ancestry and validation receipts.
Its 479 entries have archive SHA-256
`c371d2b82478fc4987851ea300e4148afcf7afef4d52f115efb031f381572d2f`.
Formal-parameter and iterator projection remain under TB-02.
