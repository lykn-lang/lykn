# S03 CC evidence

Assigned OpenAI gpt-6-luna high CC, gpt-6.1-sol high CDC. Initial cc-prompt.md
at planning c1fa346c, refinement 0/5. Source input
97e959a45bef05baa45c78f06f752f09a44f8e8f and Book input
38061f2eae7391f39743f17a2e896d40acf919b3 were clean on the designated
codex/p12-a01-source and codex/p12-a01-book branches. Inspected both full
worktree lists and status. Planning had unrelated Project09 ownership; no
planning index operations were performed.

## Intake and sequencing

Read prompt, slice-plan, ledger, arc-plan, both AGENTS, project-plan authority,
Book delivery and exit sections, and S02 CDC verification and retrospective.
Read installed collaboration-framework, work-verification, testing,
rust-guidelines, javascript-deno-guidelines SKILL.md and source
skills/lykn/SKILL.md. The initial combined skill read truncated; subsequent
individual reads recovered collaboration-framework and Rust/JS skills and Lykn
1–911. Work-verification/testing were read separately. Engineering methodology
85–105 and 330–554, intake guide 07 329–406, verification guides 01/02,
testing guides 01/03 and closing-slices guide 04 were requested. The combined
guide output also truncated, and some omitted portions were not recovered.
The full mandatory pre-edit reading and written readback were not completed
before edits. Core prompt and compiler owners were inspected before edits.
This is a process limitation for CDC to assess. Do not infer pre-edit completeness
from the later reads.

Source inspection covered analysis/mod.rs track_scope and recursive walker,
scope.rs full including tests, codegen/names.rs emit_atom/member chain,
ast/sexpr.rs atom_parts/as_form_head, classifier dispatch/classify paths and
kernel escape, emitter forms.rs FunctionCall/nested js dispatch and
emit_js_interop, CLI compile.rs prepare/check/compile and main.rs cmd_check,
public lang/mod.js and browser/compiler.js exports. Source baseline is the
assigned source commit above. Book three complete lessons and Makefile/book.toml
were inspected in context. Source Makefile fresh-artifacts/check/test/docs,
publishing/citation targets and project.json, M6 and embedded materialization
were consulted. Existing colon/get/some-threading, abrupt/tail-try and native
validation tests were consulted. Source guidance included philosophy principles
and contributor implications, guide09 naming/anti-patterns and guide16 testing.
The required Rust/JS guide item ranges were located, with some full section
reads incomplete. Review the source references if this affects acceptance.

Query coverage included all track_references_in_expr callers in analysis,
member/colon/namespace/get handling in analysis, scope, names, sexpr,
classifier and emitter, warning consumers across native source/tests and
receiver tests across analysis, CLI tests and test/forms and test/surface.
The broad owner query is retained in ignored target/p12-a01/s03/owner-query.txt
(445 lines). It includes historical/test hits, not all production behavior.
The initial combined query output truncated; the owner-query file was read
1–300 and 301–445 requested, with truncation in the latter. No change to
public JS, embedded mirrors, resolver, readers, configuration, or raw binding
grammar was required. No wider Project07 audit was undertaken.

## Contract readback

Codegen names.rs emit_member_chain reads the first segment and treats the rest
as properties. analysis/mod.rs now projects that receiver into the existing
ScopeTracker reference lookup, which walks inward first. A separately declared
name matching a property remains unused. Existing Func and Let scope handling
retains the outer-unused and shadowing diagnostics. as_form_head distinguishes
resolved calls from syntax. The five js interop rewrites and kernel escape heads
are syntax in head position, whereas unknown js methods and value-position
members read the receiver. Top-level KernelPassthrough gets only standalone
atoms and get operand reads, avoiding an invented binding grammar. Computed
variable keys are reads and keyword/string keys are data. compile_source_inner
prints warnings, check_strict discards successful-unit warnings. Public
lykn/compileLykn expose compilation and expansion, with no native unused
analyzer. Runtime parity is exercised on their real routes. Three mapped Book
pages, real CLI examples and formats, full source gate and citation are required.
CC owns the paired task commits; CDC owns independent acceptance and delivery.

## Observations and commands

Baseline make fresh-artifacts passed. Exact retained member-reference.lykn
compiled exit 0 with unused person at 1:1; generated program printed Ada.
check returned ok for two expressions. After fix exact same source compiled
exit 0 without stderr and printed Ada, check ok. Native stdout/file and
kernel-JSON stdout/file routes also exercised positive and genuine-unused
property controls. check with a genuine unused binding reports ok without that
warning.

cargo test -p lykn-lang --lib member_reference passed 2/2. Initial attempt at
the added let shadow test failed on incorrect binding-list syntax, corrected
to the supported flat pair. Candidate fresh-artifacts was rebuilt again after
formatting; a preceding focused run correctly refused a stale binary. The
focused Lykn member suite passed 3/3 after correcting a method-call expression
in the test. It covers native checked/stripped, public, browser expansion,
serialized public kernel and cold materialized compiler execution, exact values
and receiver/key/method effects. The native analysis test checks diagnostic
names, positions and counts with sorted output.

Full make check initially failed at syntax lint with OS EPERM spawning embedded
macro subprocess in the sandbox. Tool-approved native access rerun passed.
Log check-1.log and check-2.log retain both. Passed Rust library 1343,
Lykn corpus 1764 and 94 steps, docs 486. Includes M6 cold materialization,
CLI validation parity, anonymous-body, S01 abrupt, S02 guard and consumed
negative controls. Focused lykn test abrupt-tail, tail-try and member-reference
passed 16/16 in focused.log. make test-publishing passed in publishing.log.
Committed make check-cited-paths passed 64 documents and 601 historical
citations in cited-postcommit.log. No Python, npm/Node or Elixir executable ran.

A reduced top-level if witness remains at
target/p12-a01/s03/top-if-witness.lykn. The S02 release binary warned unused
person and display-name; S03 warned only display-name. Both outputs executed
exit 0. Before/after stderr and generated JS are adjacent. The pre-existing
top-level if passthrough omits its body references. The original draft Book
example exposed it, and final examples print their values directly. This
wider structural traversal remains with D-2609-UNUS/Project07. No general
warning cleanliness is claimed.

Book changed-path selectors with --fence lisp passed 12/12, 0 skipped in
fences-final.log. The first native Book control run exposed the top-level-if
warning above. Final three exact blocks were extracted by the Lykn
target/p12-a01/s03/book-controls.lykn runner, compiled and executed checked and
stripped, six runs. CLI example produced the genuine unused warning, printed
Ada, and check succeeded without warning. The runner used explicit scoped
read/write/run grants. Its own compilation warned about bindings used inside
top-level forms, consistent with the observed structural gap.
Normal make build-mdbook PUBLISH_CONTENT=target/p12-a01/s03/book passed with
tool-approved renderer image access. mdBook/epub 0.5.4, Mermaid 0.17.1;
Mermaid warned it was built against mdBook 0.5.0. make test-build passed
format, Clippy and 15 tests. Inspected changed HTML and EPUB passages, surrounding
prose, HTML previous/next links and existing destinations, EPUB nav entries.
No visual browser screenshot or human edition acceptance was performed.
Book logs and render outputs are under target/p12-a01/s03/.

Source commit 5228bb2ce2de92c6d78ca829001e4079d32c1c13, Book commit
c5f123d4a2e793409d74f47735225c942ca82701, both clean. Both explicit-path
commits carry the required contiguous trailers. No ref, integration, push,
publication or release action was performed by CC.

## Post-commit review and chronology

The prompt, plan, ledger and compiler-owner inspection preceded implementation.
The mandatory full skill and guide intake was incomplete at that point.
The written contract readback above was produced after implementation and
commits. Subsequent individual reads recovered the Rust AP02/05/06/09/12/18
and summary, JS testing and error ID01–04, and source testing ID01–04/12–14.
The source philosophy principles and contributor implications, naming,
member syntax, shadowing and interop guidance were revisited. Some earlier
combined reads truncated. These later reads cannot establish a compliant
pre-edit intake. All execution gates preceded this final review.

I reviewed the committed source diff, runtime fixture and test harness, all
three Book diffs and their surrounding lessons after those reads. The private
projection borrows the first segment and retains its span through the existing
scope lookup. The call-head adapter follows resolution and preserves unknown
member calls. The tests distinguish property names, nearest bindings and
syntax heads. Rust guidance favors borrowed inputs, private helpers and
allocation only where ownership requires it. The production change adds no
unchecked unwrap; the existing atom invariant remains. Test guidance calls for
awaited operations, scoped permissions and discriminating expected results.
The harness awaits process results and checks the ordered effects through the
maintained routes. The Book uses surface examples, preserves host examples
and describes the actual compile/check warning distinction. No further code
or prose correction was identified within S03. No new syntax or public API
requires a source-guide change. This review did not rerun gates.

CDC independently established the retained top-level-if baseline and recorded
the receiving owner as P07 Arc03 UNUS-IF-01/A3-04 in planning 8ba977f9.
The original draft exposed this gap before the final Book examples were
chosen. Preserve the exact witness and before/after outputs. No wider fix was
made. The intake sequencing defect remains open for fresh read-first execution
under CDC's next assignment.

## Iteration01 phase1 — fresh pre-edit intake and contract readback

Assignment cc-prompt-iteration01.md at planning416c500d; current planning
7e5ce76e includes the parent synopsis. Assigned OpenAI gpt-6-luna high CC,
fork-none, gpt-6.1-sol high CDC, no substitution. Refinement1/5. Original
5228bb2c/c5f123d4 remains unaccepted, with its original incomplete pre-edit
chronology and both report locations preserved. No old candidate patch read.

Coverage at source 97e959a45bef05baa45c78f06f752f09a44f8e8f and Book
38061f2eae7391f39743f17a2e896d40acf919b3. All ranges below are inclusive.
The initial combined plan read truncated; I recovered the full slice plan,
ledger, evidence, both reports and witness in a separate read. The combined
guide read elided part of guide07; I recovered 385–406 separately. An embedded
source read elided its opening; I recovered 1–20 separately.

- Full cc-prompt-iteration01.md 1–158 and cc-prompt.md 1–189, slice-plan.md
  1–175, ledger.md 1–17, artifacts/cc-evidence.md original 1–164,
  closing-report.md 1–54, artifacts/closing-report.md 1–56 and committed
  artifacts/top-level-if-reference.lykn 1–4. Both task AGENTS.md in full.
  Parent arc-plan.md and project-plan.md 13–136, 250–313, S02
  cdc-verification.md and cdc-retrospective.md in full. P07 Arc03 ledger
  UNUS-IF-01 row including exact witness and re-entry trigger.
- Full installed collaboration-framework, work-verification, testing,
  rust-guidelines, javascript-deno-guidelines, engineering-methods and
  project-management SKILL.md, and source skills/lykn/SKILL.md 1–911.
  Engineering methodology 85–105 and 330–585, prompt guide07 305–406,
  work-verification guides01/02 full, testing guides01/03 full,
  project-management guide04 full. Rust guide11 AP02/05/06/09/12/18
  (33–59, 113–186, 247–281, 341–386, 568–613) and summary 2073–2165.
  JS/Deno testing guide12-02 1–154 and error guide03 1–131 cover ID01–04.
  Source docs/philosophy.md 12–88, 159–197, guide09 naming/member
  conventions ID11/12/38/40/47, guide16 ID01–04 and 12–14 (17–165,
  400–477). These support source-first CLI examples, borrowed private
  projections, explicit negative tests, scoped permissions and awaited routes.
- Source crates/lykn-lang/src/analysis/mod.rs analyze 179–254, track_scope
  367–638, class-member scope 797–821 and walker 824–847, relevant existing
  tests 855–1065, 1320–1490, 1530–1560; analysis/scope.rs full including
  all tests. codegen/names.rs 404–444, ast/sexpr.rs 395–450,
  classifier/forms.rs 44–79, 955–1038 and strict dispatch context,
  classifier/mod.rs 68–145, classifier/dispatch.rs kernel dispatch.
  emitter/forms.rs FunctionCall 582–620, nested dispatch 710–755,
  member/get call planning 1801–1857, 2011–2058, js interop 3202–3278
  and cell/get normalization 3645–3676. Conditional resolver.rs
  1–80, 347–469, 784–910 read to establish name tags and lexical
  sequence/let ownership. No resolver or binding grammar rewrite is planned.
- CLI compile.rs 109–270 and main.rs cmd_check 577–620; public
  packages/lang/mod.js and packages/browser/compiler.js full, including
  browser imports of expander.js as distinct from the browser expander
  used by the runtime harness. Source test/forms/colon-syntax_test.lykn,
  get_test.lykn, tail-try_test.lykn, abrupt-tail_test.lykn,
  test/surface/some-threading_test.lykn and all four
  test/fixtures/tail-try-contract/{abrupt,guard-roles,macros,runtime}.lykn
  read in full. Retained backlog member-reference.lykn read in full.
  CLI tests/compile_validation_parity.rs full 1–236 and
  macro_dependencies.rs M6 1000–1318 with helpers 1–145; native
  expander/embedded.rs materialization/cache and expander/deno.rs 47–105.
- Source Makefile 199–291, 295–319, 344–375, 379–413 and publishing
  464–479, 529–561, project.json full 1–21. Book
  src/part3/chapter12/{1-colon-syntax,2-get}.md full,
  src/part6/chapter30/4-lykn-cli.md 1–574 in two contiguous reads,
  Makefile and book.toml full. Preserve host examples and the long
  plugin lesson in context.

Queries were inspected separately from text reads. `rg -n
'track_references_in_expr' crates/lykn-lang/src --glob '*.rs'` returned
only mod.rs, all call sites from 374 through recursive 841, including
class-member contexts. I inspected their enclosing track_scope and class
arms. `rg -n 'js:|kernel:|"get"|member_call|member_chain|as_form_head|split_once\(.*:'
crates/lykn-lang/src/emitter/forms.rs crates/lykn-lang/src/classifier/forms.rs
crates/lykn-lang/src/codegen/names.rs` returned dispatch, normalization,
planning and tests. Production dispatch is distinguished from tests and
unrelated generated temporary get expressions. The member/get/namespace
query in analysis/mod.rs, scope.rs, names.rs, sexpr.rs and classifier/dispatch.rs
showed no dedicated receiver projection. The source/test receiver search
covered those analysis owners, the three named receiver test files and
compile_validation_parity.rs; existing tests prove emission shapes and
ordinary unused/shadow behavior, not the retained false warning.
The workspace Rust query for diagnostics(), collect_diagnostics(), unused
binding and shadow warnings identified CLI compile.rs 220/257, check_strict
and dist.rs 1531 as consumers, plus analysis/tests. Dist filters errors on
its analysis failure path. No embedded mirrors or unrelated historical
tests were treated as current native implementation owners. Queries exited
0. The initial filename discovery glob for some-threading in test/forms
failed because the file lives in test/surface; the correct file was read.
No source/Book build or edit was performed.

### Independent contract readback

In codegen/names.rs:404–444, an atom is emitted as a receiver followed by
property segments. analysis/mod.rs:828–847 currently passes the whole atom
to scope.reference, so the retained person:name read cannot mark person.
Project the first segment only at real read positions. scope.rs:81–133
already detects shadowing and searches innermost-first. Preserve the
introduce/exit/collect rules for exported, underscore and constructor
bindings, spans and warning counts. A binding named name stays unused
when only person:name is read. Typed function parameters and sequential
Let bindings in mod.rs:390–435 must mark the nearest binding and leave an
outer shadowed person unused.

sexpr.rs:420–439 and resolver.rs:373–418 distinguish unresolved form
heads from bound names. Emitter forms.rs:593–604, 723–735 and 3218–3274
rewrite the five js: syntax heads and kernel: escapes. A value-position
js:field or an unknown js:method fallback can still read js. Preserve
ordinary calls for bound heads. Use a shared private head decision for
top-level FunctionCall and recursive lists, retaining operand reads such
as the receiver in js:bind. Do not mark namespace spellings as variables
for actual syntax heads. The standalone KernelPassthrough arm in
analysis/mod.rs:635 currently skips tracking. Add only the bounded
standalone member/get read handling, including computed variable keys
and normalized kernel:get where applicable. Keywords and strings are data.
Threading steps already pass through the expression walker at 584–595.
No second binding grammar or general traversal of kernel structural slots.
The retained top-level-if-reference witness has an S03-owned receiver read
in a binding initializer and a separate plain display-name read only in
an untracked top-level if. P07 Arc03 UNUS-IF-01/A3-04 owns that remaining
structural gap with its recorded re-entry trigger.

compile.rs:120–151 prepares and analyzes the resolved unit. At 208–239
compile prints warning diagnostics on stderr before either JS or kernel
JSON output. check_strict:109–118 discards the successful unit and
main.rs:577–613 reports ok. Exercise actual stdout/file/JSON routes and
genuine unused controls, including check's successful silence about
unused warnings. Public lang/mod.js and browser/compiler.js expose
compilation/expansion without this native analyzer. The runtime harness
uses browser expander plus compile and serialized expanded kernel.
Exercise exact values and ordered effects, checked/stripped native and
public/browser/JSON/cold materialized routes. M6 macro_dependencies.rs
1000–1318 checks canonical/embedded/materialized bytes and executes
cached-only public tests from a cold XDG cache. No public analyzer or
generated JS edits are justified.

The three Book pages must teach the receiver and computed-key distinction
with complete examples and a genuine unused compile warning. Preserve the
long CLI plugin lesson, existing host examples, and actual check behavior.
Candidate-local repeated --docs selectors with --fence lisp need nonzero
counts, native checked/stripped and diagnostic commands, normal HTML/EPUB,
test-build and rendered-context/navigation inspection. Retain Mermaid
version warning and distinguish file review from visual browser review.
Source gates require fresh-artifacts, focused discriminating tests, full
make check (including docs and package/delivery/M6), and committed
check-cited-paths. Preserve S01/S02 effects, true consumed-if rejection
and tail/anonymous controls. CC owns local paired commits with explicit
paths and both trailers. CDC owns planning, independent review and all
integration/remote actions. No external action, new dependency, reader,
stager, broad research population, or Arc02 is assigned. All authored
helper/validator/orchestration logic must be Lykn, with no Python,
npm/Node executable or Elixir. Generated output stays ignored.

### Phase1 checkpoint

Rechecked worktree lists, branches, HEADs and clean indexes/worktrees.
Source /private/tmp/lykn-p12-a01-source on
codex/p12-a01-s03-readfirst-source at
97e959a45bef05baa45c78f06f752f09a44f8e8f.
Book /private/tmp/lykn-p12-a01-book on
codex/p12-a01-s03-readfirst-book at
38061f2eae7391f39743f17a2e896d40acf919b3.
No implementation edits, builds, Git mutations or Book changes occurred.
No required read remains identified. Conditional resolver/classifier and
embedded materialization owners were read for the anticipated boundaries.
Further dependent conditional reads will precede their use. CDC checkpoint
review and explicit phase2 release are pending. CC stops here.

## Iteration01 phase2 implementation and verification

CDC released phase2 after the committed clean-S02 intake checkpoint beb919e0.
I freshly ran `make fresh-artifacts` from source 97e959a4 before any source or
Book edit. The original retained member-reference compiled with exit 0,
warning `1:1: unused binding 'person'`, and ran as `Ada`. `check` reported OK
on stderr with exit 0. `baseline-fresh.log`, `baseline-compile.stderr`,
`baseline-check.stderr`, `baseline-runtime.stdout` and `baseline.js` preserve
this observation in the source's ignored target/p12-a01/s03/reexecution01/.

I independently implemented the private read projection in analysis/mod.rs.
It uses ScopeTracker.reference for the first member segment, keeps plain
names and spans, and separates unresolved syntax heads with as_form_head.
The shared head adapter handles js:call/bind/eval/eq/typeof and kernel escapes.
The js:bind non-atom fallback retains the ordinary js receiver, matching
emit_js_interop. Standalone atoms and get operands are bounded to the actual
read positions. No general kernel binding walker or runtime emitter changed.
The source tests cover property-name negatives, computed keys, standalone
and kernel get, optional threading, typed and sequential Let shadow spans,
namespace syntax, actual js values/methods and the js:bind fallback. Native
CLI coverage checks JS and kernel JSON stdout/file diagnostics and check's
successful stderr OK without unused warnings. Runtime fixture verifies exact
values, receiver/key/method trace order and array method receiver behavior.
The Lykn harness exercises native checked/stripped, public, browser,
serialized JSON and cold materialized compiler routes. The public compiler
has no native unused analyzer, so the public routes verify runtime behavior.

The retained original now compiles without stderr and prints `Ada`.
The preserved top-level-if-reference witness now warns only about
`display-name` at 2:1 and exits 0 at runtime. This is the existing raw
structural-if gap assigned to P07 Arc03 UNUS-IF-01/A3-04. Its recorded
re-entry trigger remains with CDC. The original Book draft and failure stay
preserved. No broader structural repair or example substitution was used to
hide the residual.

Focused `cargo test -p lykn-lang --lib analysis::tests::member_` passed 2/2,
and the interop test passed 1/1. `cargo test -p lykn-cli --test
compile_validation_parity member_diagnostics -- --nocapture` passed 1/1 with
four compile routes. Initial focused failures exposed an invalid Let fixture
and an incorrect expectation that check prints on stdout. Both test inputs or
assertions were corrected. An early runtime fixture used lexical `this` in
an emitted arrow function and failed; the final fixture uses an ordinary
receiver read and a built-in array method to test receiver identity. These
failures and outputs remain in the ignored logs where captured. No compiler
runtime emitter changes were made.

`make check` initially failed formatting, then the sandbox denied a compiler
subprocess with EPERM. An approved native rerun exposed the repository's
mtime guard on stale release/debug executable copies after test-file edits.
Scoped Cargo clean/rebuild of lykn release and lykn-cli debug restored actual
fresh executable lineage. After tightening exact Let spans and kernel:get
coverage, I ran cargo fmt, rebuilt debug with `cargo build -p lykn-cli --bin
lykn`, then `make fresh-artifacts`. Final `make check` passed with 1,344
language-library tests, 1,763 corpus tests (94 steps), 486 docs and the M6 cold
embedded test. It includes the S01 abrupt, S02 guard, anonymous/tailtry and
consumed-negative controls. `make test-publishing` passed against the final
candidate. After the source commit, `make check-cited-paths` passed on 64
documents with 601 historical citations. See make-check-last.log,
test-publishing-last.log, fresh-final.log and cited-committed.log.

The three Book lessons teach receiver versus property, variable versus data
keys, and genuine compile warnings versus successful check. Candidate `lykn
test --docs` with all three paths and `--fence lisp` selected 12 blocks across
3 files, 0 skipped, 12 passed. Native checked/stripped example runs produced
Ada twice for colon, Ada on each of three lines twice for get, and ready twice
for CLI. Compile warned about name and unused respectively, and check
reported OK without the unused warning. Normal `make build-mdbook
PUBLISH_CONTENT=target/p12-a01/s03/book` and `make test-build` passed, with
15 Book tool tests. Mermaid reported its build against mdBook 0.5.0 while
running 0.5.4. I inspected the changed HTML and EPUB passages and navigation
links/entries as rendered files. No browser screenshot or visual inspection
was performed. Book logs and example outputs are under its ignored
`target/p12-a01/s03/reexecution01/`.

I used the original prompt, phase1 owners and retained evidence as inputs.
I did not inspect or replay the old candidate patch. Original source 5228bb2c
and Book c5f123d4 remain protected on their old branches. Source commit
c1b83f6447b218b747432f16ab1e0fb44c5e91d0 is on
codex/p12-a01-s03-readfirst-source. Book commit
2946fd4ac003a2f606b7e668103b4541c0d131fa is on
codex/p12-a01-s03-readfirst-book. Both have the required contiguous trailers.
The first Book Git index attempt was denied by the sandbox, then the explicit
local commit succeeded with tool approval for its shared Git metadata.
No integration, push, publication, tag or release was performed.

## Iteration02 intake before Book edit

I read cc-prompt-iteration02.md, the current slice-plan and ledger, and
cc-prompt-iteration01.md. I read both complete chapter12 lessons and all 592
lines of chapter30/4-lykn-cli.md in contiguous ranges 1–100, 101–200,
201–300, 301–400, 401–500 and 501–592. No range was truncated. The
chapter12 sentence currently treats all later names as direct properties of
the first receiver. In person:profile:name, person is the receiver binding,
profile is selected from person, and name is selected from the resulting
profile. I will revise that sentence only, preserving the complete example,
other fences and the CLI lesson. The required source evidence remains the
unchanged c1b83f64 pair's prior tests and CDC's independent source gate.

Read-only status checks found source c1b83f6447b218b747432f16ab1e0fb44c5e91d0
on codex/p12-a01-s03-readfirst-source clean, and Book
2946fd4ac003a2f606b7e668103b4541c0d131fa on
codex/p12-a01-s03-readfirst-book clean. Only the Book is assigned for edits.
The phase1 checkpoint beb919e0 remains valid for iteration01 only. The
original late intake and the iteration01 output overwrite remain historical
exceptions. No initial rendered byte preservation or waiver is claimed.

## Iteration02 Book-only correction and verification

After the recorded intake, I corrected the chapter12 colon explanation only.
Each later name selects a property of the preceding value. The complete
example and all fences remain unchanged. The source remained CDC-owned at
c1b83f6447b218b747432f16ab1e0fb44c5e91d0. I performed no source write,
build, index or ref operation during this pass.

Book commit 5359e91c8ff0d4e85af7b4a315ff7eb8a3eb4c68 is on
codex/p12-a01-s03-readfirst-book. Its explicit-path commit has both required
contiguous trailers. The Book tree and index are clean.

From the new Book target/p12-a01/s03/reexecution02 directory, candidate-local
`lykn test` with three repeated absolute changed-path `--docs` selectors and
`--fence lisp` generated three files, selected 12 blocks, skipped 0 and passed
12. Native compile checked/stripped and Deno execution passed for all three
complete examples. Colon printed Ada with unused name at 2:1, get printed Ada
three times without warnings, and the CLI example printed ready with unused
at 1:1. Native check reported OK on stderr without the unused warning.

`make build-mdbook PUBLISH_CONTENT=target/p12-a01/s03/reexecution02/book`
passed using the required local renderers. `make test-build
BOOK_TOOL_TARGET_DIR=target/p12-a01/s03/reexecution02/book-tools` passed with
15 tool tests. Mermaid warned that it was built against mdBook 0.5.0 and
called by 0.5.4. I inspected the new HTML and EPUB passage and navigation,
including the next get lesson, and checked the other two rendered passages.
This was rendered-file inspection without a browser screenshot. Logs and
outputs are under the Book's ignored target/p12-a01/s03/reexecution02/.

### Historical retention exception

Iteration01 ran `make build-mdbook PUBLISH_CONTENT=target/p12-a01/s03/book`.
That reused the initial rejected attempt's target/p12-a01/s03/book/html and
book/epub output directories and overwrote the original rendered HTML/EPUB.
I did not preserve a separate copy. The current files at those paths are
iteration01 regenerated outputs, not the initial rendered bytes. The initial
render.log, render-final.log, fence logs, test-build.log, book-controls files,
source/Book refs, reports and witness remain. The original rendered byte
identity and exact initial rendered passages cannot be established from those
current files. Source-level reconstruction would not establish preservation.
Iteration02 uses its new destination and preserves the existing outputs.
S03-08 remains held for independent assessment and Operator disposition of
this concrete exception. No waiver or retroactive compliance is claimed.

## Iteration03 intake before Book edit

I read the current assignment, plan, ledger, prior iteration prompts and the
new independent finding recorded in cdc-verification.md and slice-plan.md.
I read the complete classifier and three-phases lessons, both chapter12
lessons and all 592 lines of the CLI lesson in contiguous 100-line ranges.
Read-only checks found Book 5359e91c and source c1b83f64 clean at the
assigned branches. The source remains reviewer-owned.

The immutable source analysis/mod.rs:523–535 retains raw kernel structure
and tracks standalone atom and get operand reads. Classifier forms.rs:240–248
and 441 onward validates supported expression roles, including consumed
no-else conditionals. The classifier lesson's blanket "without analysis"
therefore overstates the passthrough. I will qualify that paragraph to describe
retention for later handling/emission and supported native validation/read
analysis. The surrounding three-phases lesson already distinguishes analysis
and emission. No general kernel walker or public warning analyzer is implied.
The earlier read-first checkpoint remains valid for iteration01 and the
historical render overwrite remains unresolved.

## Iteration03 Book qualification and verification

I changed only the paragraph in src/part7/chapter33/2-classifier.md. It now
explains that KernelPassthrough retains raw structure for later handling and
emission while native validation checks supported expression roles and
analysis tracks supported reads such as standalone members and get operands.
No general kernel walker or public warning analyzer is promised. The complete
three S03 lessons and surrounding three-phases lesson remain unchanged.

From the isolated Book target/p12-a01/s03/reexecution03 directory, the
candidate-local `lykn test` used four repeated changed-path `--docs` selectors
and `--fence lisp`. It generated 4 files and selected 14 blocks, skipped 0,
and passed 14. Native checked and stripped classifier examples compiled and
ran with exit 0, each reporting the deliberately unused result at 7:1. The
exact compile-fail example exited 1 with `if in expression position requires
an else branch` at 2:20. No rejected JS or declarations were written.
The prior three-page native examples and warning/check proof remain valid at
the unchanged source c1b; no source rebuild was performed in this pass.

`make build-mdbook PUBLISH_CONTENT=target/p12-a01/s03/reexecution03/book`
passed. `make test-build BOOK_TOOL_TARGET_DIR=target/p12-a01/s03/reexecution03/book-tools`
passed formatting, Clippy and 15 tool tests. Mermaid retained the warning that
it was built against mdBook 0.5.0 and called by 0.5.4. I inspected the new
classifier HTML/EPUB passage, surrounding text, previous/next destinations
and EPUB navigation, and the three other changed HTML passages. This was
rendered-file inspection without a browser screenshot. All new outputs are
under the Book's ignored reexecution03 directory.

Book 8fa1a55dc674a17c0eeb6069ce3cb2b8faed0199 on
codex/p12-a01-s03-readfirst-book is clean with both required trailers.
Source c1b83f6447b218b747432f16ab1e0fb44c5e91d0 remains reviewer-owned and
unchanged. The historical initial HTML/EPUB overwrite remains unresolved.
