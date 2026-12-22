# S03 iteration09 independent CDC review

**Accept the native cross-arm invalidation repair in the reviewed scope.**
No blocking issue found in candidate patch
`409c7db9b1ad99bd8d6161580cd24e2e1af4e4a44bbab5a390bce80478ec0be3`
over `11a59fa83cea03d60e07dd8558fad03ae348f8cf`.
The applied-match-result requirement and historical S02 retention packet remain
outside this repair and are not accepted by this verdict.

## Independence and identity

- Reviewer context `/root/review09`, assigned Sol 6.1 High independent CDC.
- Reviewer-created detached checkout `lang/.worktrees/p03-s03-cdc09` at the
  exact requested base; no product authorship, delegation, commits, planning
  changes, integration, push or publication.
- Only product mutation was applying the supplied patch after `git apply
  --check`. `reviewed.patch` is a fresh `git diff`; byte comparison against
  `candidate.patch` passed. The only tracked changed file is
  `crates/lykn-lang/src/analysis/parametric_construction.rs`.
- Independently built baseline release binary SHA256
  `6ac67cc960b3dba210a64f5b0e0b863b320b65fd41d402365beeb53f35e80646`.
- Independently rebuilt patched release binary SHA256
  `1f16ce1c57c1466b42278d81534c29eacba2bea53ce047e75323eb3d6b95cdf5`.
- Rust 1.97.0; Deno 2.9.6, V8 15.0.245.2-rusty, TypeScript 6.0.3.

## Reproduced evidence

`reviewer.lykn` is reviewer-authored Lykn orchestration. It copies the two
retained recursive fixtures and independently authors the remaining 17 sources.
Every source has native check, checked emission, and stripped emission under
ordinary and selected frozen producers. Successful positive emission is
executed by real Deno and compared with its expected stdout.

| Packet | Compile dispositions | Actual positive executions | Mismatches |
| --- | ---: | ---: | ---: |
| Unpatched base | 114 | 14 | 39 |
| Supplied repair | 114 | 28 | 0 |

The candidate's 142 observations are 19 sources × two profiles × three
compile routes, plus 28 executions. They are not 142 independent input
programs. Seven positive sources supply 42 admissions and 28 executions;
twelve negative sources supply 72 static rejections.

The unpatched packet's 39 mismatches comprise 21 cross-arm positive rejections
and 18 wildcard failed-guard negative admissions. The candidate resolves all
39 while preserving the other expected dispositions. `stats.log` verifies that
all 72 candidate negative rows contain an actual missing checked-evidence
diagnostic, rather than an unrelated parser, CLI, or callable-scope rejection.

Coverage:

- Both original recursive forms print `2`, including the named-tail form and
  selected frozen `List`.
- An independently authored `Envelope<Option<number>>` sibling match prints
  `7` after an earlier alternative calls a primitive consumer. A wildcard
  sibling alternative successfully passes `outer-alias` to a genuinely typed
  applied parameter and prints `91`.
- A pure failed guard preserves the later nested primitive use (`7`). An
  effect-free match preserves a subsequent applied argument (`91`).
- A mutating qualified failed guard rejects three later typed sinks: the
  wrapper alias, child alias, and freshly projected nested primitive.
- The same three typed sinks reject after a mutating wildcard failed guard.
  This is important because the previous implementation skipped its guard.
- A dynamic-read control after the mutating failed guard executes and prints
  `changed` under both profiles. The selected frozen outer wrapper does not
  freeze its mutable child, and the guard effect is actually observed.
- Six post-match negatives combine a qualified body, wildcard body, or failed
  guard effect with subsequent typed wrapper-alias or child-alias use. All
  reject in all routes and both profiles.

Focused repository Rust tests pass: **41 passed, 0 failed, 0 ignored** in
`analysis::parametric_construction::tests`. Other test binaries have zero
selected tests under that filter and are not counted as additional coverage.
`git diff --check` passed.

## Source assessment

Read the complete patch and surrounding match, invalidation, source-alias, and
opaque-call logic. The change uses distinct incoming and exit path sets:
each sibling starts from incoming paths; guard effects update incoming paths;
body effects join the exit set. Facts and source aliases are restored before
post-match invalidation, so invalidating a selected mutable child cannot
silently discard the enclosing wrapper's source identity at exit. Qualified
and fallback/wildcard arms both process effects. This matches the successful
positive and negative observations above.

The patch keeps the explicit exclusion of applied match results unchanged.
There are no emitter, Public/compiler, package, ABI, Book or dependency changes.

## Commands and receipts

All paths here are relative to this detached source checkout. The baseline
build precedes patch application; the candidate build follows it.

```sh
cargo build --release
target/release/lykn compile target/iteration09/reviewer.lykn -o target/iteration09/reviewer.mjs
deno run --no-config --allow-read --allow-write=target/iteration09 --allow-run target/iteration09/reviewer.mjs baseline
git apply --check ../p03-a14-s03/target/iteration09/candidate.patch
git apply target/iteration09/candidate.patch
cargo build --release
deno run --no-config --allow-read --allow-write=target/iteration09 --allow-run target/iteration09/reviewer.mjs candidate
cargo test -p lykn-lang analysis::parametric_construction::tests
target/release/lykn compile target/iteration09/stats.lykn -o target/iteration09/stats.mjs
deno run --no-config --allow-read=target/iteration09 target/iteration09/stats.mjs
git diff --check
```

Receipts: `baseline-build.log`, `baseline-review.log`,
`baseline-observations.json`, `candidate-build.log`, `candidate-review.log`,
`candidate-observations.json`, `parametric-tests.log`, `stats.log`,
`digests.log`, and `diff-check.log`. Exact generated specimens and successful
emitted programs remain beside the helper. No Python or substitute script
language was executed or authored.

## Preserved failed attempts and limits

- `helper-compile-attempt1.log`: attempted a method call on a parenthesized
  expression; corrected by naming the decoded stdout before trimming.
- `baseline-attempt1.log`: accidental `(cases:length)` call; corrected to the
  property `cases:length`. `helper-compile-attempt2.log` is retained.
- `baseline-attempt2.log` and `baseline-attempt2-observations.json`: initial
  helper used `-o` with the frozen profile, which the CLI deliberately forbids.
  It also used a bare match statement that triggered inherited applied-callable
  scope rejection. Corrected helper writes emitted stdout itself and binds
  statement match results. Those failed observations are excluded from the
  final denominators. The wildcard guard variants were then added before the
  final baseline and patch application.
- Helper compilation warnings about unused bindings and fixture warnings remain
  in the logs; no warning-free claim is made. Exploratory reads also used two
  nonexistent fixture/test paths before resolving the actual paths; neither
  executed a test or changed a product file.
- The coordinator owns `make check`, the complete retention/composition replay,
  size, and durable planning integration. None was claimed as executed here.
  No current Public/browser, ABI or Book rerun is claimed by this native-only
  review. The overall slice/composition hold requires separate disposition.
