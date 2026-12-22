# Independent CDC review: iteration 10

**Accept the bounded typed match-result change**, conditional on the coordinator's
remaining combined checks, size and historical retention/composition replay.
No unresolved product blocker or unsafe admission found in this independent
scope. This is not Slice03, arc, project, release or publication acceptance.

## Candidate and independence

Independent Sol CDC context `/root/review10`; no delegation or implementation.
Detached checkout `lang/.worktrees/p03-s03-cdc10` at accepted iteration09
`643f8b68`. Reviewed all five changed files and the surrounding proof,
invalidation, field-dependency and direct-tail code. Final patch SHA256:

`7e293d1a48c0d34fd98623aa75de4511e27b6e3b89c57f991fe474d37465126e`

`final-applied.patch` independently generated from the detached diff has exactly
that hash. The previous preview applied diff matched its supplied hash before
reversal. Final source consists solely of the supplied patch; no staged changes,
commits, planning edits, unrelated source changes or remote actions.

## Reproduced evidence

- Fresh isolated release CLI build and Lykn workspace staging: exit 0.
- Independent Lykn-only packet: **360/360** expected observations across 36
  sources, v1/v2, native check, native checked/stripped compile, Public and browser.
  Exact receipts: `candidate-final-valid.json`, `candidate-final-valid-run.log`,
  generated outputs under `candidate-final-valid/`, inputs under `fixtures/`.
- 165 admitted observations, 195 strict static rejections. 33 admitted check-only
  observations; the other 132 execute: 108 successful normal executions and 24
  expected selected throwing executions. Summary's `runtimeFailed:24` counts
  nonzero exit statuses, **all expected**; every selected throw must include
  `Error: stop`, no stdout and no SyntaxError.
- Fresh focused Public/browser source tests: **20/20** passed.
- Fresh Rust `cargo test -p lykn-lang match`: **121/121** passed after rerunning
  the exact command with permission to spawn real Deno subprocesses. Initial
  sandbox run retained: 119 pass, two PermissionDenied environment failures in
  existing real macro-expansion/resolution tests; escalated run resolves both.
- Earlier preview parametric Rust focus: 43/43; final match filter includes both
  new contextual match-result tests and emitter throw regression test. No claim
  that this substitutes for the coordinator's full combined gate.
- Public expander and CLI embedded expander compare byte-identical; diff check
  passes. Patch identity rechecked after all commands.

## What the independent packet establishes

Mandatory mono literal and prebuilt result joins pass; applied-subject direct,
prebuilt and zero-field results pass. The separate monomorphic field-projection
input remains rejected, preserving the inherited absence of static field proof.
Normal final expressions, do prefixes and multi-expression arm bodies execute
correctly. Standalone throw, do throw-prefix and multiform throw-prefix all work
with the throwing alternative selected and unselected.

Conflicting arguments, wrong owners including zero-field owners, missing and
guard-only coverage, unproved subject/results, shadowed match/local owner,
unannotated joins and generic call-result limits remain rejected. Conflict
receipts retain the constructor/location and expected/actual types rather than
only a failed outer bind.

Mutable nested Box controls establish that joins are usable before mutation.
Mutating the unfrozen Box through an alias then using the joined value in the
full `(:Option (:Box :number))` typed sink is statically rejected under both
profiles. Nested stale prefixes and failed guards are also rejected. These are
real mutable-child controls even though Option itself is frozen under v2.
The five v2 shallow frozen alias-write admissions are safe and deliberately
separate: their denied write leaves both joined and original payloads intact,
observed stdout `13 13`. Primitive runtime assertion behavior is not treated as
static rejection evidence.

## Scope and regression assessment

The native monomorphic admission uses authenticated owner observations only in
a complete applied result context; it does not fabricate field-type evidence.
Both analyzers retain invariant owner/application checks, normal-path joins,
coverage checks and lexical pattern scoping. Shared result evidence merges
origins and field dependencies; subsequent nested alias invalidation was tested
with a complete applied sink. No syntax or runtime representation change appears
in the patch.

The emitter change is broader than the generic analyzer: all value-position
match bodies now use the existing direct completion path. Inspection confirms
lexical/member calls are dispatched before form-specific direct-tail handling;
throw is emitted as a statement, and only normal value tails are returned. This
repairs the preview's invalid `return throw` output and uses existing scoped
do/let/if/try/match completion mechanisms. Focused match tests cover scalar,
constructor, object, guarded, multi-body and await match emission. No regression
found, with the full coordinator gate still required for wider emitter effects.

## Preserved history and limits

Preview receipts retain the independently discovered native emitted SyntaxError
(four checked/stripped paths), and Public do-prefix conservative rejection.
Both are repaired in final valid receipts. `ATTEMPTS.md` records helper errors,
the sandbox failure and an excluded mixed-binary attempt. `candidate-final` was
started before the final release rebuild completed; it is retained but excluded.
Only `candidate-final-valid` is final acceptance evidence.

The historical S02 unavailable packet, previous primitive assertion limits,
conservative independent-child behavior, unannotated result restriction and
generic call-result restriction remain separate. No Book, ABI, published bundle,
full retention or full composition acceptance is claimed here. Coordinator owns
those existing gates, full make check, official size and integration decisions.

Replay from detached root after rebuilding/staging this exact patch:

```sh
./target/release/lykn compile target/iteration10/packet.lykn -o target/iteration10/packet.js
deno run --cached-only --config project.json --allow-read=. --allow-write=target/iteration10 --allow-run target/iteration10/packet.js /Users/oubiwann/lab/lykn/lang/.worktrees/p03-s03-cdc10/target/release/lykn replay
deno run --no-config --no-lock --allow-read=target/iteration10 target/iteration10/summarize.js replay
cargo test -p lykn-lang match
deno test --cached-only --config project.json -A test/forms/parametric-type-construction.test.js
```
