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
