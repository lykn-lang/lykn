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
