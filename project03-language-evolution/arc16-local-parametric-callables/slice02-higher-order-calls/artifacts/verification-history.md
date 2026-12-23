# C2 verification history

Worktrees and roles are in the [assignment](../slice-plan.md).
The validated C1 pair is the baseline. The immutable review packet
and stage labels distinguish previews from full checks.

## Initial consumer work

The release CLI reported partial arities at all four steps of
`examples/surface/result-pipeline.lykn` plus missing payload evidence
in the helper definitions. The native emitter already inserted the
pipeline input correctly. The checker saw individual step lists.
Analysis and emission now share the Rust step operation.
The first native library draft reported 1,398 passing tests and
36 failures. The arithmetic regression required a scope correction.
Deno subprocess and permission failures needed a normal host run.
The earliest Public test substituted the first occurrence of a value
in a comment. The revised tests replace the reading initializer.

## Integrated previews · correction 01

See [correction 01](../cc-prompt-iteration01.md). Individual teaching
drafts passed but the independent corpus exposed additional cases.
Record disagreements as diagnostics about the tested draft, especially
where the Public source was changing during early preview. In the
coordinator tests the first 18 boundary cases found two Public
threaded mismatches accepted and a native order-dependent rejection of
`(via identity 5)`. One intermediate Public version also rejected the
three pipeline variants while applying effects twice.

The alias variants then showed why returning the original argument by
name was too narrow. Wrapping a stale argument or result in a branch
or a `do` admitted the same invalid program. Even a call with the number
4 cannot prove a generic definition valid for every A. The first
`tap-pure` control expected acceptance. Its corrected expectation
is rejection at the definition even when uncalled. An explicitly
numeric snapshot (`tap-scalar`) must still pass. Native's early
return scan had applied an effect twice and rejected the scalar too.
Both are part of the [teaching replay](teaching/README.md).

## Gate 1 · 64fabc98 and Book b89c3c2

The cited-path gate on the draft correctly treated the new example
as absent from HEAD even after staging. It passed once the coherent
eight-file candidate was committed. The initial Book render and the
revised pair both built. The final two chapters passed 28 enabled
blocks with four skips. Guide 06 passed 40. The EPUB passed integrity.

The full compiler gate stopped at 295 CLI passes and two failures.
A separate `bin/lykn test` on the staged products reported 1,903
passes, 121 steps and three failures. A sandboxed standalone check
of the tail-try fixture could not run Deno. The host replay reproduced
the real destructuring error at line 266. No gate 1 dist or classic
approval follows. The independent throw, guard and callback diagnostics
and the five existing test failures are covered by [correction 02](../cc-prompt-iteration02.md).
No C2 candidate changes the published C1 pair.

## Correction 02 · 68dd2efa

Native's ordinary-function regression came from treating an arbitrary
uncontextualized `fn` as if it occupied a proven callback slot. The
original CLI and tail-try tests stayed intact. Native CC passed
1,442 library and 297 CLI tests, Clippy and the 190-expression tail-try
control. A separate Public working copy kept the first build stable.
The first copy of its mirror differed at two constant-condition checks.
The coordinator compared both corrected copies and refreshed the test
file before the commit. All source and embedded edits were limited to
the assigned worktree. Earlier size previews were provisional.

The new tests protect expected results inside `do` under `try`, check
both callback branches, and invalidate facts on effectful guards.
The arithmetic cases require proof even under stripping. The example
offset `(+ n 1)` is supported in a proved callback. Neither division
by zero nor multiplying an arbitrary number by zero is safe evidence.
The correction leaves the old general construction policy unchanged.

## Gate 2 · 68dd2efa

The full gate and all 336 coordinator checks passed. Independent review
passed 485 prior and 45 teaching observations, but only 347 of 350 new
observations. The native checker, checked compiler and stripped compiler
all admitted an invalid program. The checked product threw. The stripped
one printed `changed` after a guard mutated a nested number. Public
rejected the source. Two additional uncalled generic declarations
reproduced lost evidence across guard effects. See
[correction 03](../cc-prompt-iteration03.md).

Guard execution precedes both a selected body and the next test after
failure. Isolate sibling bodies and keep only common evidence after
normal exits. Apply the same reasoning when examining explicit returns.
Retain a known primitive as a positive control.

## Gate 3 · d39045be

The full gate passed including 1,444 library, 297 CLI, 1,911 JS/Lykn
(121 steps) and 499 documentation tests. Both additional rigid guard
definitions failed at the intended result. The 336 coordinator checks
and the independent 905 build, 905 dist and 181 classic observations
passed. A five-observation control isolated a nominal disagreement
on E. Both compilers identified the two origins once the independent
constructor error in the same callback was removed. The reviewer
corrected a split-length mistake in an erasure helper and retained the
first results. All 27 corrected checks passed.

The independent computed String case and coordinator's two arithmetic
callbacks exposed incomplete native error context. The checker correctly
located the expression and named both types. It lost the first constraint
after substitution. The wrong-error constructor had the same issue.
[Correction 04](../cc-prompt-iteration04.md) requires an origin note and
a differential replay on the same programs.

## Gate 4 · 9e26c3fb

The full gate and targeted lessons passed. Compared with gate 3 all
336 observations retained their statuses, compiler stdout and runtime
results. Twelve native diagnostics changed across the check, checked
and stripped routes for four invalid programs. The two threaded
arithmetic callbacks and a wrong branch now identify the expected B
and the source of the result context. A wrong Err field now identifies
the E supplied by the earlier argument. See `gate4/compare.log` in
the [coordinator archive](teaching/replay.tar.gz).

A separate source-derived control ruled out acceptance even with
the existing tests passing. In `(apply (do packet) ...)` the argument
was a mutable object. Changing its field in a later argument prior to
function entry let Public print `changed`. Native rejected the earlier
argument. [Correction 05](../cc-prompt-iteration05.md) records the
reproduction and controls.

## Final candidate · 5ddf0e40

On the fourth candidate the original independent population plus
diagnostic controls passed 2,011 observations and 27 erasure checks.
The additional 45 observations on nine programs recorded eight
incorrect admissions. Public and browser each accepted the wrapped,
nested, conditional and fresh outer values holding a mutable reference.
Native rejected all four. Keep those results separate from the
pre-existing population.

The final change tracks mutable earlier arguments by their checked
types. It separates later argument evaluation from execution of a
function literal. Primitive snapshots, function values and the selected
frozen profile's primitive-only values have separate treatment. The
native edit changes the grammar of a suggestion only. Public CC passed
60 focused tests and both routes on the nine neighboring programs.
The coordinator repeated the wrapped case on native, Public and browser
after the fresh build. All rejected the first argument for the intended
reason. A pre-refresh comparison saw the prior build copy. The staged
replay began only after the build and source bytes matched.

The promoted C1 CLI warned that the comparison helper's two stage
names were unused even though both occur in a condition and path
templates. Inspection confirmed the emitted reads, and the parameterized
comparison reproduced the original gate 3 to 4 log byte for byte.
This possible linter issue is separate from callback checking.
