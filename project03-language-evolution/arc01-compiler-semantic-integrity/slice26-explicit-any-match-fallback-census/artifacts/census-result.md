# S26 explicit-any match fallback census

## Scope and conclusion

This is a planning census for the pinned 0.6.x source, not a checker change.
The temporary observer identifies a narrow set of matches whose complete
subject is a lexically resolved, direct reference to a plain, typed `:any`
formal. It preserves current analysis and runtime behavior. Within that
boundary, the completed population contains **25 candidate match sites in 20
compiler inputs**: 9 sites in 5 source units and 16 sites in 15 documentation
units. Every candidate source unit passed the pinned ordinary CLI `check`,
and every candidate documentation input passed pinned CLI compilation. These
are candidate migrations, not a decision to reject any program.

The active rule does not include aliases, members, calls, literals, `:object`
or other typed parameters, shadowed locals, default/rest/destructured formals,
or raw parameters. S25's fresh-constructor route remains separate and
unchanged; this census does not subsume it. Existing
unguarded fallback arms are counted as coverage already present, and guarded
arms (including `:when true`) remain guarded. No fallback is inferred from the
compiler's generated defensive throw.

## Population and provenance

The source observer report has 293 requested units: 289 completed and 4
read/expand-stage failures. All 4 stage failures coincide with baseline CLI
invalid macro fixtures. The sealed source CLI accepted 287 units and rejected
6; the other 2 baseline-invalid units completed observation but remain
existing rejects. The 5 candidate source units are all among the accepted
units and pass `check` with exit 0; root separately compiled all 5 with exit 0.

The real extractor supplied 407 documents (31 source documents and 376 Book
`src` documents), 956 fenced blocks, and 922 compiler inputs. The final native
documentation report has 916 complete inputs and 6 read/classify-stage
failures (1 read, 5 classify).
The 15 candidate documentation units all compile with exit 0, accounting for
16 sites. Root separately replayed the 6 existing invalid documentation inputs;
the other 901 non-candidate inputs were not all re-run through the CLI. The
extractor's skip, fragment, and compile-fail annotations remain separate
dispositions, not candidate matches: 31 skips (15 source and 16 Book), 3
fragments, and 16 compile-fail annotations.

All source and documentation candidates are exact-ID joins to their frozen
native requests and actual CLI receipts. For documentation the native
observer receives the original document path, while the CLI's
`--source-context-path` receives its parent directory. The effective config
was the source-root `project.json` (SHA256
`6c87aae5329749ae2011dff30a0952f4766575b898e14ca56c406fc0ae2ad3fb`); no
`project.local.json` was present. The native observer uses strict `.lykn` and
lax `.lyk` classification, matching the CLI route. These choices and the
failed attempts are recorded in [execution](cc-execution.md).

## Candidate migrations

Every row below has an unguarded fallback count of zero and a baseline CLI
exit of 0. The target and formal are direct symbolic references to a simple
`:any` formal. Source coordinates are source spans; documentation coordinates
are extracted fence IDs followed by the observed source line and column.
These examples need caller-chosen unmatched behavior, such as a descriptive
`Error` where the domain says an unknown value is exceptional. A silent `0`,
empty string, or other invented success result would change the contract.

| Source unit / input | Match sites | Suggested caller decision |
| --- | --- | --- |
| `examples/surface/data-types.lykn` | `unwrap-or` `opt` at 10:9; `describe-outcome` `outcome` at 26:9; `tree-sum` `tree` at 43:9; `classify` `opt` at 59:9; `extract-name` `result` at 78:9 | Decide how a value outside each named variant family should be handled. `unwrap-or` can use its existing `fallback` parameter for non-Option values; the other functions should report invalid input or document another explicit caller policy. |
| `examples/surface/showcase.lykn` | `describe` `shape` at 17:9 | Preserve the three Shape cases and add deliberate behavior for non-Shape values. |
| `test/fixtures/semantic-roles/adt-exported-fields.lykn` | `f` `x` at 4:3 | This fixture has no open-value fallback. Add one if the test is meant to accept arbitrary values; otherwise make its intended input contract explicit without disguising the current `:any` boundary. |
| `test/fixtures/semantic-roles/adt-unexported-fields.lykn` | `f` `x` at 4:3 | Same decision as the exported-fields control; retain this visibility control. |
| `test/surface/type_test.lykn` | macro-expanded `area` `shape`, visitor path `[4,0,3,0,0,0,4,0]`, span `0:0` | The nested test exercises a Shape-only match over an explicit `:any`. Decide the unmatched behavior and retain the test's intended compiler/runtime assertion. The zero span is an expansion/source-mapping limitation, not an invented source coordinate. |

The source census found 12 active direct-any sites total: 3 already have an
unguarded source catch-all and 9 are candidates above. The 3 already-covered
sites are the `inspect` match in each ADT field fixture and
`test/fixtures/semantic-roles/bind-consumed-group-match.lykn`'s `flag` match.
They are not additional migrations.

| Documentation input | Observed active direct-any site(s) | Suggested caller decision |
| --- | --- | --- |
| `docs/guides/01-core-idioms.md#39`, `#40` | `handle-result`, target `r`, lines 9:3 and 7:3 respectively | These are duplicate Result examples. Add explicit behavior for values outside `Ok`/`Err`, or consolidate the duplicate and correct the surrounding exhaustiveness claim. |
| `docs/guides/02-api-design.md#13` | `shape`, 13:3 | State the policy for values outside Shape. |
| `docs/guides/02-api-design.md#31` | `shape`, 7:3 and 12:3 | Both area examples need the same explicit open-input policy; retain the ordinary valid Shape outputs. |
| `docs/guides/03-error-handling.md#32`, `#33` | `err`, 10:3 and 8:3 | Define handling for an error outside the listed cases; preserve rethrowing when that is the intended semantics. |
| `docs/guides/05-type-discipline.md#4`, `#5`, `#25` | `area`/`shape`, 8:3, 7:3 and 8:3 | Keep the familiar Circle/Rect/Triangle cases and add a deliberate non-Shape result. Correct the claim that a missing match arm already causes a compiler throw. |
| `docs/guides/05-type-discipline.md#19`, `#20` | `config`, 5:3; `level`, 6:3 | Make invalid config/level behavior explicit without returning an unrelated default. |
| `src/part1/chapter2/3-the-surface.md#7` | `shape`, 9:9 | Preserve the surface example and show the chosen unmatched-value behavior. |
| `src/part4/chapter20/6-functional-alternative.md#2` | `shape`, 8:9 | Preserve the functional example and make its open-input policy explicit. |
| `src/part8/chapter36/4-renderer.md#1` | `block`, 14:3 | Decide how to handle a renderer block outside its listed forms; do not introduce a silent fallback. |
| `src/part8/chapter37/3-storage.md#1` | `entry`, 6:3 | Decide how an unknown stored entry is reported or represented. |

The documentation table has 16 sites in 15 distinct units. Each unit was
matched to its actual extracted input and a successful ordinary CLI compile;
this is not a claim that every other documentation input was CLI-replayed.

## Separate observations and boundaries

The census also records non-active strata rather than folding them into the
candidate total: direct references to other explicit parameter types, direct
names without an active formal origin, aliases/member/call/literal targets,
and raw/default/rest/destructured formals. Formal controls for default, rest,
destructured and raw parameters were observed separately. Root's independent
controls covered direct and captured formals, shadowing, aliases, `:object`,
guarded/named fallbacks, constructor-valued inputs, and a real expanded macro.
CDC independently replayed the Guide 05 and macro controls and ran a Lykn
query that checks unique occurrence IDs, source/doc candidate joins, and
fallback facts. These checks support the observer boundary; they do not
authorize a live diagnostic.

The source census includes the full test file `type_test.lykn` as an actual
candidate because the macro expansion exposes its nested `area` definition to
the native visitor. This is not a claim that arbitrary embedded Rust/JavaScript
source strings were scanned. The source CLI baseline's six rejected units and
the documentation stage failures stay existing invalid/unobserved strata, not
new candidate rejections.

One existing runtime limitation affects the `data-types.lykn` positive
example: the sealed CLI compiles it, but current generated/runtime execution
fails at the first `Some` use with `ReferenceError: Some is not defined`,
despite its existing auto-import comment. This is a pre-existing Option
runtime/import mismatch, not evidence about the proposed fallback rule; no
Option import or runtime behavior was repaired here. The other route and
control checks are attributed separately in the execution receipt.

## OC dispositions proposed for CDC / Operator review

| OC | Proposed disposition | Evidence and limit |
| --- | --- | --- |
| OC-01 — direct formal identity and fallback facts | **Met for the declared boundary.** Keep active matching restricted to direct, lexically resolved simple `:any` formals; retain the separately reported formal-shape and other-target strata. | Test-only facts use existing visitor and lexical shadow/callable events; focused tests and independent named controls passed. No value-flow or all-unproved classifier is proposed. |
| OC-02 — full population and candidate validation | **Met with explicit route partitions.** Treat the 20 CLI-accepted candidate units as the current migration list; keep source/doc stage failures and baseline rejects out of it. | 293 source units and 922 extracted doc inputs observed; 5 source candidates/9 sites pass check and compile, and 15 doc candidates/16 sites compile with exit 0. Unaffected inputs were not all CLI-replayed. |
| OC-03 — no shipping behavior change | **Met for the research patch, subject to CDC review.** Preserve this patch only as planning evidence; it is not ready to merge into product source. | Patch touches only `match_subject.rs` test-only observations/tests; focused tests, match-subject selection, formatting and locked/offline Clippy passed. Root's separate 20-call ordinary CLI and generated-JS/diagnostic parity comparisons were byte-identical. No full `make check` is claimed. |
| OC-04 — future Book application | **Proposal only.** In Chapter 10 §10.5, introduce or revise a complete explicit-`:any` response function with an intentional unmatched policy; in §10.7, use a separate native negative example showing missing and guarded-only fallback behavior as future expected behavior. | Current §10.5 has four lisp fences but no active simple-any formal; §10.7 has no lisp fence. This census proposes a truthful paired teaching change, not a compiler result or Book edit. Preserve the closed-family and guard controls, and distinguish the separate §13.6 conditional behavior. |
| OC-05 — independent reconciliation and checkpoint | **Await CDC reconciliation and Operator decision.** No enforcement, Book change, source commit, integration, or follow-on opening is authorized by this report. | Raw requests/reports, helper identities, root/CDC validations, failures and exact scope are recorded in `cc-execution.md`; the independent checkpoint is CDC-owned. |

## Evidence pointers

The working-tree observer source was `match_subject.rs` SHA256
`cf4ada6948c7d5caa05b6fd645609d396f581c4c9ec0105f4c46a0c1c5aa518a`;
the archived `git diff --binary` patch is SHA256
`dc8e573e8d81173e580cd3833b29802d578cebffc587ab4560a13bc1fc85ce05` at
`artifacts/receipts/s26-match-subject-observer.patch`. These hashes describe
the source file and patch respectively, not competing versions. The test
binary was SHA256
`d02a32242d3999705997aeb7929fabe74f2a0204628276e344d64eb8ef3be335`.

Final source/doc request hashes are `7012eaa12be35b5435de5965c77862abcff0fbd64124dffa398d74e0001de969` and
`e86cd7748596560c2df0eefca6b9ca23238e442d32a630781f3a58eec11533ab`; final
native report hashes are `5c67c902978b5dc12a36bb2df310c05cf6f9bad27b873d31f3314fbcd017bfbe` and
`10b7d6e9a259dfd1623b80a40db38f477665046366bbe1409d7ccc5e70c5f2da`.
Root's frozen source CLI, extractor and candidate-doc CLI receipts are retained
under `/private/tmp/lykn-s26-root-review/target/` with hashes in
`cc-execution.md`. CDC's real Lykn reconciliation helper is
`artifacts/tooling/cdc-assert-census.lykn` SHA256
`2d7716be4698905a845ecef8499134122001e4d586896688ca6e711385f7c01d`.

No raw generated JSON or compiled JavaScript is copied into planning; those
remain under ignored `target/` paths. No product source commit, Book edit,
full `make check`, live diagnostic, merge, push, release, or hosted CI is
claimed.
