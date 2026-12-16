# S02 CC evidence

OpenAI gpt-6-luna high, assigned CC. CDC gpt-6.1-sol high independently reviews.
Source codex/p12-a01-source dd3f45adb0c14695615571458ae610fe627db12f and Book
codex/p12-a01-book 222035bfb4ac32485006fb6c10ef4139932e0606 clean at intake.
Planning mutation is held during concurrent Git recovery. This temporary record
will be transferred to the assigned S02 artifact after CDC clears the hold.

## Intake coverage

Prompt, slice-plan, ledger and arc-plan read in full at planning 1f5d7ea8.
Project plan authority 13–56 and delivery/verification 170–233, S01 verification
81–end and retrospective full, source and Book AGENTS full. Source and Book
worktree lists, branches, HEADs and status inspected. Baseline is clean.
Installed collaboration-framework, work-verification, testing, Rust and
JavaScript/Deno SKILL.md and source skills/lykn/SKILL.md read through EOF.
Engineering methodology roles 85–105 and Autonomous 330–554, intake guide07
329–406, verification guides01/02 and testing guides01/03 full. Rust guide11
AP02/05/06/09/12/18 and summary, JS guide09 ID01–03, guide03 ID01–04 and
Deno guide12-02 ID01–04 read. Source philosophy preamble/principles 1–88 and
contributor implications 159–197, guide09 ID01–04 and guide16 ID01–04/12–14.
Initial output truncation recovered with bounded reads. All source and Book
content is at the above baseline except ignored prior S01 control.

Native classifier forms.rs 441–850 and 7632–7800, semantic_roles.rs 1–218,
emitter forms.rs 645–1050, 2634 onward through try branch and 5145–5240 read.
Public expander-core.js expandChildrenTail, expandTryStatement,
expandResultClause, expandTryResult, expandDeferredExitBody and call sites;
classifier.js mayHaveTailTry and deferred hooks read in bounded sections.
Full abrupt-tail, tail-try, try-catch tests and abrupt runtime fixture,
compile_validation_parity.rs, anonymous-body query and fixture inspected.
Complete rg call-site query for emit_direct_try_children,
emit_tail_try_function_body, expandTryStatement, expandTryResult excludes
embedded copies as exact mirrors and historical planning. Retained minimal
guard and ignored S01 function-original witnesses read in full.
Six mapped Book chapters plus Makefile/book.toml full. Source Makefile
fresh-artifacts/check/test/docs/citation/publishing targets and project.json,
M6 test and expander/embedded.rs inspected. Guide04 close and conditional
dependencies will be loaded before close.

## Contract readback

The classifier currently walks all try children with the parent role
(classifier/forms.rs:500–515), while sequence_use (semantic_roles.rs:146)
assigns only a consumed sequence's last expression the parent role. Split the
protected sequence from catch/finally, walk catch executable forms similarly,
and keep finally statements. A nested bind initializer or call operand remains
Value and must still reject a no-else if. Catch binding patterns retain their
own grammar. A bound try head stays a call. Native emission's generic catch
children otherwise become Value, even in a top-level statement try. Reuse the
statement helper at both ordinary and kernel entrypoints without changing
direct_return_region; preserve result-tail and checked-exit machinery.
Public expandTryStatement already sequences statements and expands catch
pattern values; expandTryResult gives only protected/catch tails the result
role and finally statements. Prove this by executing the same fixture on
native checked/stripped, public, browser, JSON and cold materialized routes.
Assert true/false and ordered once-only effects, genuine nested consumed
rejection, malformed diagnostics and S01/anonymous regressions. Revisit the
four Book catch alternatives as statements and teach a genuine consumed
negative across the six mapped pages. S02-01–08 require fresh candidate
artifacts, full make check, citation, actual changed Book fences/native runs,
normal HTML/EPUB and rendered-file/navigation inspection. Local paired commits
and attestation go to CDC for independent review. No integration, publication,
other slices or Python/Node/Elixir execution.

## Execution and final evidence

The planning hold was cleared by CDC after the same-second fetch race was
identified. No planning Git repair was performed. Guide04 closing-slices was
read in full before this report. The later integration amendment is owned by
CDC. This CC performed no fetch, rebase, integration or push.

Source candidate `7e125d48f5aa371c722ba6a8b755fc36e5f26251` on
`codex/p12-a01-source`, Book candidate
`38061f2eae7391f39743f17a2e896d40acf919b3` on `codex/p12-a01-book`.
Both clean after explicit-path `git commit --only`, with both required trailers.
Native changes are classifier/forms.rs, emitter/forms.rs,
test/fixtures/tail-try-contract/guard-roles.lykn and test/forms/abrupt-tail_test.lykn.
The six Book paths are listed in the closing report. Both `git diff --check` passed.

Baseline native CLI rejected the retained original guard and S01 function
witness with `if in expression position requires an else branch` at 6:5.
Both compile after the fix. The native classifier test covers 5 positive and 6
negative sources, including nested consumed values and catch default slots.
The emitter uses the existing try sequence helper without changing the
return-region flag. Public production source remains unchanged because the
existing statement/result adapters already have the needed roles. Embedded
mirrors therefore require no refresh.

`make fresh-artifacts` succeeded. `cargo test -p lykn-lang test_try_guard_roles_follow_protected_catch_and_cleanup_sequences`
selected 1 passing test. `cargo test -p lykn-lang --lib emitter::forms::tests`
passed 206. `cargo test -p lykn-cli --test compile_validation_parity` passed 3.
`deno test --config project.json -A test/forms/abrupt-tail_test.lykn` passed 6
in the focused compiled test run, including the two retained S01 tests. The
new runtime fixture checks 6 routes including native checked/stripped, public,
browser, JSON and cold embedded, with exact outputs and ordered effects.
The negative tests exercise 5 native sources with no output and 4 sources
across 3 public/browser/JSON routes. Malformed clauses reject without panic.

Full `make check` passed with narrow approved loopback access, Deno 2.9.6 and
standard DENO_DIR. Rust library 1338 passed, Deno 1758 passed in 89 steps,
documentation 486 passed. The gate includes existing tail-try, anonymous-body,
CLI parity, publishing and M6 cold embedded tests. Post-commit
`make check-cited-paths` passed 64 documents and 601 historical citations.
Logs are under source `target/p12-a01/s02/`, especially `check-4.log`,
`focused-6.log`, `emitter-focused.log`, `cli-focused.log` and
`cited-postcommit.log`.

Book `lykn test` with six repeated `--docs` selectors and `--fence lisp`
passed 22 blocks. Seven extracted positive examples compiled and ran on native
checked and stripped routes. Three consumed-negative examples rejected with
the required diagnostic and no output. `make build-mdbook
PUBLISH_CONTENT=target/p12-a01/s02/book` passed with approved renderer network.
mdBook and epub 0.5.4, Mermaid 0.17.1. The Mermaid preprocessor warned it was
built against mdBook 0.5.0. `make test-build` passed 15. Reviewed the six
rendered HTML and EPUB passages and EPUB navigation in generated files.
No visual browser inspection or screenshot was performed. Book logs and
rendered outputs are under its `target/p12-a01/s02/`.

Earlier attempts exposed formatting, Lykn no-json-deep-copy lint, and a focused
negative test that threw during expansion before its assertion. These were
corrected before the successful full gate. An initial post-commit citation
command and focused CLI command lacked Deno on PATH and failed. Both passed
with the documented runtime PATH. Earlier focused execution also required
correct imports and approved loopback access. No generated output was repaired
and no gate was skipped. No Python, npm/Node or Elixir was executed.

## Iteration01 intake and contract readback

Assignment `cc-prompt-iteration01.md` at planning e1eab7b9, refinement 1/5,
OpenAI gpt-6-luna high. Source clean at 38bae33c9af77285daa7ce08339d593e90594a65
on codex/p12-a01-source, Book clean at 38061f2eae7391f39743f17a2e896d40acf919b3
on codex/p12-a01-book. Both worktree lists, HEADs, branches and statuses checked.
Planning contains unrelated concurrent Project09 index/worktree changes, which
were left untouched. Original prompt, slice plan, ledger, evidence and report
read again. Original intake receipts above remain applicable to the unchanged
contract. Project-management guide03 lines 202–259 read for iteration
preservation. The initial prompt and observations remain preserved.

Additional source read in full for the named symbols, with caller search across
`crates` for collect_default_paths, binding_default_paths, binding_default_values,
raw_binding_default_paths and at_path. lexical_regions.rs lines 315–402 and
517–563, classifier/forms.rs lines 719–792 and 7775–7800, existing
lexical_regions tests 565–590 and relevant lexical_owners call sites
1273–1285 and 1497 onward inspected. All query hits were reviewed, including
internal recursive collector calls and existing parameter-list consumers.

`collect_default_paths` (lexical_regions.rs:339) owns raw binding structure and
uses typed=false for kernel defaults, rest/spread, nested arrays/objects and
aliases. `binding_default_values` (543) projects a parameter list, so passing
an isolated catch binding to it would walk the wrong shape. Add a crate-private
single-pattern borrowed projection using the same collector and `at_path`
(555), then visit each returned default as Value in `walk_try_args` (719).
Delete the duplicate recursive classifier grammar. Protected and catch bodies
retain sequence roles, finally remains Statement, structural names and keys
remain unvisited. No changes to emitter or Book text are needed. Add projection
and classifier boundary tests for nested alias/rest/default and consumed
no-else rejection with valid defaults. Repeat fresh native/public/browser/JSON/
cold proof, full source gates and all paired Book gates using the new binary.
Only the local source correction and the two assigned planning records are
mutable here. CDC owns integration and acceptance.

## Iteration01 execution and fresh evidence

The duplicate `walk_catch_pattern_values` was removed. The new crate-private
`pattern_default_values` in lexical_regions.rs projects borrowed values through
`collect_default_paths` and `at_path`. The classifier visits them in Value role.
No emitter, public compiler, embedded mirror or Book text changed in this pass.
The new projection test covers nested spread, alias, array, rest and defaults.
The classifier test accepts complete conditionals and rejects both nested
no-else default expressions with two diagnostics.

`cargo fmt --all` and `git diff --check` passed. `make fresh-artifacts` rebuilt
the release candidate and packages. Focused Rust classifier and projection tests
passed 1 each, emitter selection passed 206, and CLI parity passed 3.
`bin/lykn test` selected abrupt-tail and tail-try, 13 passed. The separate
`deno test --config project.json -A test/forms/semantic-roles.test.js` passed
16 tests with 46 steps, including the anonymous statement-body fixture.
The first focused run lacked loopback permission and had 12 passed, 1 failed
with OS error 1. The narrow approved rerun passed all 13.

Full `make check` passed with 1341 Rust library tests, 1761 Deno tests in 94
steps and 486 docs tests. M6 cold materialization, publishing, CLI and existing
negative contracts passed in the gate. Post-commit `make check-cited-paths`
passed 64 documents and 601 historical citations. Source logs are in
`target/p12-a01/s02/iteration01-*.log`. The source correction is
`97e959a45bef05baa45c78f06f752f09a44f8e8f` on `codex/p12-a01-source`,
committed with `git commit --only` for classifier/forms.rs and lexical_regions.rs
and the two required trailers. Source is clean.

The unchanged Book remains `38061f2eae7391f39743f17a2e896d40acf919b3`
on `codex/p12-a01-book`. Six repeated `--docs` selectors with `--fence lisp`
passed 22 blocks using the new binary. Seven extracted positives compiled and
ran with and without `--strip-assertions`. Three negatives each exited 1 with
the expected no-else diagnostic and no output file. Initial chained Deno run
failed with exit 127 because PATH was assigned to its first command only.
Exporting PATH resolved it and all 14 runs passed.

`make build-mdbook PUBLISH_CONTENT=target/p12-a01/s02/iteration01-book`
passed with approved renderer network. The existing Mermaid warning about
mdBook 0.5.0 versus 0.5.4 remains. `make test-build` passed 15. All six HTML and
EPUB passages and EPUB navigation entries were inspected in rendered files.
No visual browser inspection was performed. Book logs and output are under
`target/p12-a01/s02/iteration01-*`. Book is clean and no new commit was needed.
No integration/ref synchronization or external action was performed. No Python,
npm/Node or Elixir was executed. No generated JS/maps were repaired.
