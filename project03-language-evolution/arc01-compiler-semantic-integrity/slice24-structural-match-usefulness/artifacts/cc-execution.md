# CC execution intake and contract readback

## Assignment and source state

Current assignment: `cc-prompt-iteration01.md` (refinement 01/5), with the
preserved initial `cc-prompt.md`. The implementation and independent review
contexts remain Luna6 High CC and Sol6.1 High CDC. Source is the dedicated
`codex/p03-a01-s24-structural-usefulness` worktree at opening pin
`7a5db68775731931c081119860bc5557715a4cdc`; Book is the dedicated
`codex/p03-a01-s24-structural-book` worktree at `26267637b77ca84429738314f0c92c231f564b3f`.
Both were clean at intake. At this readback the only source modification is
`crates/lykn-lang/src/analysis/match_check.rs`; Book remains untouched.

Chronology correction: I began two inline tests before completing the required
reading. On the old implementation, the focused module selected 21 tests: 19
passed and the two new tests failed on false unreachable warnings (top-level
fallback at line 3; nested `Entry` fallback at line 4). I then added a private
recursive predicate and the same module passed 21/21. CDC interrupted further
dependent work. No intake receipt existed then. These are preserved doer
observations, not independent acceptance. This readback and the complete
manifest were completed afterward; I do not represent them as preceding those
edits or runs. A later `git diff --check` after the source reads but before this
record exited 0; it was a whitespace check, not a behavioral validation.

## Loaded extents

All installed-skill files below are from the personal codex-home catalog at
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`.
Text was read in complete files or contiguous ranges; no required portion is
known to remain truncated.

| Required material | Loaded extent / source state |
| --- | --- |
| Initial `cc-prompt.md`; current `cc-prompt-iteration01.md`; `slice-plan.md`; `ledger.md` | Complete files. Current plan has five open SU rows. |
| Source `AGENTS.md`, source `skills/lykn/SKILL.md` | Complete files at the task source pin; Lykn skill lines 1–898 were loaded in contiguous chunks. |
| Book `AGENTS.md` | Complete file at Book pin. |
| `collaboration-framework/SKILL.md` v3.2.0 | Complete file, lines 1–587 in contiguous chunks. |
| `rust-guidelines/SKILL.md` v2.0.0 | Complete file, lines 1–611 in contiguous chunks. |
| `testing/SKILL.md` v1.3.0; `testing/guides/01-testing-discipline.md`; `testing/guides/03-validation-gates.md` | Complete files. |
| Engineering methodology | `Roles and Shared Invariants` (85–105), `Two-Contributor Workflow` (106–157), and the complete `Autonomous Mode` section (330–554), including subsections. |
| Implementation prompt authoring | `Required reading and CC intake` (305–406), complete named section. |
| Framework close/verification contracts | PM `guides/README.md` complete; work-verification guides `01-ledger-discipline.md`, `02-evidence-strength.md`, `03-row-closure.md`, `04-silent-drop-checks.md`, and `05-independent-verification.md` complete. |
| Rust anti-patterns | Complete AP-04, AP-08, AP-12, AP-58 entries in `rust-guidelines/guides/11-anti-patterns.md`. |
| Source `docs/guides/09-anti-patterns.md` | Complete file, contiguous ranges 1–245, 246–535, 536–825, 826–1129. |
| Source philosophy and type discipline | `docs/philosophy.md` Preamble and Principles 1–3 (1–89); `docs/guides/05-type-discipline.md` ID-04 (127–171). |
| Source checker / pattern implementation | Complete current `analysis/match_check.rs` (including the present delta and tests) and complete `analysis/pattern.rs`. |
| Maranget | `analysis/maranget.rs` complete production algorithm through `is_complete_signature` (1–248) and the existing usefulness tests (249–576). |
| Analysis diagnostics | `AnalyzedUnit::diagnostics` and `AnalysisFailure::diagnostics` in `analysis/mod.rs` (relevant definitions, lines 1–146). |
| Runtime structural branch | `emitter/forms.rs::compile_pattern_node`, including the full `Pattern::Obj` branch (approximately 5150–5275). |
| Baseline and witnesses | Complete `artifacts/baseline.md`, all five `artifacts/fixtures/*.lykn`, plus the two unchanged Project11 `structural-wildcard.lykn` and `structural-only.lykn` inputs at their named planning paths. |
| Book sources | Complete current `src/part2/chapter10/5-structural.md`, adjacent `4-guards.md`, and `book.toml`. |
| Doctest behavior | `crates/lykn-cli/src/doctest.rs`: fence extraction/look-ahead (`1–275`), expected-output and compile-string generation branches (`440–525`), and their relevant tests (around 1480–1530). |
| Build/test gates and imports | Source Makefile rules `fresh-artifacts`, `test-rust`, `test-suite`, `test-docs` (214–278), `common-checks` and `check` (354–376); full source `project.json` import map. |
| Conditional local console dependency | Triggered by the Book’s ordinary source example. Complete source `lib/consl/README.md` and `lib/consl/deno.json` loaded; `project.json` maps `@lykn/consl` to `target/lykn/build/consl/mod.js`. |

## Contract readback

`deconstruct_pattern` preserves `Pattern::Obj` as `DeconPattern::Structural`
and recursively lowers constructor fields (`analysis/pattern.rs`). In the
shared Maranget algorithm, queried Structural patterns use `default_matrix`,
and `default_matrix` admits Structural prior rows as wildcard-like. That same
algorithm powers both usefulness and exhaustiveness (`analysis/maranget.rs`),
so changing shared behavior could alter acceptance. The permitted fix is local
to the separate reachability prefix in `match_check.rs`: ask every current row
against the existing prefix; append a previous row only when it is unguarded
and contains no Structural pattern, recursively through every constructor
field. Keep the predicate private and borrowed; do not classify by cloning.

The `exhaust_matrix`, warning construction, message, suggestion and clause span
stay as they are. A previous structural row is wholly opaque even when it is an
identical object shape; precise structural-to-structural subsumption is not
promised. An earlier `_` or unrestricted constructor field remains genuine
coverage, so the current structural row must still be queried and warned with
the exact `Diagnostic` payload. Structural-only continues to compile and can
still throw `match: no matching pattern`; open-fallback enforcement is held
outside this slice. `compile_pattern_node` continues its `typeof`/non-null/key
presence (`in`) checks and field extraction unchanged.

Use the existing real analysis path and `AnalyzedUnit::diagnostics()` to assert
behavior, filtering only unreachable warnings where unrelated diagnostics are
part of the witness. The acceptance proof must include top-level and nested
false-warning regressions, a structural-only acceptance/runtime control,
current structural warning payloads after `_` and unrestricted constructor
fields, a structural constraint in a later constructor field, and S23 guard,
duplicate and guard-only controls. Then replay the seven pinned native
programs, preserve only the expected warning deltas, run real Deno, and compare
complete generated JS against the fresh 7a5 target originals.

The Book remains Lykn source, uses its `lisp` fences and explicit local `consl`
import/setup link. The existing docs runner compiles source strings; its
expected-output path indirectly evaluates generated text, which cannot exercise
static module imports as a normal module. Therefore the fence gate establishes
its configured compile assertions, while exact imported examples need separate
native build/run proof using the actual `project.json` mapping and built local
package. Keep observed output in prose, do not hide real examples with skip or
fragment annotations, show the current checker limit and caller-chosen `_`
fallback, then render with configured mdBook preprocessors/renderers and have
the root inspect the served page. `make check` is the required source gate and
already includes documentation tests; retain exact counts, exits and warning
state.

Scope remains exactly `match_check.rs` and Book §5, with separate local commits
and required trailers. No shared analyzer/runtime algorithm, public API,
dependency, release integration, publication or hosted CI is authorized. CC
reports doer-attested results and a row-by-row proposed close; CDC owns
independent reproduction, ledger/verdict and retrospective. All five SU rows
must remain visible, with any arc bubble-up and unresolved open-fallback gate
assigned to their recorded owners.

## Intake reassessment before resuming

The existing predicate matches the private borrowed recursive shape and the
current-row query remains in place. It excludes an entire previous row only
from `prior_matrix`; `exhaust_matrix` and shared Maranget code are untouched.
The current tests do not yet meet the full iteration contract: exact retained
Warning payloads, structural-only preservation, and a prior structural
constraint in a later constructor field still need explicit controls. The loop
comment also needs to describe both admission conditions. These omissions are
handled as the next bounded source changes after this readback. No missing
required source or dependency blocks that work.

## Iteration 01 execution evidence

The intake chronology above is retained as observed. After the reassessment I
completed the exact Warning payload controls (including starts and ends of the
current structural rows after `_` and unrestricted constructor fields),
structural-only analyzer acceptance, nested later-field structural prior-row
coverage, and the S23 controls. A review requested correcting the nested test's
assertion text to name its sole later-field structural constraint; that wording
was corrected. `rustfmt +1.97.0 --edition 2024` was applied to the sole source
file. The final focused command passed 24/24 selected tests. Before that final
run, the historical 21/21 red/green and the expanded failed 22/24 test run
(including two mistaken span expectations and an unrelated unused-binding
warning) remain recorded observations; the tests were corrected and the final
24/24 result supersedes neither history nor the separate full gate.

The final source path was initially committed at
`6bf5a08343d4aa9517c796fbc320337ebb17ba65` on
`codex/p03-a01-s24-structural-usefulness`. The first `make check` attempt
passed build and Clippy but stopped at formatting: two expected-`SourceLoc`
literals needed rustfmt. After formatting, the next exact gate reached Rust
tests but failed because the sandbox denied the real localhost listener in
`generated_package_runtime_denies_ungranted_resources_and_accepts_scoped_grants`
(Rust result 261 passed, 1 failed). With normal host permissions, the exact
canonical gate passed: build and Clippy, Rust suites (including the CLI suite
at 262/262 and language suite at 1305/1305), JS/Lykn corpus (1730 passed, 0
failed, 76 steps), documentation tests (485 passed, 0 failed), and final
`All checks passed (build + lint + test)`. The first formatting attempt's log
was overwritten when `make-check.log` was reused for the subsequent sandboxed
retry; its exact rustfmt findings were captured in the tool output and fixed
before the retained failure/success logs. Logs are in source
`target/s24-logs/focused-iteration01-final.log`, `make-check.log`, and
`make-check-elevated.log`.

Seven pinned structural programs each passed native `lykn check` and
`lykn compile`; candidate JavaScript matched the fresh baseline output 7/7.
Real Deno 2.9.6 replay preserved the exact row mapping: structural-wildcard
`other`; structural-only expected runtime exit 1 (`match: no matching
pattern`); structural-matching `7`; structural-null `other`;
wildcard-before-structural `first`; nested-structural-prior `fallback`;
nested-structural-current `first`. The intentional structural-only unmatched
throw is separate from the six successful stdout values. The false warnings
disappeared only for the top-level and nested prior structural rows. The
wildcard-before-structural and nested-current genuine unreachable warnings
remain, as do the existing unrelated unused-Envelope warnings. Three guard
controls were replayed against baseline and candidate: fallback and duplicate
remain accepted with outputs `fallback` and `first`; guard-only retains the
same non-exhaustive diagnostic and suggestion. Candidate and frozen JS / guard
diagnostics compare byte-for-byte where applicable. Per-program logs and
comparisons are in source `target/s24-logs/`.

The Book §5 change is committed at
`56d29084e911f6e5f821d505c7be3f628ba8cd91` on
`codex/p03-a01-s24-structural-book`. It has four complete `lisp` fences, all
four passed the final fence run with zero skipped; the configured fence runner
generated compile-string assertions, so this establishes those assertions,
not imported-module runtime behavior. Separately, the real candidate `lykn`
built the local `consl` package and ran the exact imported Book examples:
matching logged `7`, missing-key and null logged `other`, the genuine warning
example reported `warning: unreachable match clause` and logged `first`, and
the nested example printed `[ "Ada", "Grace" ]`. The complete structural-only
example passed `check` and `compile`, then exited 1 at runtime with
`match: no matching pattern` for both missing-key and null.

Configured `mdbook build --dest-dir target/s24-book` initially failed because
the sandbox blocked fetching the repository's existing EPUB Creative Commons
badge. The same configured renderer build then passed with normal network
access; it produced EPUB and HTML. The configured `mdbook serve` preview is
running at `http://127.0.0.1:38124/part2/chapter10/5-structural.html` for the
root's in-app read. The browser review and independent CDC gate remain owned by
their assigned reviewers; this file records CC doer evidence, not an accepted
slice close.

## Iteration 02 readback and corrected provenance

Current assignment: `cc-prompt-iteration02.md` (refinement 02/5), evidence-only.
I read the complete current prompt, slice plan, ledger and this execution
record; re-read the initial prompt and iteration01; inspected the final Book
chapter and actual source/Book Git messages. No product files were modified or
rebuilt. The old source commit `6bf5a08343d4aa9517c796fbc320337ebb17ba65` and
old Book commit `56d29084e911f6e5f821d505c7be3f628ba8cd91` did have a blank line
between the two co-author trailers. My prior handoff's claim that those trailers
were contiguous was incorrect. CDC made the authorized metadata-only corrections;
the current source commit is `4725ad292fa201ba3919df007c2ee4cc6af0b1a4` and the
current Book commit is `6461a26dfd4dca82125de40a8637c9a8397e626d`. I inspected
each corrected raw commit message: the required two trailer lines are now
adjacent. In each repository the corrected commit retains the same parent and
tree as its predecessor (source parent `7a5db68775731931c081119860bc5557715a4cdc`,
tree `5fb43bbed3dfe48f2cb9f8b9d36a4baa4d4b0d0d`; Book parent
`26267637b77ca84429738314f0c92c231f564b3f`, tree
`0692fd7641c34c54d8dc30c08d477cecfd1d94f6`). Preserve both old hashes as
metadata-fix history; the successful software runs above were performed on
their identical product trees before correction and are not newly rerun claims.

The source and Book task worktrees were both clean at this readback. Root's
actual in-app read of the served final §5 page passed, including setup and
navigation links, substitution table, nested output, genuine Warning, inline
throw action and structural-only runtime limit. This is attributed to the root
agent observation, not designated human or edition-wide acceptance. I stopped
my own preview process (session 82522) on the root's instruction. At the time
this note was first written, CDC's fresh final `make check` at corrected source
commit `4725ad2…` was still in progress. CDC subsequently reported this exact
gate passed: Rust 2073 passed across 53 result reports (0 failed, ignored or
filtered), Deno 1730 passed in 76 steps, and docs 485 passed. CDC also reported
independent replay of the seven native structural controls and S23 guard
controls, nine accepted JS outputs byte-identical to the fresh 7a5 baseline,
seven Book native variants compiling, five positive and two expected-unmatched
runtimes, and four final compile-string fence assertions passing with zero
skipped. Root additionally reported `make test-build` on the exact Book
`6461a26…` passed format and locked Clippy plus 15 real EPUB protocol tests,
and that the exact rendered §5 page passed in-app review. These are attributed
reviewer observations, not CC reruns. CDC owns the final row verdict, ledger
and retrospective.
