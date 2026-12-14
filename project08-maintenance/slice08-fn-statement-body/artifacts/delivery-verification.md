# Issue #13 delivery verification

2026-12-13. Reviewed source tree
`75b7e75d63cf0470f5a567bfab54720c1d0b56c6`, final commit
`78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a`, base
`0ad9890341de5350f9da662a52d8a9bd0f91ac70`.
The first commit for this tree, `965fbbadf1f8630870463c2d8502aa4adf7cbb02`,
was amended solely to put the two coauthor trailers on adjacent lines.
`git diff --exit-code` confirmed identical source.

## Production output

I staged packages with the actual `lykn dist` command in an isolated
checkout. I rebuilt the browser bundle with `lykn build --browser`.
A fresh standalone cache and a real Lykn macro triggered the CLI's
embedded compiler materialization. The macro's evaluation printed `42`,
and the materialized `compiler.js` and `expander-core.js` were byte-identical
to the checked-in JS sources.

Each route below compiled the exact issue callback and executed its emitted
module with Deno 2.9.6. Every generated program exited 0 and printed only
`ready\n`. The baseline browser bundle rejected the same source with
`if in expression position requires an else branch`.

| Route | Output file under `/private/tmp/lykn-13-delivery` |
| --- | --- |
| Native release CLI, including Deno syntax/type check | `target/native.stdout` |
| Consumers of staged `@lykn/lang` public ESM | `staged/target/package.stdout` |
| Consumer of staged browser compiler entrypoint | `staged/target/browser-entry.stdout` |
| Actual minified browser bundle, global API invoked in Deno | `target/bundle.stdout` |
| Public compiler materialized from the candidate CLI into fresh cache | `target/embedded.stdout` |

The packaged CLI SHA-256 is
`855452c2c3f8129e1c641ef18e7e79c6cb6b8fa919426a3ac95de330f971d77b`
and agrees with the final commit's `make check` binary. The minified bundle's
SHA-256 is
`8d947e3143e8687c3c9e0daf0f25f27776431415bcf17746402cc846a0f3aaf3`.
The build emitted the same existing `astring` export-condition warning
on baseline and candidate.

## Follow-up observation

This separate witness returns `42` natively on the pinned release and
`undefined` in the public compiler on both the pinned release and
candidate. It is a candidate for a checked-function return classification
follow-up if that path is required by authors.

```lykn
(bind calc (fn (:any block :boolean _checked) (block 41)))
(console:log (calc (fn (:any value) (+ value 1)) true))
```

[Iteration 01](../cc-prompt-iteration01.md) records the related
no-check `label` preservation control exercised by the accepted fix.

## Full gate

The unchanged repository `make check` ran in a detached verification
checkout with Rust 1.97.0 and Deno 2.9.6. It exited 0 on the baseline,
the first source candidate and the final commit. The final run passed
the release build, citation and lint checks, all Rust suites, 1,661
Deno and Lykn tests with 76 steps, and 482 documentation examples.
The verification checkout was clean after the run.

Final transcript: `/private/tmp/lykn-13-final-make-check.log`.
SHA-256: `e19a81355c93123b6e7b1b4ec97136ac09f56402094f2b491b1c61e970a5b87e`.
Baseline transcript: `/private/tmp/lykn-13-baseline-make-check.log`.
First candidate transcript: `/private/tmp/lykn-13-make-check.log`.

The local `release/0.6.x` and GitHub release head observed at report time
both point to `0ad98903`. This is a local gate and delivery receipt.

I also replayed the raw-arrow controls on both backends. A raw two-arm
conditional still evaluates to `0 42`. A raw async arrow with a one-arm
conditional still reports the missing-else diagnostic through both compiler
entrypoints, matching the pinned baseline.

## Release integration and GitHub CI

On 2026-12-13 Central time, the clean release worktree fast-forwarded
`release/0.6.x` from `0ad9890341de5350f9da662a52d8a9bd0f91ac70` to
`78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a`, tree
`75b7e75d63cf0470f5a567bfab54720c1d0b56c6`. A fresh `make check` invocation
after integration used an isolated checkout of that exact release head with
Rust 1.97.0 and Deno 2.9.6. Build, citations, lint, Rust suites,
1,661 JS and Lykn tests with 76 steps, and 482 documentation examples passed.
The local transcript is `/private/tmp/lykn-13-integrated-make-check.log`.
SHA-256: `b42ffdb315f0a4d35eff5067a739f5b9d90e2b794ada15f2ead179d569fd0f94`.

The normal push updated GitHub `release/0.6.x` to `78ffea1d`. The
push-triggered CI run for the exact commit completed successfully, attempt 1,
at 2026-12-14 05:38:54 UTC. [CI run 49220628965](https://github.com/lykn-lang/lykn/actions/runs/49220628965)

| Job | Result | Receipt |
| --- | --- | --- |
| Documentation tests | Success | [Job 151421191208](https://github.com/lykn-lang/lykn/actions/runs/49220628965/job/151421191208) |
| Lint | Success | [Job 151421191400](https://github.com/lykn-lang/lykn/actions/runs/49220628965/job/151421191400) |
| Rust + JS + lykn tests | Success | [Job 151421191406](https://github.com/lykn-lang/lykn/actions/runs/49220628965/job/151421191406) |
| Layer 2 Rust integration tests | Success | [Job 151421191492](https://github.com/lykn-lang/lykn/actions/runs/49220628965/job/151421191492) |
| Publishing pipeline tests | Success | [Job 151421191560](https://github.com/lykn-lang/lykn/actions/runs/49220628965/job/151421191560) |
| Bundle size check (DD-37) | Success | [Job 151421191568](https://github.com/lykn-lang/lykn/actions/runs/49220628965/job/151421191568) |

GitHub readback confirmed issue #13 closed as completed at
2026-12-14 05:39:32 UTC. [Issue #13](https://github.com/lykn-lang/lykn/issues/13)

Planning publication was assembled on the published planning branch from
this slice's records and its maintenance roadmap row. The canonical local
planning branch retained its other commits and work.
