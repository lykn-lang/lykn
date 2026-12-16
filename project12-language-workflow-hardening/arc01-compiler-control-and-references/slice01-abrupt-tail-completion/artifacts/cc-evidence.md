# S01 CC evidence

CC uses the Operator-selected OpenAI gpt-6-luna high configuration. CDC owns
independent review. Source c12e0da7373079be16b7f06a6cf45687a486242c and Book
28d1e050a36a82c6ee5f4fc3f08737a522fae30d were clean on the assigned branches.
Worktree lists and statuses were inspected before implementation. Planning
remains CDC-owned apart from this evidence and the closing report.

## Intake

Read the complete issued cc-prompt.md, slice-plan.md, ledger.md and both
AGENTS.md files, and the arc plan. Read project-plan.md lines 13–56 and
170–233. Read the complete collaboration-framework, work-verification,
testing, rust-guidelines, javascript-deno-guidelines and source skills/lykn
entrypoints. The first combined output was truncated; individual reads recovered
the entrypoints. Read engineering-methods 01 lines 85–105 and 330–554 and
07 lines 305–406, work-verification 01/02 and testing 01/03 in full,
project-management 04 in full for closing. Rust 11 AP-02/05/06/09/12/18
and summary, JS 09 ID-01–03, 03 ID-01–04 and Deno 12-02 ID-01–04
were read in their complete section extents.

Read source philosophy, guide 09 ID-01–04 and guide 16 documentation
testing ID-12–14. Read native forms.rs direct-tail/function bodies lines
2634–3078, tail analysis and checked exits 4841–5360, single/multi-clause
and match emission 5361–5770 and 6058–6190. Read public classifier
mayHaveTailTry, deferredExitSpec and named/anonymous/multi-clause hooks,
and expander-core direct-result lowering, exitShape, captureExit and
expandDeferredExitBody. Read embedded.rs in full, Makefile, project.json,
tail-try test and runtime fixture, throw.test.js, all five Book pages,
Book Makefile and book.toml. Source and Book are the clean baselines above.
The planning data query read minimal-tail-throw.lykn in full and
discoveries.md lines 1387–1422 and 2117–2136, including the retained
inspect match. Other historical findings are outside this slice.

## Contract readback

The slice plan and ledger limit work to the paired S01 candidates. The native
direct destination machinery in forms.rs already emits statements for abrupt
exits and the checked observer handles surviving returns after finalizers.
The public classifier must defer the same bounded result-tail shapes and the
expander must retain the completion region instead of initializing a result
with a throw. Type checks precede postconditions on normal returns only.
Neither detection may descend into call arguments or nested callables.
Preserve static NoValue and consumed no-else rejection, lexical scope,
macro-once behavior, and stripped and multi-clause routes. The five Book
lessons must demonstrate the same behavior. Acceptance requires real
native/public/browser/JSON/embedded execution, full make check, committed
citation and package checks, candidate-local Book fences and HTML/EPUB
render review. No integration or external action is authorized.

## Implementation and verification

Source candidate `dd3f45adb0c14695615571458ae610fe627db12f` on
`codex/p12-a01-source` and Book candidate
`222035bfb4ac32485006fb6c10ef4139932e0606` on
`codex/p12-a01-book`. Both worktrees clean after explicit-path
`git commit --only` with both required trailers. The source extends the
existing direct-completion selector to throw result tails. The public
classifier retains its existing exported detection name and macro handling.
The expander routes result regions and transfers through the existing exit
adapter. Both maintained JS files were copied to their tracked embedded
source mirrors.

`make fresh-artifacts` built the candidate release binary and five packages.
The two original native specimens failed before the repair and ran after it.
`bin/lykn test test/forms/abrupt-tail_test.lykn test/forms/tail-try_test.lykn`
passed 9/9. The new runtime oracle executes native checked and stripped,
public, browser, expanded JSON and cold materialized embedded output. It
checks identity, exact effects, return type, postconditions, match fallback,
anonymous and multi-clause paths and finalizer ordering. Existing tail-try
tests retain NoValue and malformed-catch controls. Raw
`deno test --config project.json -A test/forms/throw.test.js` passed 2/2.
Focused `cargo test -p lykn-lang emitter::forms` passed 206/206.
`cargo test -p lykn-cli --test macro_dependencies
m6_embedded_compiler_payload_matches_canonical_and_runs_from_cold_cache`
passed 1/1. New embedded execution uses a fresh task-owned XDG cache and
checks both mirrored files against maintained source bytes.

Full `make check` first failed on a new lint warning for the JSON
round-trip. Binding the serialized value separately follows the existing
public-boundary test pattern. The next run passed lint but failed 1/267 CLI
unit tests when the sandbox denied a loopback socket. The full rerun with
tool-approved loopback access passed. The Rust log contains 2,170 passes
across 59 test binaries, zero failures or ignored tests. Lykn reported
1,754 passes and 89 steps, documentation 486/486. Clippy, formatting,
syntax, lint and dependency checks passed. `make test-publishing` passed
with the same loopback access, without publishing. Post-commit
`make check-cited-paths` passed for 64 documents and 601 historical
citations covered by the existing census. No dependency or snapshot changes.
Logs remain in source `target/p12-a01/`, particularly
`make-check.log`, `make-check-rerun.log`, `make-check-loopback.log`,
`native-forms.log`, `m6.log`, `throw-deno.log`,
`test-publishing.log` and `cited-committed.log`.
Environment used Deno 2.9.6 from
`/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime`,
`DENO_DIR=/Users/oubiwann/Library/Caches/deno` and
`XDG_CACHE_HOME=<source>/target/p12-a01/xdg`.

## Book validation

The candidate CLI accepts repeatable `--docs`. An initial positional
invocation selected only the first page. The corrected command used
`--docs src/part2/chapter7/1-func.md --docs
src/part2/chapter8/1-contracts.md --docs
src/part2/chapter8/5-strip-assertions.md --docs
src/part2/chapter9/5-exceptions.md --docs
src/part7/chapter33/4-three-phases.md --fence lisp`.
All 5 files and 16/16 blocks passed, 0 skipped. No lykn-tagged fences added.

Native compilation of the first drafts of the function, strip, exceptions
and phases examples each exited 1 with `if in expression position requires
an else branch` at the terminal if in a catch body. The respective diagnostic
locations in the copied snippets were 6:5, 5:3, 9:5 and 5:17. Each now
supplies an explicit `undefined` else for that consumed result. Compiling
and running the four corrected snippets passed. This leaves S02 ownership
of non-tail try-guard handling unchanged. A separate native checked/stripped
control in source `target/p12-a01/book-controls/positive.lykn` passed both
runtime runs, checking post count, thrown message and typed mismatch.
`(bind consumed (if true 7))` was rejected with exit 1 and the same
no-else diagnostic. Native sample compilation emitted unused-binding
warnings, which did not prevent execution.

Normal `make build-mdbook PUBLISH_CONTENT=target/p12-a01/book` passed
HTML and EPUB. The installed mdbook 0.4.52 could not parse the epub 0.5.4
context. Offline installation of mdbook 0.5.4 failed, and initial sandbox
network DNS and remote license image lookup failed. Tool-approved setup
installed mdbook 0.5.4, mdbook-epub 0.5.4 and mdbook-mermaid 0.17.1 into
`/private/tmp/lykn-p12-a01-tools` using Rust 1.97. The older Mermaid
0.16.2 could not parse the 0.5 context. Final render succeeded with a
warning that Mermaid was built against mdbook 0.5.0. The normal renderer
fetched the existing Creative Commons image with approved network access.
`make test-build` passed formatting, Clippy and 15/15 tool tests.
Inspected the five rendered HTML passages, their previous/next links,
and the five corresponding EPUB entries and changed text via unzip.
This was rendered-file inspection without a visual browser screenshot.
Logs are `/private/tmp/lykn-p12-a01-book-fences-final.log`,
`/private/tmp/lykn-p12-a01-book-render-final2.log` and
`/private/tmp/lykn-p12-a01-book-test-build.log`.

All results above are CC attestations. CDC independently reproduces and
decides ledger acceptance.
