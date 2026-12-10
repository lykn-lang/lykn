# S02 CC execution notes

## Intake and ownership

S02 initial packet was issued at planning `24288443` from accepted S01 source
`edc54b6d141a5989a4a95a3fe8226579a1e7224c`. Correction01/5 is the current
assignment at planning `a7ff8ace`; the preserved
[initial packet](../../slice02-staged-reference/cc-prompt.md),
[correction](../cc-prompt-iteration01.md),
[slice plan](../slice-plan.md), [ledger](../ledger.md),
[CDC Review01](../cdc-verification.md), and Arc03 contract govern. The source
home is `.worktrees/0.6.x` on `codex/cli-plugins-scaffolder`; S01 was accepted
9/9 at `edc54b6d`. Source/index was revalidated clean at `fc0c0f05` when
correction01 issued. CDC retained planning ownership throughout this execution.

The readback kept two distinct one-child routes: an ordinary noncore public
`lykn-project` registration invokes the canonical `@lykn/plugin-create` `./cli`
with consumer-owned exact grants; separately, the core facade creates a child
that runs normal build/test/dist, is relocated as its full dist workspace, and
is consumed by a separate public package registration via `plugin link` after
the original source project is removed. No registry lock/cache was fabricated,
no provider or consumer source was substituted, and no grandchild route was
added. The carried S01 prose corrections describe a source-only greeting
project and state that inspect reads `LYKN_PLUGIN_CONTEXT` only.

## Chronology and preserved first failures

On initial source candidate `fc0c0f0504bff46e9806babad1756bcb2c530fc3`, four
focused self-check attempts exposed test-fixture mistakes. These were initial
self-checks, not four formal correction passes; correction01 remains pass 1/5.
The listed raw receipts were copied byte-for-byte (`cmp` exit 0) from the
ignored source logs:

1. [Initial focused receipt](evidence/initial/focused-plugin-create-initial.log):
   exit 101, 6/7 passed. The staged invocation used `test-plugin Ada`, while
   the generated command is `test-command`; the CLI returned status 2,
   `unknown command Ada`.
2. [First correction-named receipt](evidence/initial/focused-plugin-create-correction01.log):
   exit 101, 6/7 passed. The first staged read grant pointed at the declared
   package asset rather than its actual `target/lykn/build/test-plugin/templates`
   path; Deno reported `Requires read access` for the built greeting asset.
3. [Stage-grant receipt](evidence/initial/focused-plugin-create-stage-grant.log):
   exit 101, 6/7 passed. Removing the declared asset produced the correct
   selected-local status 2 `missing plugin asset` diagnostic, while the
   assertion still expected runtime status 1.
4. [Local-recovery receipt](evidence/initial/focused-plugin-create-local-recovery.log):
   exit 101, 6/7 passed. `unlink` retained the local state file with an empty
   `commands` object; the fixture incorrectly expected the file to disappear.

The filename `focused-plugin-create-correction01.log` predates the formal
CDC correction and does not change the correction count. The [dirty package
inventory attempt](evidence/initial/package-list-dirty.log) is also preserved
byte-for-byte (`cmp` exit 0): `cargo package -p lykn-cli --list` refused the
uncommitted tracked changes and explicitly requested `--allow-dirty`. No dirty
override was used. A clean committed candidate later produced the successful
inventory below.

## Correction01 result

The four allowed correction paths were committed in
`c4d5985c7693b64ee51d9f5bfd890aa43147dab6` with explicit `git commit --only`
and contiguous, real-LF Codex/Billo trailers. The source tree was clean at
handback. The correction supplies the separate-consumer `scaffold-tool`
registration, correct public `./cli` and exact read/write grants; makes the
consumer walkthrough distinguish disposable original-source removal from
normal retained source/lock development; clarifies non-Git behavior,
metadata-only top-level help/list, selected-stage continuity, and the
not-prepared package after unlink; and asserts the exact version-1 linked state
including canonical staged root and replacement runtime arguments.

The missing-asset control removes only the declared staged asset. It captures
the prior built asset bytes, confirms the prior built copy remains byte-equal
after the local admission failure, checks status 2, selected-local path and no
greeting, then restores the original source bytes and observes recovery.

The [correction01 focused receipt](evidence/correction01/focused-plugin-create-c01-final.log)
is a byte-identical copy of source log
`target/lykn/arc03-s02/focused-plugin-create-c01-final.log` (`cmp` exit 0):
exit 0, 7 passed, 0 failed/ignored/filtered. The log records ordinary public
generation, core create, four named DSL tests, staged greeting/default/empty/
Unicode, exact inspect/context JSON, permission denial, missing asset/path,
recovery, unlink state and honest unprepared package status.

`cargo fmt --all -- --check`, `cargo clippy -p lykn-cli --all-targets -- -D warnings`,
and `make check-cited-paths` exited 0. The citation check accepted 64 documents
and 601 historical citations. `cargo package -p lykn-cli --list` exited 0 on
clean committed HEAD and listed all 16 canonical provider, README/LICENSE,
template and embedding inputs. The full unchanged `NO_COLOR=1 make check` on
`c4d5985c` exited 0; its original ignored capture is
`target/lykn/arc03-s02/make-check-c4d5985c.log` (not duplicated here). It has
50 Rust result records totaling 1,890 passed, the `plugin_create` target 7/7,
JS/compiled-Lykn 1,578 passed across 67 steps, and documentation 482 passed.
No warning diagnostic lines appeared; the final output was `All checks passed
(build + lint + test)`. The prior `fc0c0f05` full-gate capture remains at
`target/lykn/arc03-s02/make-check-fc0c0f05.log` as incomplete-candidate
history, not correction01 acceptance evidence.

No Linux run, public JSR publication/registry success, fresh final composition
review or independent correction01 acceptance is claimed. Earlier successful
candidate checks do not discharge those remaining conditions.
