# CC initial assignment — Project12 Arc01 S03 member references

Issued after S02's complete10/10 close, final planning receipt504a9f93 pushed
and read back. Execute this exact assignment. You are the Operator-selected
OpenAI gpt-6-luna high CC; CDC is gpt-6.1-sol high. No substitutions. Current
assignment is this slice's cc-prompt.md; refinement0/5. Required-full sibling
slice-plan.md and ledger.md contain the exact bounded contract and ten gates.

## Authority, homes and ownership

Duncan authorized whole Arc01 uninterrupted Autonomous execution, all three
slices and corrections/independent review/local commits/closure/retrospectives,
with mandatory paired Book updates. Your implementation assignment is S03
only. Stop before Arc02. CDC designs/reviews and owns integration; root is
transport. Do not open additional work, contact external services/people, or
perform ref/rebase/merge/push/publication/release yourself.

Source /private/tmp/lykn-p12-a01-source, codex/p12-a01-source, input
97e959a45bef05baa45c78f06f752f09a44f8e8f. Book
/private/tmp/lykn-p12-a01-book, codex/p12-a01-book, input
38061f2eae7391f39743f17a2e896d40acf919b3. Revalidate clean branches/HEADs,
worktree lists and ownership. At dispatch you exclusively own mutation/index/
build outputs of these two trees until explicit return; serialize generation
and recursive checks. Release homes, Book main and all other worktrees are
protected. CDC owns planning branch at
/Users/oubiwann/lab/lykn/lang/.worktrees/planning, project
project12-language-workflow-hardening. You may write only this slice's
artifacts/cc-evidence.md and eventual closing-report.md there, leave uncommitted;
CDC owns ledger status. Preserve unrelated Project09 files and staged changes.

Operator amended slice delivery: CDC fetches live lang main/release/0.6.x/
planning and Book main; preserves histories before necessary rebase and fresh
verification; FF-only integrates **lang release/0.6.x** and Book main, normally
pushes and checks actual source CI/Book public Pages + rolling latest EPUB;
then planning reconciliation/normal push/readback. Lang main is not the target.
No force, merge commits, language package publication/release or tag. You
attest local rows01–08 and truthfully leave09/10 pending CDC; no gate is waived.

Authored helper/script/validator/JSON/evidence-processing/orchestration/command-
construction logic MUST be Lykn. No Python execution is permitted; no temporary
parity exception exists. No npm/Node executable or Elixir. Contributor compiler
Rust/JS, Cargo/Deno/Make and direct native lifecycle commands are allowed.
Generated output stays ignored target/. No generated JS/maps edits, automatic
snapshots, force/allow-dirty/no-verify/unsafe/skip-checks, configuration repairs
or implicit Deno permission grants. Exact embedded mirrors change only if their
maintained public source changes.

## Required reading and intake

Before dependent edits, read required text fully into your own context. Recover
truncation with bounded contiguous reads. Record actual revisions/ranges,
queries/hit coverage/exclusions, conditional dependencies and any gaps in
artifacts/cc-evidence.md. Then write a concise source-cited contract readback:
actual receiver versus property/form-head roles, nearest lexical scope and
genuine negatives, native warning/public runtime distinction, paired Book and
gates/ownership. A filename checklist is insufficient. Resolve missing binding
material with CDC; ordinary contract-preserving choices need no new approval.

Resolve installed skills through the current catalog; do not recreate paths.

| Order | Required extent and purpose |
| --- | --- |
| 1 full | This prompt, sibling plan/ledger, both task AGENTS, parent arc-plan: contract/authority/ownership |
| 2 section | Project plan current integration amendment, active Arc01 authority, Book delivery and verification/exit; S02 CDC verification/retrospective full: exact input acceptance and reuse lesson |
| 3 full | collaboration-framework, work-verification, testing, rust-guidelines, javascript-deno-guidelines SKILL.md; source skills/lykn/SKILL.md |
| 4 section/full | Engineering methodology Roles/Shared Invariants and complete Autonomous Mode; guide07 required-reading/intake; work-verification guides01/02 full; testing guides01/03 full; project-management guide04 before return |
| 5 section | Rust guide11 AP02/05/06/09/12/18 + summary; JS/Deno testing guide12-02 ID01–04 and error guide03 ID01–04; source philosophy principles/contributor implications, source guide09 naming/member conventions and guide16 ID01–04/12–14 |
| 6 complete symbols | analysis/mod.rs analyze/Analyze::track_scope/track_references_in_expr and all caller contexts; scope.rs ScopeTracker introduce/reference/exit/collect and tests; codegen/names.rs emit_atom/emit_member_chain; sexpr.rs atom_parts/as_form_head/name resolution; classifier dispatch/classify_expr paths for FunctionCall/KernelPassthrough |
| 7 complete symbols | Emitter FunctionCall/nested js namespace dispatch, emit_js_interop and get normalization; native compile.rs prepare_source/check_strict/compile_source_inner, main.rs cmd_check/compile path; public packages/lang/mod.js lykn and packages/browser/compiler.js compileLykn; actual expander-browser export used by runtime harness |
| 8 full/query | Retained backlog/full-stack-2026-12-16/repros/compiler/member-reference.lykn; colon-syntax_test.lykn/get_test.lykn/some-threading_test.lykn, existing analysis/scope tests relevant to unused/shadowing, compile_validation_parity.rs and abrupt-tail runtime harness/fixtures. Query every reference-walker caller, all native member/namespace handling in owners, actual warning consumers and existing receiver tests; inspect full results, record scope/exclusions |
| 9 full | Book src/part3/chapter12/1-colon-syntax.md, 2-get.md, src/part6/chapter30/4-lykn-cli.md (including surrounding long lesson); Book Makefile/book.toml |
| 10 section/full | Source Makefile fresh-artifacts/check/test/docs/citation/publishing targets, project.json full; macro_dependencies.rs M6 cold embedded test and embedded materialization/cache symbols |
| conditional | Needed binding dependencies before use; canonical resolver/classifier lexical adapters if a necessary boundary is encountered. Wider P07 research is reference-only, not a mandate to audit or rewrite it. |

## Source-grounded implementation and observable contract

1. Reproduce the exact original native warning and Ada output. CDC already
   replayed it at S01d168: compile exit0 warns unused person at1:1, program
   prints Ada; check says ok. Record current baseline, do not suppress it by
   exporting/renaming/prefixing person. Keep this minimal subject unchanged.
2. Native analysis/mod.rs currently feeds the entire atom person:name to exact
   ScopeTracker::reference. Codegen names.rs splits the first receiver segment
   from properties. Add a small private reference projection at actual read
   boundaries: mark only the receiver through existing nearest-scope lookup.
   Preserve plain exact references, exported/underscore/constructor behavior,
   warnings and source spans. Never mark property segments as variable uses.
   Do not change runtime emitter output or globally split ScopeTracker names.
3. Distinguish heads from values using existing resolution-aware as_form_head.
   Native emit_js_interop owns js:call/bind/eval/eq/typeof syntactic rewrites;
   they must not mark a binding named js used merely by their namespace. An
   unknown js:method passes through as an actual member call, and value-position
   js:field is an ordinary read. kernel: escape heads are syntax too. Use one
   small shared private head adapter at top-level FunctionCall and recursive
   list traversal rather than duplicate predicates; extracting an existing
   private compiler discriminant is acceptable if clearer. Do not blanket
   ignore every js:/kernel: atom. Bound heads retain ordinary call behavior.
4. KernelPassthrough currently skips references entirely. Where required for
   standalone member atoms and standalone computed get, add the bounded actual
   read/operand projection; do not recursively treat every kernel binding/key/
   structural slot as a reference. get's receiver and computed variable key
   are reads; keyword/string property keys are data. Preserve supported optional
   threading and method receiver behavior. No second recursive binding grammar,
   resolver rewrite or broad kernel analyzer. Existing typed callable/Let
   scopes supply nearest lookup; wider transformed/raw-binding P07 populations
   are not silently accepted. Reduce/report a consequential necessary gap.
5. Add discriminating existing-analysis tests and actual CLI coverage. Matrix:
   original person:name; nested person:profile:name; actual method receiver;
   computed get with variable key versus :name; supported some-> optional
   receiver; relevant standalone member/get; genuine unused name binding when
   only a same-spelled property is read; outer person shadowed by typed function
   parameter/Let person, inner used, outer unused and shadow warning preserved.
   Assert names/spans/counts rather than HashMap warning order. Add namespace
   syntax-head negative plus real value/unknown-method receiver positives.
   Capture native compile stderr for stdout/file and applicable kernel-JSON
   routes. check's successful-unit warning behavior is intentionally unchanged.
6. Preserve exact runtime values and ordered receiver/key/method effects.
   Reuse the existing Lykn route harness or an appropriately owned receiver
   fixture, with explicit expected values/trace, native checked/stripped,
   public/browser/serialized JSON/cold materialized compiler. Public APIs do
   not expose the native unused analyzer: explain that source-grounded
   exclusion and prove runtime preservation, without adding an analyzer there.
   Keep S01 abrupt identity and S02 guard/effect/consumed-negative controls.
7. Paired Book: update the three exact mapped pages. Colon lesson explains
   receiver use versus property name with a small complete example; computed
   get distinguishes actual key variables from keyword/string property data;
   CLI shows a genuinely unused warning via actual lykn compile and explains
   successful check accurately. compile_source_inner prints warnings while
   check_strict discards successful warnings: do not promise check/lint warning
   behavior or broaden CLI implementation to fit prose. Retain useful lessons
   and unrelated plugin material. Prefer ordinary Lykn source/CLI, preserve the
   colon lesson's intentional host examples; no generated-JS repair workflow.
   Chapter33/source guide changes only if the actual changed explanation needs
   them, with bounded rationale, complete context and additional fence review.

Mechanics/names/test placement are yours within these contracts. No public API,
dependency or broader research population is assigned. A source diff plus a
warning-free unrelated fixture is insufficient proof of the original defect.

## Gates and environment

Rebuild own candidate bin/packages with make fresh-artifacts, then focused real
analysis/CLI/receiver-route tests and full **make check** (includes docs). Keep
tailtry/anonymous/abrupt/guard/consumed negatives and affected delivery/package/
M6 gates; additional package tests only for an uncovered changed boundary.
Run committed make check-cited-paths. No stale installed binary evidence,
duplicate test-docs, automatic snapshot acceptance or unrelated lock repair.

PATH first candidate bin, /private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime
(Deno2.9.6), installed Cargo and system paths, exposing no npm/Node executable.
DENO_DIR=/Users/oubiwann/Library/Caches/deno; fresh owned XDG homes under target
for cold embedded tests. Narrow tool-approved loopback is necessary for actual
scoped-net source tests. Author helpers in Lykn, with explicit scoped CLI read/
run grants when they spawn processes; don't infer automatic runtime grants.

From Book use candidate-resident lykn test with repeated --docs for every
changed file and --fence lisp (lykn tag if present), report actual nonzero
selected/skipped/passing counts. Execute new complete examples/commands
natively, checked/stripped, and actual warning/genuine-negative controls; no
source-only acceptance. Normal make build-mdbook
PUBLISH_CONTENT=target/p12-a01/s03/book and make test-build are mandatory.
PATH first /private/tmp/lykn-p12-a01-tools/bin (mdbook/epub0.5.4,
Mermaid0.17.1). Normal image fetch needs tool-approved renderer network; retain
Mermaid's mdbook0.5.0-build warning. Review changed HTML/EPUB passages, surrounding
lessons and navigation/destinations. Distinguish rendered-file inspection from
any actual visual screenshot; no invented browser review.

Preserve actual failures/exits/warnings/unruns/denominators in cc-evidence,
long logs in ignored target/p12-a01/s03/. Zero selection is not acceptance.
Stop only affected work for consequential scope/semantic ambiguity and send CDC
concrete evidence/options; useful independent authorized work may continue.

## Commits and return

Self-review source and complete Book context, finish gates, then commit source
and Book separately with explicit path lists and git commit --only. Both
contiguous trailers are mandatory:

    Co-authored-by: Codex <noreply@openai.com>
    Co-authored-by: Billo AI <ai-engineering@billo.systems>

Write closing-report.md only at actual return, naming this prompt, paired exact
commits/branches/paths, actual counts/commands/failures, intake/readback and
limits. Walk all8 original rows as attested,09/10 pending CDC, never acceptance.
Include artifact inventory and bubble-up: actual result, decisions/surprises,
complete specified-versus-delivered scope diff and residual Project07 owners.
Leave the two authorized planning records uncommitted. Yield both task trees,
indexes/build outputs with exact clean/dirty state and stop all writes/builds
during CDC review. Keep meaningful progress/blockers concise and prompt. Any
review correction uses a preserved numbered assignment, maximum five real passes.
