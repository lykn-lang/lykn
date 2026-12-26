# S05 independent verification

Sol CDC, 2026-12-26. **Focused teaching verification passes. CL-05 remains
open pending the lead's final gates and committed source/Book citations.**
This review does not accept Arc01 or deliver shared composition operations.
Luna implemented source teaching; the lead authored Book teaching; CDC changed
neither. All execution used private copied compiler/packages in
`lang/.worktrees/p21-a01-callbacks/target/p21-cdc/s05/cdc`.

## Reviewed state and scope

The source task starts at `ab1706abdd3a8cd8ba32b1c606db06c8a06ba738`.
Its three frozen changed files were independently hashed:

| File | SHA-256 |
| --- | --- |
| `examples/surface/saved-composition.lykn` | `2e624702a976c0909dd05709107e7efff77fa36c4582b48503af3da4c171a2fd` |
| `docs/guides/06-functions-closures.md` | `908a8931224965a2dd0f3b5e63c3ea530867194ca2d8cde912e2b2c9a2c5fe99` |
| `skills/lykn/SKILL.md` | `d3eab495c6b605874e3a40a2b9a66cb2e77ade439a848788c46426de679cbc65` |

The Book starts at `bf31620` and the reviewed bytes are now committed at
`ed248c792e0a5816a4a85c49a64d2334e163d388` (clean task confirmed). The three files are `src/SUMMARY.md`,
`src/part3/chapter13/4-threading.md` and `5a-composition.md`. Their hashes,
respectively, are `801bb97053e9c03975c21c608ca59d6fd2b51af0bf0d333410e3ce008b73a033`,
`6b90dadf81c4dd5b5cd4bd5db060b9302d39e64b69c8a5bcea77a35a2601757a`
and `fe12521ca6456372959728fe95892b5f3e14db8bcbb2243dfacfee211e2a4d35`.
The later `.html` link repair leaves all three executed fences byte-identical;
`book-links.json` checks that retention and the navigation destinations.
Rendered HTML/EPUB verification belongs to the lead.

CLI SHA-256 is `66cb5cf1fdf951e60843c5ccce263efb2f03e5f422abbd94646efd627fa6b05c`;
copied expander SHA-256 is `4015f809b6be03652a9fd073bdfdf954ae1509354680a28a9059863a8ac3eb63`,
both identical to accepted S04 release bytes. Actual runtime is Deno 2.9.6.
The lead's separately pinned DD-37 runtime must not be confused with it.

## Reproduced coverage

Each program passed native check, native checked emission/execution, stripped
emission/execution, Public emission/execution and browser emission/execution.
There are **8 distinct programs, 8 native checks and 32 route observations**,
with exact full stdout comparisons and zero discrepancies.

| Ledger row | Independent evidence and disposition |
| --- | --- |
| CL-01 | Frozen lesson ×4, exact complete S04 stdout prefix and four declared additions. All old order/effect/throw/cell/partial/receiver/discard/arity observations remain. Guide06 ID27 ×4 prints `DUNCAN`, `null`, `10 20 10`. Skill threading fence ×4 executes successfully without stdout. Diff inspection confirms names and direction agree. Focused criterion reproduced. |
| CL-02 | Book ordinary-composition program ×4 prints `10`, `10 20`, `10 20`, `8 18`. Dedicated section follows nil-safe threading in SUMMARY. Threading chapter links to it and preserves its anchor. Prose distinguishes immediate first/last argument insertion from saving a function, and entire result from payload. Reproduced and inspected. |
| CL-03 | Book retry program ×4 retains zero and both failure texts. Independent replay of lead trace ×4 prints `0`, `true 1`, `0`, `at most 10 retries`, `parse-bad,parse-0,check-0,parse-12,check-12`. This establishes deferred calls, original Err identity and skipped second stage. Local `>>=` is the value join used by local `>=>`. Option/nil distinction is a conceptual explanation, not an implemented polymorphic dispatch claim. Reproduced within local Result scope. |
| CL-04 | Book middle-partial program ×4 prints `items:0:false` and `tasks:0:true`. Final retry program uses captured count in the same display problem. Guide06 ID26 ×4 prints `items:3:true items:0:true items:3:false`; this retained adjacent fence checks partial positions. Reproduced. |
| CL-05 | CDC source diff/status/hash and focused behavior checks pass. Lead reports whole Guide06 41/41 and fs-backed skill 13/13; these are separately lead-reproduced, not CDC's focused denominator. Full gates, committed citations, history, budget, rendered Book and final pins remain lead-owned closing inputs. Open at this cutoff. |

No row is dropped or silently weakened. Guide06 ID26 and ID27 are section
identifiers, not full-guide gate counts. The skill fence has no stdout, so
its fresh run establishes execution, while its numeric teaching observations
remain supported by retained S04 evidence and the source lesson. S05 changes
skill prose only. No compiler or generated package content changed, so prior
compiler scope boundaries are retained rather than relabelled as freshly
tested S05 controls.

## Failures and records

CC preserved initial lesson failures (`:any` match and leftover `pipe`) in
`s05/cc/data/attempt01`; later attempts and final lesson/fences are distinct.
The lead's pre-freeze lint identified an inner `with-count` shadow, repaired
with `format-retry-count`. One consolidated initial-pass review correction is
recorded in `cc-prompt-iteration01.md`; that record honestly notes it followed
the direct messages. No post-freeze repair or second correction was issued.
CC's first prefix comparator used the wrong observation field and failed;
its retained replacement passes, but CDC's independent scorer supplies this
review's verdict.

CDC scorer attempt01 emitted invalid JavaScript from dotted object keys;
attempt02 failed native compilation on malformed `cond` syntax and its
subsequent run found no generated file. Both source attempts and actual logs
are retained. Attempt03 uses explicit conditional selection and passes 16/16
Book/trace observations. These are tooling failures, not product failures.
The separate source scorer passes 16/16. No runtime warning/error was filtered
to obtain stdout equality. Native unused-binding warnings remain in raw
observations; the lead trace has its known unused `read-retries` binding.

Scratch `SCORE.md` names raw inputs, observations, scorer commands and packet
exclusions. Durable records are this review, `readback.md`, the preserved
review prompt and `cdc-retrospective.md`; raw evidence awaits lead archival.
CC's separately authored return is `target/p21-cdc/s05/cc/closing-report.md`;
CDC read it against the frozen files and independently scored observations.
The lead owns final status and Git. RF-05 returns to Duncan for reader review;
Arc02 still owns actual shared typed dispatch/import/package delivery.

## Correction 02 — existing regression expectation

The preceding verification remains the record of the first teaching freeze.
The lead's full check subsequently found the existing saved-composition
regression still expected only the original 19 log calls. The intended example
adds four calls, so that exact expectation was stale; this is a missed test
update, not a newly discovered compiler failure. The full failed run remains
in the lead's `before-test-update/check.log`.

Under preserved `cc-prompt-iteration02.md`, the lead authorized exactly one
additional source path: `test/forms/parametric-callables.test.js`. Luna appended
only four expected tuples to the existing assertion, in three added lines:
original Err identity true, `Ok:0` and the range Err text, exact callback trace,
and the zero/false plus second retry labels. CDC inspected the exact Git diff:
all 19 original tuples, `assertEquals`, both compiler routes, import-removal
check and the rest of the file remain unchanged. Test SHA-256 is
`65acc2826cf2e678571ff7e7fff706551f4260d1cc3a5296ddf39e0337dd3ab1`.
The original three teaching hashes were independently rechecked and unchanged.

CDC independently ran from the source task, with private DENO_DIR, XDG cache
and TMPDIR:

```sh
deno test --config project.json --cached-only --frozen --allow-read --filter 'saved composition lesson preserves timing, partials and receivers' test/forms/parametric-callables.test.js
```

Result: **1 passed, 0 failed, 31 explicitly filtered**. That one test executes
both existing compiler entries. Luna separately ran the complete file with
the repository config: **32 passed, 0 failed** (CC-attested). CDC's targeted
output and exact patch are under
`s05/cdc/post02/`; Luna's pre-fix copy and whole-file log are in
`s05/cc/post02/`. `git diff --check` also passed independently.

Correction 02 is focused-green and the frozen test window was returned to the
lead immediately. No compiler, lesson, guide, skill or Book bytes changed.
The prior 32-route independent observations remain applicable for their
unchanged programs/compiler/packages and are retained, not relabelled as new
execution. CL-05 still requires the lead's fresh full rerun and final source
pin; the earlier full gate is not treated as green. Two substantive review
corrections are now recorded in S05. No arc acceptance follows from this repair.

## CL-05 lead integration addendum

The subsequent full run at the frozen four-file diff passed, including
the corrected regression. Language `692c6bdd` and Book `ed248c7`
reproduced the tested changes and committed citations passed.
[Lead verification and packet](../artifacts/s05-teaching.md) records
the 44 observations, earlier failures, full rerun, DD-37 and both
rendered editions. Extraction reproduced both independent scores and
the historical comparison. This addendum completes CL-05 locally.
The cutoff of the independent review above is unchanged.
