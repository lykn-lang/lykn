# CC assignment — Arc07 Slice01 compiler and package witness

You are the Operator-selected Luna 6/high CC in Autonomous Mode. Execute this
Slice01 verification assignment, then return to CDC. You are not alone in the
repository: preserve all unrelated changes and do not revert other work.

Required-full, before edits: this prompt, sibling `slice-plan.md`, sibling
`ledger.md`, task source `AGENTS.md`, installed collaboration-framework
`SKILL.md` v3.2.0, testing `SKILL.md` and its Validation Gates guide, and
repository `skills/lykn/SKILL.md`. Resolve installed skills via the session
catalog. Required-section: Arc07 `arc-plan.md` Starting evidence, Recommended
module boundary and Slice01 verification; Arc01 Slice02
`artifacts/reproduction.md` Toolchain and inputs, Build stage and consume,
Browser replay; Project08 Slice03 `artifacts/reproduction-and-verification.md`
Original issue witness and Discriminating regression; Lykn guides
`09-anti-patterns.md` (whole), `05-type-discipline.md` type/match sections,
`10-project-structure.md` package layout, `15-lykn-cli.md` build/dist sections.
Read methodology Autonomous Mode and prompt-authoring Required reading and CC
intake sections. Recover truncated required text using bounded reads. Record
loaded extents and a source-cited contract readback in `artifacts/reproduction.md`
before dependent edits. Reference-only: prior closing reports and source history.
Conditional: Rust skill before any Rust editing; JavaScript/Deno skill before
JS editing. Do not edit either compiler implementation in this assignment.

Canonical planning project:
`/Users/oubiwann/lab/lykn/lang/.worktrees/planning/project09-htmx-port`.
Your owned slice subtree is
`arc07-exported-adt-compatibility/slice01-compiler-and-package-witness`.
Source task home:
`/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc07-slice01`, branch
`codex/project09-arc07-slice01-adt-witness`, clean initial
`72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830`.
Do not touch existing release, Project08 or other task worktrees. You own the
source task's builds/ignored outputs and slice artifacts/closing report during
this handoff. CDC owns parent plans and commits after return. No concurrency
with source loaders/builds on these inputs. No source changes expected.

Binding: no mocks, fake CLI/services/harnesses or second implementations of
compiler/repo behavior. Research helpers, orchestration, validators, JSON and
command construction logic must be authored in Lykn. No Python execution is
permitted. No Ruby, Fennel, handwritten JS/Node or shell logic substitutions.
Native shell is only for direct invocation/simple filesystem lifecycle. All
generated output goes in ignored `target/` paths. Do not hand-edit emitted JS,
package metadata or declarations. Never change Git identity; no bypass flags,
no remote mutation, push, merge, rebase, publication or remote CI. Local scoped
commits authorized with explicit paths and both contiguous coauthor trailers.

Implementation spine (recommended shapes; conclusions must follow evidence):

1. Verify source identity, then build real `lykn` with pinned Rust 1.97.0,
   locked dependencies. Deno 2.9.6 is at
   `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, SHA
   `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
   PATH also needs `/Users/oubiwann/.cargo/bin`. Fresh scratch outputs only.
   Baseline esbuild cache is available from Arc01:
   `/private/tmp/lykn-htmx-baseline.nAtBUK1S/bundler-preflight/deno-cache/dl/esbuild-0.25.5-1/esbuild-darwin-arm64`,
   SHA `58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`.
   Seed a new isolated DENO_DIR at the same relative path if needed. Real
   compiler npm/remote dependency cache exists at `/private/tmp/lykn-11-deno`.
2. Extract exact exported/unexported strong pair from Git `1a1cb052` paths
   `test/fixtures/semantic-roles/adt-{exported,unexported}-fields.lykn`.
   Reuse the original three-line #9 pair. Native compile each then execute real
   output with Deno. A Lykn driver invokes actual `lykn(source)` public API
   from the selected pin and writes compiler-produced modules under target;
   run those modules. Expected original stdout is `42`; strong stdout is
   `[42,["getter-text",29],["a","b"],"guard-fallback"]` exactly.
   Use one real comparator for positives and deliberate wrong expected output
   (nonzero exit). Include source pair diff proving wrapper-only difference.
3. Reuse Arc01 Slice02 fixture under a fresh scratch/target home; retain
   `lib/htmx`, root and `./sse`, helper sentinel. Add an ADT owner module with
   `(export (type T (E :string a :number b)))`, local f/inspect and a zero-arg
   witness function returning the strong result. Root reexports/calls that
   ordinary function. Consumer calls it through actual staged root; SSE remains
   independently opt-in. No typed matching on imported constructors. Preserve
   fixture source in artifacts; copy only source inputs into scratch, not old
   generated output. Run `lykn build` and `lykn dist` from fixture root. Copy
   stage into a genuinely fresh consumer, compile consumer and run root+both.
   Check root/core-only/SSE import graphs, emitted declaration paths where
   generated, actual imports and runtime. Also public-compile owner source and
   run its real module. Do not claim complete htmx implementation parity.
4. Build real ESM and classic browser artifacts using the staged owner witness.
   A Lykn-authored HTTP fixture can serve minimal HTML importing ESM or a
   bundled classic script that renders exact JSON into a visible element.
   Use real browser DOM/HTTP; this is a behavior witness, not a fake external
   harness. Keep code compiled from Lykn. Notify CDC/root promptly with ready
   loopback URLs, expected values, server PID/session and hashes; root owns the
   in-app browser tool surface. Need both outputs and consumed bytes recorded.
5. Record exact commands/exits, observations/interpretations, artifact hashes,
   warnings and failed attempts in artifacts/reproduction.md (and durable logs
   when needed). Classify same-module failures to Project08, delivery failures
   separately. Do not repair compiler code or expand investigation. Return a
   proposed closing report with all five ledger row dispositions; keep rows
   open/attested until reviewer. If source/test implementation changes become
   needed, stop for CDC; canonical make check would then be required.

Useful existing APIs are public `lykn(source)`, normal CLI compile/build/dist,
Deno built-in runtime and bundler, and Arc01 fixture's existing module map.
Use ordinary typed function boundaries, owner-local matching and expression
`?` in callbacks. Exact names beyond preserved controls are local discretion.
No new product path, compiler fix, imported ADT ABI or Slice02 work is authorized.

Return exact source and planning state, files changed, verification commands,
results and actual test denominators, pins and hashes, all unresolved gates,
ready browser URLs, and evidence/closing-report paths. Preserve significant
failures. CC completion is proposed-done; fresh Luna reviewer owns independent
acceptance. Commit only explicitly owned authored fixture paths if source
changes occur and CDC approves; planning commit is CDC-owned after handoff.
