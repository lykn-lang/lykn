# S03 iteration 08 independent CDC review

**Verdict: HOLD composition acceptance at `11a59fa8`.** ABI behavior and the
selected Book lessons reproduce. Two correctness/contract gaps remain: the
required applied result supplied by a `match` is unsupported, and previously
accepted effect-free recursive matches regress on native checking.

## Identity and separation

- Assignment 3 of `cc-prompt-iteration08.md`; independent CDC context
  `/root/cdc08`. The reviewer authored no product code, made no commits and
  delegated no work.
- Reviewer checkout: `lang/.worktrees/p03-s03-composition-cdc`, detached at
  `11a59fa83cea03d60e07dd8558fad03ae348f8cf`. `git diff --exit-code` and
  `git status --short` were clean after execution; all new material is ignored.
- Independently built release executable SHA256:
  `6ac67cc960b3dba210a64f5b0e0b863b320b65fd41d402365beeb53f35e80646`.
- Paired Book: `.worktrees/p03-a14-s03-book`, clean at
  `c4db3d105cb7c9ab68a7cc4027031af7a4cceb13`.
- Recursive baseline executable is coordinator-owned and read-only, from
  `lang/.worktrees/p03-s03-replay-base` at
  `36da0b1496e1ffd2024b519e9530421993cda201`. This reviewer did not independently
  build that baseline. Candidate build and all candidate package outputs are
  reviewer-owned.
- Rust 1.97.0; final matrix/classic/Book execution uses Deno 2.9.6, V8
  15.0.245.2-rusty, TypeScript 6.0.3. Browser bundle construction uses pinned
  Deno 2.7.7, V8 14.6.202.9-rusty, TypeScript 5.9.2. Earlier Deno 2.7.7
  Book/matrix/ABI attempts are retained and distinguished below.

## Findings that prevent acceptance

### 1. A typed applied match result is still rejected

Arc acceptance checkpoint 3 requires a complete typed result context around
a match whose normal arms build the same applied instance, with a conflicting
arm rejected at its use. The independently authored
`typed-result-join.lykn` supplies `Result<number,string>` as the expected type
of a match over a proved `Input<number>`. All ten route/profile conditions
reject it: native check, checked and stripped emission, strict Public and
browser, under ordinary and selected frozen producers. The fielded-only
control `join-fielded.lykn` also rejects, so this is not just zero-field syntax.

`reviewer.lykn`, `build-observations.json` and `dist-observations.json` preserve
the exact inputs and diagnostics. In each 90-row reviewer run, the seven
Book/control specimens pass 70/70, the ten conflicting-result rows reject,
and the ten intended positive match-result rows fail. Thus the reported
`TOTAL 90 FAILED 10` is intentional evidence of the unmet requirement, not a
green acceptance gate. The conflicting source is rejected for missing
construction evidence; that does not establish rejection of the conflicting
arm at its use.

The CC packet independently reaches the same result for `result-join`,
`result-join-bound` and `result-conflict`, including a match returning already
proved bindings. `result-join-if` passes, but an `if` join followed by a match
does not establish the required match-result behavior.

Source review identifies explicit withholding of applied results:

- `crates/lykn-lang/src/analysis/parametric_construction.rs:1731` filters
  `TypeTerm::Application` from `infer_match`'s joined result.
- `packages/lang/expander-core.js:4190` returns null when a normal arm result
  has an owner.

These observations establish the unsupported position; this pass does not
authorize expanding it or substituting a weaker checkpoint.

### 2. Effect-free regular recursive matching regresses on native

`recursive.lykn` is the retained literal regular-recursion specimen recovered
by the coordinator from the promoted S02 product test. `recursive-named.lykn`
binds the checked tail first, then constructs the enclosing list. Both call
the pure primitive consumer `use-number` in disjoint match arms; neither
mutates a value or invokes a host effect.

Independent `boundary.lykn` execution records:

| Source | Native at promoted baseline | Native at candidate | Public/browser at candidate |
| --- | --- | --- | --- |
| Original direct nested construction | Both profiles pass check and both emissions; emitted programs print `2` | Ordinary passes; frozen `List` rejects all three modes | Both profiles print `2` |
| Named checked tail | Both profiles pass check and both emissions; emitted programs print `2` | Both profiles reject all three modes | Both profiles print `2` |

The candidate error is `selected match value has no checked evidence for
:number` at `next` in the second nonempty pattern. `boundary-final.log` and
`boundary-observations.json` preserve the 60-row candidate run: 40 boundary
rows plus 20 recursive rows. `boundary-baseline.log` and
`boundary-baseline-observations.json` preserve the 12 native baseline rows,
including eight successful actual emitted-program executions. Neither run
claims the historical S02 310-row corpus was recovered or replayed.

`sensitivity.lykn` replaces the earlier arm's `(use-number head)` with `head`,
the later `(use-number next)` with `next`, or both. All twelve transformed
native checks pass across the two sources and profiles. This supports a
cross-arm invalidation diagnosis. Native body analysis calls
`clear_invalidated_facts_after` at lines 1697–1699; subsequent arms restore
saved fact maps but not the mutated nested-path invalidation set. The earlier
arm's body cannot execute before a later mutually exclusive arm's body.
This is a diagnosis from source and controlled comparisons, not a repaired
or independently bisected product change. The coordinator owns the bisect.

## Reproduced ABI evidence

Copied CC-authored Lykn inputs were compiled with the independently built
reviewer executable. Existing CC packages were renamed `original-package`
and `original-package-stripped`; fresh destinations were generated by the
real compiler before testing. The handwritten excluded runtime was never
executed. The executable consumer is compiled from `abi/runtime.lykn`.

- `abi/reviewer-driver.log`: 11/11 expected compile dispositions, including
  held generic export.
- `abi/reviewer-audit.log`: 9/9 checks, comprising eight one/multiple static
  application outputs under both profiles and assertion modes, plus checked
  versus stripped declaration identity.
- `abi/reviewer-runtime.log` and `abi/reviewer-runtime-deno296.log`: eight
  runtime assertions plus the stripped-package identity/freeze assertion.
  They cover separate evaluated declarations, per-evaluation owner and empty
  singleton identity, exported factory identity, authentic owner brand,
  blocked frozen own-field mutation, mutable referenced child and writable
  unselected legacy owner.
- Four independently executed generic outputs print `true false`, establishing
  one empty singleton across number/string applications but another value for
  a different owner. Ordinary checked/stripped programs print `true 43 tea`;
  frozen checked/stripped print `false 42 tea` for the real attempted mutation.
- Actual strict declaration consumers pass `valid.ts`, reject the write with
  TS2540, and reject a separately declared owner assignment with TS2322. This
  reproduces under TypeScript 5.9.2 and 6.0.3, not merely a source-string check.

Manual inspection of `abi/audit-generic-frozen-stripped.mjs` confirms one
`Option` namespace, one `Some` factory and one `None` value for both static
applications. Generated checked and stripped package declarations are equal,
with readonly selected fields and writable `Legacy.amount`. Generic exports
are still outside the L2 contract; no generic declaration-consumer support is
claimed.

## Stable composition packet replay

The final CC packet has 23 real input specimens. I copied only its Lykn
helpers/fixtures, recompiled them, generated a reviewer-owned import map and
ran them against the independently generated workspace and staged outputs.
The classic driver was compiled from `classic.lykn` and concatenated after the
independently built official classic bundle. Bundle SHA256 is exactly
`6473712fa639fc573f1b978ac846069accf22d66f28c1610bfb1d260eae2d05a`.

| Actual replay | Rows | Admissions / rejections | Executions: success / expected throw |
| --- | --- | --- | --- |
| Native + strict build Public/browser | 230 | 118 / 112 | 82 / 14 |
| Native + strict dist Public/browser | 230 | 118 / 112 | 82 / 14 |
| Classic bundle | 46 | 26 / 20 | 21 / 5 |

`matrix/reviewer-build-verify.log` and `matrix/reviewer-dist-verify.log` each
report `observations 276 expected 276 unique 276 failures 0`. They combine
one stage's 230 observations with the **same** 46 classic observations; the
classic run is not counted as two independent runs. Native routes are also
repeated between stages. `stats.log`, produced by `stats.lykn`, verifies all
230 complete build/dist records are identical, including diagnostics and
runtime results. The 506 raw final observations are execution records, not
506 distinct behaviors.

These zero-mismatch results reproduce documented behavior, including missing
support and deliberate runtime assertion failures. They do not discharge
the two findings above. In particular the matrix oracle explicitly expects
the applied match-result join to reject.

The packet covers both producer profiles, failed mutating guards with dynamic
read controls, legacy monomorphic/conditional patterns, pure typed and bad
sinks, opaque callbacks, copied tagged fallback, stale applied arguments,
no-mutation positive controls and the retained L2 callable limits.

The separate four-case boundary review is especially useful for scope:
stale `Option<number>` arguments reject across all ten route/profile
conditions; the no-mutation applied counterpart prints `7` across all ten;
the wrong primitive sink rejects in all ten. The stale nested primitive
callback admits ordinary native/Public/browser code, throws in checked
execution and prints `changed` stripped. Frozen `Box` native rejects while
Public/browser admit and then throw. That is a visible primitive-boundary
route difference, not evidence that the newly checked applied argument was
admitted. No broader primitive-boundary repair is claimed.

## Paired teaching review

Read §10.8, Chapter 14's library/boundary examples, §10.4 and the match-context
discussion against the arc and Guides 00/05/09. The boundary teaching correctly
distinguishes frozen own slots from mutable referents, erased arguments from
per-evaluation owner identity, copied visible tags from authenticity, and
explicit retained validation from generated assertions.

The independently extracted runtime fences cover §10.8's outer-reference
experiment and copied-tag fallback, Chapter 14's concrete reconstruction and
applied reconstruction, and §10.4's failed guard. Two applied reconstruction
variants supply a string and NaN. Each has native check/checked/stripped,
strict Public and browser observations under both profiles: 70/70 expected
observations per build/dist stage, including 56 actual emitted-program
executions per stage. The frozen own-slot write fails while the child changes;
the failed guard's later row prints `changed` ordinary and `7` frozen; string
and NaN reconstruct `None`; zero reconstructs a present measurement.

This is a bounded teaching review, not a replay of every Book fence, rendered
page or the earlier 48-execution Book matrix. The coordinator owns rendering,
EPUB, live navigation, full source gate and pinned size acceptance. The Book
does not demonstrate the missing applied match-result join, so green scoped
teaching execution cannot close that arc checkpoint.

## Commands and replay

All paths below are relative to the reviewer source root unless a different
cwd is stated. `deno` denotes Deno 2.9.6. The browser build used the directory
containing the supplied Deno 2.7.7 executable at the front of PATH. All helpers
are Lykn sources; their generated JavaScript is compiler output. No Python,
Ruby, Fennel, handwritten JS helper or shell orchestration was used.

```sh
cargo build --release
target/release/lykn build
target/release/lykn dist
target/release/lykn build --browser
shasum -a 256 target/release/lykn dist/lykn-browser.js

target/release/lykn compile target/iteration08/reviewer.lykn -o target/iteration08/reviewer.mjs
deno run --config project.json --allow-read --allow-write=target/iteration08 --allow-run target/iteration08/reviewer.mjs build
deno run --config target/iteration08/dist-config.json --allow-read --allow-write=target/iteration08 --allow-run target/iteration08/reviewer.mjs dist

target/release/lykn compile target/iteration08/boundary.lykn -o target/iteration08/boundary.mjs
deno run --config project.json --allow-read --allow-write=target/iteration08 --allow-run target/iteration08/boundary.mjs
deno run --config project.json --allow-read --allow-write=target/iteration08 --allow-run target/iteration08/boundary.mjs baseline ../p03-s03-replay-base/target/release/lykn
target/release/lykn compile target/iteration08/sensitivity.lykn -o target/iteration08/sensitivity.mjs
deno run --no-config --allow-read=target/iteration08 --allow-write=target/iteration08 --allow-run target/iteration08/sensitivity.mjs
```

`reviewer.lykn` accepts an optional Book `src/` path as argument 2, with a
portable sibling-worktree default. It writes the exact extracted sources.
`boundary.lykn` accepts label, CLI path and fixture-home arguments; its default
fixture home is the sibling task checkout. Recursive inputs are retained here.

ABI replay uses the commands in `abi/handoff.md`, with the reviewer executable
and fresh package destinations. Exact reviewer command logs use the
`abi/reviewer-*` prefix. Strict consumer commands were:

```sh
deno check --no-lock --config target/iteration08/abi/deno.json target/iteration08/abi/valid.ts
deno check --no-lock --config target/iteration08/abi/deno.json target/iteration08/abi/write.ts
deno check --no-lock --config target/iteration08/abi/deno.json target/iteration08/abi/owner.ts
```

Matrix helpers were compiled with this release executable into
`matrix/target/{replay,compile-public,build-config,classic-driver,verify}.js`.
From cwd `target/iteration08/matrix`, with the reviewer root and CLI supplied
as explicit absolute CLI arguments during the recorded run:

```sh
deno run --no-config --no-lock --allow-write=target target/build-config.js REVIEWER_ROOT
deno run --no-config --no-lock --allow-read --allow-write=target --allow-run target/replay.js REVIEWER_CLI target/build-config.json
deno run --no-config --no-lock --allow-read=target,fixtures --allow-write=target --allow-run target/classic-combined.js
deno run --no-config --no-lock --allow-read=target target/verify.js
deno run --no-config --no-lock --allow-read --allow-write=target --allow-run target/replay.js REVIEWER_CLI ../dist-config.json
deno run --no-config --no-lock --allow-read=target target/verify.js
```

`REVIEWER_ROOT` and `REVIEWER_CLI` are substitution placeholders, not shell
variables. `classic-combined.js` was formed by direct `cat` of the official
`dist/lykn-browser.js` followed by the compiled classic driver. The build
observations were copied to `matrix/target/build-observations.json` before
dist replay; dist observations are separately retained. `stats.lykn` produces
the population and exact stage-comparison receipt.

## Failed attempts and scope limits

- Initial reviewer helper had a syntax error; the next compiled helper
  exposed invalid generated spreading of an inline expression. Both logs are
  retained. Naming the mode flags before spreading corrected the research
  helper; no product change was made.
- Initial generated dist map used munged keyword keys; its corrected Lykn
  generator uses exact string keys. The next attempt revealed staged browser
  imports use `@lykn/lang/`; that mapping was added. The import failures are
  retained in `reviewer-dist.log`, separate from successful execution.
- Two baseline direct invocations raced a source-copy command and reported
  missing files. Attempt 2 and the sequential baseline helper confirm the
  actual baseline behavior. The failed first logs remain.
- One direct classic invocation used the wrong cwd and could not find its
  bundle. It executed no classic test. The subsequent root-cwd concatenation
  and matrix-cwd execution passed and the bundle digest is retained.
- Earlier Deno 2.7.7 observations are preserved with `deno277` suffixes and
  earlier logs. Final matrix and portable Book observations use Deno 2.9.6.
- Compiler unused-binding warnings in research helpers and the upstream
  astring conditional-export warnings during bundle construction remain in
  the logs. They are not silently treated as clean warning-free output.
- This reviewer did not run `make check`, measure the official gzip gate,
  inspect live Book navigation or independently recover historical S02 310
  inputs. The coordinator owns those receipts. Existing iteration 07 S01,
  boundary, reconstruction, size and full-gate receipts remain historical at
  their recorded source identities; none is relabeled as executed here.

The whole composition claim remains open. Successful ABI, package and scoped
teaching evidence can be retained, but the positive applied match-result
checkpoint and the recursive native regression require explicit disposition
before acceptance.
