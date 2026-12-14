# P03 Arc01 S24 — CC implementation assignment

Operator opens this one bounded slice through local independent verification
and closure in Autonomous Mode. You are selected Luna6 High CC in the
rust-principal-engineer role; distinct Sol6.1 High CDC independently reviews.
Current assignment: this `cc-prompt.md`; five-refinement cap. Stop at this
slice's close or a concrete unresolved gate, not the next slice.

## Required reading and intake, before edits

Installed skill root is the current catalog's personal codex-home skills root:
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`.
Load text completely within each named extent, recovering truncated output with
bounded reads. Record loaded extents/pins, conditional applicability and a brief
source-cited contract readback in existing `artifacts/cc-execution.md`. No
receipt substitutes for source understanding, implementation or real evidence.

1. Required-full: this prompt, current sibling slice-plan.md and ledger.md,
   both dedicated task AGENTS.md files, source skills/lykn/SKILL.md.
2. Required-full: collaboration-framework/SKILL.md, rust-guidelines/SKILL.md,
   testing/SKILL.md; testing guides01-testing-discipline.md and03-validation-gates.md.
3. Required-section: collaboration-framework knowledge/engineering-methods/
   guides/01-engineering-methodology.md, Roles and Shared Invariants,
   Two-Contributor Workflow, Autonomous Mode (including all subsections);
   guides/07-implementation-prompt-authoring.md, Required reading and CC intake.
   Framework PM/verification contracts govern canonical close/independence.
4. Required-section: rust-guidelines guides/11-anti-patterns.md AP-04/AP-08/
   AP-12/AP-58, complete entries. Required-full source docs/guides/
   09-anti-patterns.md; required-section source docs/philosophy.md Preamble and
   three principles, docs/guides/05-type-discipline.md ID-04. These guide the
   private borrowed predicate, direct native witnesses and ordinary Book source.
5. Required-full: source crates/lykn-lang/src/analysis/match_check.rs and
   sibling pattern.rs. Required-section: maranget.rs production algorithm
   through is_complete_signature plus existing usefulness tests; analysis/mod.rs
   AnalyzedUnit::diagnostics and AnalysisFailure::diagnostics; emitter/forms.rs
   compile_pattern_node object branch (runtime properties must remain unchanged).
6. Required-full: artifacts/baseline.md including fresh7a5 intake section,
   five artifacts/fixtures/*.lykn and the two frozen Project11 structural inputs
   named there; Book src/part2/chapter10/5-structural.md. Required-section:
   adjacent Book4-guards.md for current narrative/import/setup convention;
   Book book.toml configured build/preprocessors/renderers; source doctest.rs
   look_ahead_for_expected_block and generated expected-output/compile-string
   branches. Understand the known import/eval limit before authoring output.
7. Required-section: source Makefile fresh-artifacts/test-rust/test-suite/
   test-docs/common-checks/check, and source project.json @lykn/consl import
   map. Conditional: any newly encountered normative dependency must be loaded
   before affected work; if missing/conflicting, report it instead of guessing.

## Exact baseline and ownership

Source `/private/tmp/lykn-p03-a01-s24-source`, branch
`codex/p03-a01-s24-structural-usefulness`, clean starting
`7a5db68775731931c081119860bc5557715a4cdc`. Book
`/private/tmp/lykn-p03-a01-s24-book`, branch
`codex/p03-a01-s24-structural-book`, clean starting
`26267637b77ca84429738314f0c92c231f564b3f`.

Do not use dirty canonical release or another task checkout. You are not alone
in these repositories: preserve all other contributors' changes and unpublished
history. Canonical planning has concurrent Project09 evidence. CDC owns parent
planning edits and final ledger/verdict. You own source and Book mutations
until explicit handoff, plus only this slice's artifacts/cc-execution.md,
artifacts/gate-log.md, needed real gate logs, and root closing-report.md.
Do not edit plans, ledger, issued prompts or other project records.

Product allowlist is exactly:
- source crates/lykn-lang/src/analysis/match_check.rs (private change and inline tests);
- Book src/part2/chapter10/5-structural.md.

No shared maranget/pattern/emitter/resolver/registry/public JS change, dependency,
reader/grammar, ABI/type-membership, open-fallback enforcement or traversal work.
No merge/rebase/promotion/push/publication/hosted CI or next-slice dispatch.
Local source/Book commits separately, exact paths with git commit --only, both
contiguous trailers; never change Git identity:

Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>

No mocks/fake tools/services/harnesses or second behavior implementations as
evidence. Every authored research/helper/orchestration/validator/evidence-
processing/JSON/command-construction program must be Lykn. Native direct CLI
and simple filesystem lifecycle is allowed. No Python execution is permitted;
no parity exception. Generated output stays ignored under target/. No hidden
skip, broad Deno grant, safety bypass or warning suppression to pass a gate.

## Fresh baseline already established, to preserve

Historical115eb9a4 scope evidence remains history. Root checked that7a5 adds
only four accepted public S09 commits; native analysis/emitter, consl, Makefile
and AGENTS are unchanged. Public/mirrored modules and current tests must survive.
Do not cherry-pick or redo public work. Root separately monitors hosted baseline
CI; source acceptance requires fresh candidate make check, including the actual
current macro/public corpus (103-case expectation), not old-count assertions.

Before your production/test edits CDC built a fresh real7a5 CLI using Cargo1.97
offline (exit0) and replayed all seven baseline programs,7 compiles exit0 and
6 successful runtimes plus the expected structural-only throw. All diagnostic
sites match baseline.md. Preserved binary:
`target/s24-baseline/lykn`, SHA256
8cf4873056b7b40ac0c26ac334aa789c1238f0aad67b1b7e6664f32ac9d8a3ef.
Original generated JS is at target/s24-baseline/NAME.js, named by the seven
fixture stems. Do not overwrite these baseline artifacts. Check them against
the intake state; your new red/candidate evidence begins from this source pin.

## Binding behavior and recommended implementation

The existing S23 loop checks every current deconstructed row against the matrix
of earlier unguarded rows, then appends it if unguarded. Its coverage matrix is
separate. Structural patterns currently act wildcard-like in shared Maranget
default handling; changing that shared code would also change acceptance.

Binding: a prior structural-constrained row contributes no guaranteed coverage
to usefulness in this conservative slice. Detect it recursively through every
constructor field. Omit the **whole** prior row, including nested/multiple-field
cases. Still query every current row, including structural/guarded rows, against
earlier admissible coverage. Prior `_`, irrefutable bindings and unrestricted
constructor fields must still prove genuine current-object unreachability.
Keep Warning category/message/suggestion and current span unchanged.

Recommended private shape, illustrative not a tested patch:

```text
contains_structural(pattern: &DeconPattern) -> bool:
    Structural => true
    Constructor { fields, .. } => fields.iter().any(contains_structural)
    Wildcard | Literal | TypeKeyword => false

check every current row against existing prior_matrix
append it only if !guarded && !contains_structural(pattern)
```

Keep exhaust_matrix construction and all shared algorithms untouched. There is
no precise object-to-object subsumption promise: even an identical structural
predecessor is opaque here. Do not replace it by a universal wildcard or skip
current structural queries. Borrow to inspect, no classification clones or new
public API. AP-12 AVOID supports the borrowed predicate, AP-04 explicit Vec type
and AP-08 avoiding prefix copies preserve S23's shape; AP-58 SHOULD preserves
indexed diagnostic ownership via enumerate. Local discretion: private names and
test layout. No new resource/concurrency/failure API is involved.

## Real tests and exact oracles

Reuse existing inline real AST/analyze_source helpers, not a helper algorithm
tested against itself. analyze_source returns the actual AnalyzedUnit whose
diagnostics() exposes warnings; no test accessor or public change is needed.
This is suitable for complete inline Lykn witnesses, including two-field Entry.
Filter specifically unreachable warnings while preserving existing unused-type
warnings. Genuine-warning tests assert exact severity/message/suggestion/span.

Before production edit add meaningful regressions and capture expected red:
top-level structural→wildcard and recursively nested two-field structural prior
must fail old production on false warnings. Then implement and run the whole
match_check module. Preserve S23 guarded→unguarded, guarded→guarded→fallback,
unguarded→guarded, true duplicate and guard-only error controls. Include current
structural queries after `_` and unrestricted constructor fields; excluding all
object-related warnings is a plausible wrong implementation that must fail.
Add a structural-only coverage preservation check through real production so
shared-coverage alteration cannot look successful. Do not add a public helper
or mirror private predicate cases merely for coverage.

Seven program inputs: artifacts/fixtures's five files and the unchanged frozen
Project11 structural-wildcard/structural-only. Run actual native check/compile
and real Deno. All seven remain accepted. Runtime results stay respectively
other / unmatched throw /7/other/first/fallback/first as baseline.md identifies.
Remove only false fallback warning3:3 (missing-key/matching/null) and nested
prior4:3+5:3; retain wildcard-before-object3:3 and nested-current4:3 warnings.
Keep unrelated Envelope warnings. Compare each complete candidate JS with the
fresh7a5 original using real cmp and manually review generated execution.

Also replay unchanged Project11 guard-fallback, guard-only and duplicate:
fallback remains warning-free for unreachability and prints fallback; guard-only
rejects missing Filled; duplicate warns4:3/printsfirst. Compare accepted generated
outputs to actual fresh7a5 baseline CLI outputs. No new position/API matrix.

## Book delivery and evidence

Rewrite only §5 as a concrete complete source lesson. First direct top-level
match uses explicit consl and an unconditional fallback, with a current pinned
local setup link. Show matching object, absent key and null separately. You may
use a clear input-substitution table for the same complete program, but native
proof must preserve the exact import/match body and execute each explicitly
documented literal input, retaining complete inputs; do not adapt a simpler body
or move the diagnostic match into a bind/function/loop.

Then show genuine `_`-before-object Warning with actual lowercase rendering;
use exact current fence coordinates or identify the arm without stale numbers.
Show a fully defined structural-only missing-key/null runtime negative: it still
checks/compiles and throws match: no matching pattern. Recommend explicit `_`
for open data and disclose the current missing checker enforcement. Throw is a
choice **inside** fallback body. Preserve property-name/value-pattern and nested
shape teaching. Keep uniform local/open-fallback enforcement's named held gate
in planning/evidence; no false claim compiler already requires `_` or that
public/traversal/ABI semantics are delivered. No JS IR lesson for ordinary users.

Use lisp fences. Show observed output in prose/blockquote; nearby text-output
fences indirect-eval imports in the existing runner. Run the actual fence route
and inspect generated assertion kinds/skips; explicitly distinguish compile-
string checks from real native output/negative proof. Do not use skip/fragment
annotations to avoid a real failing example. Native Book proof must use the
actual built local consl bytes/import map. Record source/Book revisions, package
path/hash, exact complete input/commands/exits/output. Retain failures honestly.

## Tooling and gates

Use actual `/Users/oubiwann/.cargo/bin` Rust1.97.0, Deno2.9.6 at
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`. Prepared complete actual npm+remote
caches and writable XDG root are at source target/s24-cache; use absolute:

```text
PATH=/Users/oubiwann/.cargo/bin:/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH
DENO_DIR=/private/tmp/lykn-p03-a01-s24-source/target/s24-cache/deno
XDG_CACHE_HOME=/private/tmp/lykn-p03-a01-s24-source/target/s24-cache/xdg
LYKN_TEST_DENO=/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno
```

Use focused Cargo red/green first; then canonical make check on candidate,
which already includes docs. Capture complete output under target and preserve
actual selected counts, exits/warnings. Actual loopback tests need the normal
exec approval escalation; do not add Deno permission grants or skip tests. On
an unrelated substantive failure, report exact evidence/owner before repair.
No source release integration or CI trigger is part of these local checks.

Book fence gate from source cwd: candidate bin/lykn test --docs
`/private/tmp/lykn-p03-a01-s24-book/src/part2/chapter10/5-structural.md --fence lisp`.
Run exact native Book modules against source project.json's real consl map.
mdBook toolchain at `/private/tmp/lykn-arc08-book-baseline.snbNbOvZ/toolchain/bin`
contains mdbook, mdbook-mermaid, mdbook-epub. Put it on PATH and use configured
`mdbook build --dest-dir target/s24-book` with original config/renderers. Normal
approval may be required for existing EPUB badge fetch; preserve warnings and
failed attempts, no renderer suppression. Serve real Book with mdbook serve
to target/s24-serve, hostname127.0.0.1 port38124 (or checked available port),
give root the exact §5 URL and session ID, and keep it up until actual reading.

Commit exact source and Book paths locally once their gates pass. Hand source
mutation ownership explicitly back before CDC's full make check; finish native
Book binary use first to prevent loaders racing a refreshed bin. Product files
must be clean after commit, unrelated work retained.

Write canonical **slice-root** closing-report.md (not artifacts), identify this
prompt/current iteration, exact commits and all five SU rows with attested
results. Include supporting-artifact inventory (excluding first-class records),
actual gate counts/limits/unrun checks, scope-as-specified versus delivered and
Bubble-up to the arc with correct receiving owners. Proposals remain attested
until CDC reproduces. CDC owns ledger status, independent verdict, retrospective
and parent updates; root owns in-app observation. Stop after local close.
