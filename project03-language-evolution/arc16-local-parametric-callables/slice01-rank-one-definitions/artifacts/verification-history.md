# Verification history

Compiler task `codex/p03-a16-c1` from `7afe1df8` in
`lang/.worktrees/p03-a16-c1`. Book task `codex/p03-a16-c1-book`
from `9c769baf` in `.worktrees/p03-a16-c1-book`. The existing
[Arc04 acceptance](../../../../project11-adt-research/arc04-local-parametric-adts/closing-report.md)
establishes the prerequisite. Nothing here changes either release tip.

## Drafts before the first combined run

Luna 6 High used separate Rust and Public source lanes. The native
library run first hit OS permissions on Deno processes, an obsolete
binding-site oracle, and subsequent drafts required coverage of the
CLI **binary** in addition to its library. The new binding test
distinguishes the value name and arguments from the type parameter.
The first native focused tests passed before the actual coordinator
run exposed the missing stored call, incomplete contextual signature
and loss of primitive evidence. Public focused tests also preceded
the [teaching replay](teaching/README.md). See the [independent
checkpoints](independent/cdc-checkpoints.md) for over-rejection,
mutation, escape and the fixture revisions. Intermediate results
are evidence about drafts only.

## Gate 1 and the CLI migration

At the first staged delta `1efdba00`, the repository lint stage passed.
The CLI binary suite stopped at 295 passes and one failure. The old
test expected every list head to fail as a malformed name. A generic
head nested in a function or method now gets the specific top-level
restriction instead. The new tests retain the generator, malformed,
quoted/data and object-key distinctions. A separate check for an
unobservable binder exercises check, checked compilation and stripping.
CC's focused CLI rerun passed 297 tests. The formatting check caught
the test patch and `cargo fmt -p lykn-cli` corrected that file.

Although the full suite had stopped, dist, classic and size were
available as separate checks. The 12 teaching and 23 scope cases
passed on all 210 build/CLI/classic combinations and 70 dist
combinations. CDC independently ran 59 cases plus two separate
mutation controls. Keep corrected fixture histories separate.

## Gate 2 and preserving pre-existing errors

The CLI test adjustment yielded delta `bb29afa5`. The full suite
passed, including 1,896 tests with 121 steps and 498 documentation
tests. The [retained suites](../../../../project03-language-evolution/arc14-applied-adt-matching/artifacts/typed-prefix/replay.md)
then exposed a regression. A native wording change turned ten
PT-06 observations into uncategorized rejections and changed nine
matched legacy diagnostics. These programs still failed at the correct
positions. Neither old verifier was changed. The native author limited
the new error context to generic callables and added a paired diagnostic
test. That edit changed the source hash during the combined run, so
gate 2 cannot establish the corrected candidate.

## Gate 3 and diagnostic quality

The diagnostic preservation delta `c6be3041` restored 204/204
constructor observations and 92 live executions. Matching and nested
suites passed 276 and 72 checks on each stage. The sequence cases
passed 168 checks per stage. These counts include shared classic
controls. All 60 generated pairs in the match suite agreed byte for byte.
The [Project11 comparison procedure](../../../../project11-adt-research/arc04-local-parametric-adts/artifacts/acceptance/candidate.md)
identifies the inputs. Use the existing case lists and final verifiers.

The independent review of actual rejection text still found a gap
in C1. The old native conflict omitted the binder and first origin.
Its unresolved-call diagnostic lacked the missing slot and local repair.
Public showed origins without the competing types. See
[correction 03](../cc-prompt-iteration03.md). The same compiler exit
status alone cannot distinguish those messages.

Gate 3 stopped at the freshness check while correction 03 changed
the Public source. The retained controls above establish the legacy
diagnostic repair only. The stale build did not run the JS suite.

## Gate 4 · frozen candidate

The final patch SHA-256 is
`567e77215de3971af6f5c8b38af176cfb74650348b873f862e6274e259e1abfe`.
The coordinator staged all 17 paths together before rebuilding.
The paired Book commit is `94724827f3424b7f4a59a4379353147858e67f95`.
The new CLI passed 14 executable fences in the two Book chapters
(three skipped) and 149 in guides 00 and 06 (five skipped).
Formatting and kernel capture used the same CLI. Running the checked
and stripped identity programs each printed `42 tea`. The stored
call printed `42` and the contextual empty example printed `true`.

The final private commit `4c124abfc76759fdeacb4bb2e174676fe4f6971c`
matches that frozen patch byte for byte. The [coordinator packet](teaching/replay.tar.gz)
has SHA-256 `832b93a0ee1b96a4b52c5d229da12d3823ffc6c5e785768ec2aadb0533a05f74`.
Inspect `gate4/` for the final log, pins, patches, product hashes,
docs, shapes and post-commit cited paths. The three earlier gate
directories contain the preceding attempts. The two earlier retained
trees preserve the diagnostic regression and repair respectively.
Use the [teaching replay](teaching/README.md) to regenerate observations.

From the compiler root run `make check`, then `bin/lykn dist`.
With Deno 2.7.7 first on PATH for the last two commands run
`bin/lykn build --browser` and `make bundle-size-check`. Use Deno
2.9.6 for the normal tests. Compare the canonical expander with
its embedded, build and dist copies. Run `make check-cited-paths`
on the committed tree. The Book used `make test-build` and
`make build-mdbook`. The two target chapters were inspected in
generated HTML and EPUB. No live browser review was performed.

The final checks passed with 1,897 suite tests and 121 steps, 498
documentation tests and the Rust and lint gates. All four expander
copies agree. Browser compiler size rose from 104,395 to 107,105
gzip bytes, leaving 3,487 under the existing 108 KiB limit.
All 280 teaching and scope observations passed. In `retained/`
the sequence, match and nested replays passed 168, 276 and 72
observations per stage including shared classic cases. All 60
generated pairs agreed. The 34 constructor sources yielded 204
matching observations, 92 executions and zero differences.
