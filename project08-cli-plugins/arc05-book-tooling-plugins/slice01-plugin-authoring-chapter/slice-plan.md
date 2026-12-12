---
slice: slice01-plugin-authoring-chapter
status: closed
version: "1.4"
---

# S01 — Author and use an ordinary plugin

Final2026-12-12: accepted nine/nine at ee850e, iteration02/two of five
corrections. Actual final normal formats/ZIP0 and root's independent real IAB
reader/table/navigation review complete07; canonical CC close/CDC review/retro
complete09. Prior failed/held states remain history. Arc fresh gate remains open.

Current C01 review2026-12-12: six done/three open at603c157. F02/F03/F04
accepted, but early cd breaks the later direct-source author check. CDC actual
exit1 and CC's explicit provider-cwd qualification are preserved. C02 moves
the cd after that author check, before consumer JSON, and proves actual page
order. Unchanged Lisp/native gates retained; no duplicate replay. S02's actual
CC canonical-close adoption remains a pending duty, not a source/gate defect.

Current resumption2026-12-12: S02's native prerequisite accepted9/9 at98827dd,
normal HTML/EPUB0 and native15, complete close/retro. S01 correction01 is now
issued from clean988 for F01 cd/F02 collective link-vector/F03 retained partial
directory/F04 complete three-kind teaching. Original18f/four-done/five-open
evidence and intake chronology remain. No native tool or language-source edit;
full final reader workflow/whole-book/current rendering+GUI review still required.

Current2026-12-12: initial CC stopped on Operator's subsequent instruction to
port both Python programs to Bash/Make or Rust testing features. No exception
was approved. Draft changes only existing4-lykn-cli.md (+228lines), preserved
by root in local18f0880bda4ef992fce3032aacc048aa1dfb2b5e with both trailers, with actual
CC429/0/19skipped whole-book doctests; all evidence remains attested pending
independent review. Book source/build lease returned to CDC/root. S02 port
architecture is being resolved before new assignments; no legacy Python run,
no builder bypass. The original prompt remains unchanged and preserved. Its
historical pending-exception instructions are superseded by this new decision.
Initial CDC review closed five; supplementary F04 coverage correction reopens
S01-02. Current four done/five open; see
cdc-verification.md for actual runs, definite content findings and held gates.
No slice acceptance. Required rendering/regression behavior will be
verified through the accepted Python-free port, not a frozen-Python exception.

## Goal, baseline and delivery

Expand book `src/part6/chapter30/4-lykn-cli.md` so a reader understands and can
use the accepted CLI extension capability. Preserve current core CLI examples.
Deliver a locally committed, independently reviewed candidate on
`codex/book-cli-plugins` from f55da0e86068ce1aa27581fe1199b68258e64f3f,
book worktree `/Users/oubiwann/lab/lykn/.worktrees/book-cli-plugins`.
This is reviewable task-branch delivery, not integration or publication. Root
owns any later integration decision/transport; current authority excludes it.
Language CLI is read-only local release08a20a1aa6da782d01c17244377a4d8a60f3e698,
worktree `.worktrees/0.6.x`. CDC established binary provenance before issue by
native `cargo build --release -p lykn-cli` on clean08 (exit0), cmp0 against
`bin/lykn`, both SHA256 a88fce5ae40c064a2789195ee2895232c8f6540ec992ec92f83bc83b2738dd0d.
Source remains clean; no CC rebuild or source mutation.

## Scope and design

Binding: general examples only; do not add the specific motivating music product
name to book source. Current CLI/plugin contract is the documentation target;
do not change implementation to improve the story. No REPL/zero-dependency or
universal relocation claim. Keep useful existing new/run/build/test/compile/
check/fmt/lint/dist/publish sections and add `plugin` to the command table.

Recommended narrative spine in the same existing section:

1. Explain the language's primary `lykn` executable also hosts ordinary project
   tools; credit Cargo external subcommands (process/tail/host callback), Rebar3
   configured providers/namespaces (project tooling), GitHub CLI extensions and
   `extension create` (external command/core protection/starter). Identify actual
   differences: Lykn explicit registrations, no ambient PATH lookup; no inherited
   Rebar3 provider callbacks/hooks/core override. Link verified primary pages.
2. Introduce executable, `lykn-project`, package adapters in a short comparison;
   consumer owns command registration/runtime grants, provider owns source/
   config/lock/build. Explain metadata-only list/root help versus executing tail
   help, unchanged tail argv, cwd/context five fields/actual LYKN callback,
   inherited I/O/numeric exit and trusted build/runtime boundary.
3. Create exactly one `test-plugin` in a disposable roomy directory; build,
   run its four real tests, dist, show expected source-only layout and authored
   package metadata (`.` pure library, `./cli`, tooling descriptor/assets), pure
   typed greet example with `(exports greet)` preferred at top. Show source-file
   `lykn run` with only needed asset read as optional direct author check. Explain
   generator does not install binary/Git/build/publish; actual test dependency
   may resolve and lock. Name/scope placeholders explicitly.
4. Create a separate consumer directory and complete minimal `project.json`
   (`workspace:[]`, `lykn.plugins.version:1`, name test-plugin, kind lykn-project,
   project ../test-plugin, package @your-scope/test-plugin, entrypoint ./cli,
   runtimeArgs --no-prompt + scoped asset read + named context/env grant).
   Commands list, root help, `lykn test-plugin test-command Ada` =>
   `test-plugin: Hello, Ada!`, inspect quoted empty/space/Unicode args, provider
   help. Nested invocation demonstrates consumer-root cwd and original cwd.
   Package identity and command name are separate choices; entrypoint is export
   key. No consumer build requirement or private registration.
5. Explain authoring your own useful tool by editing pure library + CLI + tests,
   keeping source/exports/assets declared and generated artifacts untouched.
   Sharing source needs no registry. Dist stages compiled package+descriptor+
   assets/workspace; publishing needs owned namespace and real normal clean-tree
   command; actual package registration is exact root JSR pin + explicit public
   key, prepare-generated lock/cache, frozen/offline matching state, reversible
   plugin link/unlink with replacing consumer grants. Placeholder is not published.
   Link current reference as deeper detail rather than reproducing all internals.
6. State core/alias reservation, disable-all duplicate handling/isolated invalid
   entries, no stale build fallback, no implicit grants, frontend process rather
   than arbitrary descendant supervision. Keep precise Deno2.9.6 comma-path
   limitation and upstream deno#37114 without broadening scopes or adopting a
   workaround. Errors do not become prose excuses for known tooling defects.

Local discretion: wording, subsection headings and proportionate illustrations;
new page/chapter split only if clearly beneficial and same scope, with actual
SUMMARY/navigation update and review. Existing chapter opening/closing can get
a small general connective paragraph if needed, preserving their useful voice.
No broad rewrite, cover art, writer-guide, builder, source implementation or
new dependency mutation. Discovery routing remains CDC-owned planning work.

## Proof and artifacts

Nine ledger rows govern completion. Existing wrappers/direct native tools suffice;
no new reusable validator is a deliverable. Execute chapter operations literally
in fresh disposable provider+consumer roots with exact08 binary. Retain four-test
count/real provider lock and stage payload. Expected failure controls use same
public path: invoke unknown child (2), omit read grant (permission denial), and
existing destination refusal leaves known source bytes intact. Metadata help/list
must leave unbuilt provider output absent. Independent CDC repeats real workflow
from committed text, not just CC logs. Optional staged-relocation control stays
disposable evidence, not destructive normal reader instructions.

Run changed example gate and whole-book
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/bin/lykn test --docs src --fence lisp`
from book root. Record extracted/passing/failing/skipped populations, including
failure before selection. Run ordinary `mdbook build -d book` and `make test-build`
ONLY after root supplies recorded explicit Python disposition; currently held.
Inspect HTML/EPUB content, linked existing SUMMARY page and subsection anchors,
chapter previous/next navigation and scoped links. No successful Markdown scan
substitutes for rendering. `git diff --check` in both trees is required.

Artifacts default `artifacts/` here. `artifacts/execution.md` serves concise
intake/readback, actual command/result evidence, chapter example coverage and
primary source attribution. Preserve distinct failed/retried runs there; durable
logs or Lykn probes only when needed for reproduction. Generated artifacts under
ignored book `target/` or `book/` and disposable `/private/tmp` are not committed.
CDC owns plans/ledger; CC returns attested per-row evidence and candidate close
report through its allowed artifact; CDC transcribes close/ledger serially.

## Initial author readiness, 2026-12-12 (historical assignment)

CDC read PM README before layout, scales/canonical/top-down/close contracts,
canonical Autonomous+prompt-authoring guides, work-verification and testing;
book and project AGENTS, project scope/ledger, Arc16 actual plan and book author
guide; source Lykn skill and full09 before dependent source Lykn template reads,
relevant CLI ID00/04f–j, documentation full11, typed params/returns ID01–02 and
core template/named-export ID05/07. Applied: source-only CLI teaching; typed pure
function/top exports; explicit ownership/grants/no raw runtime bypass; meaningful
public positive/negative controls; unchanged historical acceptance not freshness.
Inspected actual template/mod/CLI/test/metadata and separate consumer readmes at08,
book current section/Makefile/book.toml/SUMMARY atf55da; CLI0.6/Deno2.9.6 verified.
Primary Cargo/Rebar3/gh pages re-opened; two wrong Rebar routes returned internal
errors, correct tutorial/configuration routes loaded. No unsupported claim inferred.
Recipe is executable and bounded; all consequent public choices are inherited
from accepted08. Material unresolved choice is exact existing Python execution,
owned by Operator/root; hold only those gates, never improvise replacement.

## Assignments and ownership

CC requested OpenAI gpt-6-luna/high, no fallback; CDC/reviewer Sol6.1/high. Root
transport owns book Git metadata; CC owns book source/build and its artifact
return after dispatch, CDC planning. Serial transfer required for checks. Two
contributors, CDC independent slice verification at `cdc-verification.md`;
fresh approved Sol final arc composition. Five correction passes maximum, no
reset after reassignment. No external mutation authorized.

Current assignment: `cc-prompt-iteration02.md`. Assignment history:

| Date | Prompt | Predecessor | Reason | Disposition |
|---|---|---|---|---|
| 2026-12-12 | cc-prompt.md | none | Complete general plugin teaching increment against accepted08; runtime provenance established before issue | Returned/stopped on Operator port direction; no correction issued or executed |
| 2026-12-12 | cc-prompt-iteration01.md | cc-prompt.md | Accepted S02 prerequisite; consolidate F01–F04 into complete current teaching | Returned603c157; six done/three open, early cd breaks author-check order |
| 2026-12-12 | cc-prompt-iteration02.md | cc-prompt-iteration01.md | Move cd after author check and prove actual complete page order | Issued, formal S01 correction2/5 |

CC return `artifacts/execution.md` preserves two actual process timing gaps:
templates/readmes were read before mandatory09 (full09 preceded source edits),
and written contract readback followed the draft. No retrospective compliance
claim; direct review must assess actual binding-rule application. No helper
was authored. Initial correction count0/5; current issued C01 is1/5. A new assignment gets the next
number without rewriting this history or resetting the budget. Current C02 is2/5.

## Version history

- v1.4 —2026-12-12: close nine/nine at finalee850e with actual changed-order
  reproduction, retained unchanged Lisp/native evidence, final normal formats
  and attributed independent root IAB review, canonical close and retrospective.

- v1.3 —2026-12-12: C01 repaired three findings but exposed a literal-order
  regression; preserve603c157/actual exit1, issue focused C02, retain unchanged
  Lisp/native evidence rather than replaying unrelated gates.

- v1.2 —2026-12-12: accepted native prerequisite988 permits consolidated
  S01 correction01; preserve four/five initial review, original prompt and timing.

- v1.1 —2026-12-12: preserve initial draft/attested tests and actual intake
  timing; stop on new Operator Python-port prerequisite. No acceptance or
  weakened rendering criterion.

## Exit and bubble-up

All nine rows independently dispositioned, actual candidate committed with
explicit files+trailers, scope diff and artifact inventory, failed/baseline
findings routed, slice retrospective complete. Builder policy can block final
acceptance; do not manufacture a successful close. Arc05 and project retain
Duncan's ability to reopen design after chapter review without inferring any
follow-on implementation authority.
