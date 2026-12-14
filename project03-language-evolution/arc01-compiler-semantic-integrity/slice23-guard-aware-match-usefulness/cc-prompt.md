# CC initial implementation — P03 Arc01 S23

Execute this initial assignment, return proposed closure to assigned CDC. You
are Operator-selected Luna 6 High CC; distinct Sol 6.1 High CDC independently
accepts. Autonomous Mode endpoint is this slice only. Read this prompt from
disk and match `slice-plan.md` current assignment before edits.

## Required reading and intake

Skill root below means the installed catalog root
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`.
Read in order, completely within each named extent; recover any truncated output.
Record paths/pins, exact loaded extents, conditional applicability and a short
source-cited contract readback in `artifacts/cc-execution.md` before dependent
edits. Receipts are attestation, not evidence of implementation correctness.

1. Required-full: this prompt, sibling `slice-plan.md`, sibling `ledger.md`;
   both task worktrees' AGENTS.md; source `skills/lykn/SKILL.md`.
2. Required-full: installed `collaboration-framework/SKILL.md`,
   `rust-guidelines/SKILL.md`, `testing/SKILL.md`.
3. Required-section: collaboration-framework's
   `knowledge/engineering-methods/guides/01-engineering-methodology.md`,
   sections Roles and Shared Invariants, Two-Contributor Workflow, Autonomous
   Mode (all subsections); its `guides/07-implementation-prompt-authoring.md`
   section Required reading and CC intake. Parent plans are historical context,
   not additional implementation authority.
4. Required-full: installed testing `guides/01-testing-discipline.md` and
   `guides/03-validation-gates.md`. Required-section: rust-guidelines
   `guides/11-anti-patterns.md` AP-04, AP-08, AP-58; source
   `docs/philosophy.md` Preamble and three principles; source
   `docs/guides/05-type-discipline.md` ID-04.
5. Required-full source at pin below: `crates/lykn-lang/src/analysis/match_check.rs`
   and `crates/lykn-cli/tests/match_clause_validation.rs`; Book
   `src/part2/chapter10/4-guards.md`. Required-section: source Makefile targets
   fresh-artifacts, test-rust, test-suite, test-docs, common-checks and check;
   Book `book.toml` build/preprocessors/renderers. Read adjacent Book §3/§5 only
   for pacing/held claims; do not normalize unrelated defects.

## State, ownership and authority

Source `/private/tmp/lykn-p03-a01-s23-source`, dedicated branch
`codex/p03-a01-s23-guard-usefulness`, exact clean starting
`7fb021a320762b9cfc7059081071ae29d6b7d015`.
Book `/private/tmp/lykn-p03-a01-s23-book`, dedicated branch
`codex/p03-a01-s23-guard-book`, exact clean starting
`c76ab7102edd63fbdada648d5b9f1687f030c7dd`.
Planning canonical `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch
planning, this slice directory. You are not alone in the repositories: preserve
all unrelated edits, unpublished history and Project09 evidence. No shared source
or Book checkout writes. You exclusively own both task worktrees during execution;
CDC owns parent planning edits. You may write only your slice's
`artifacts/cc-execution.md`, supporting gate logs/fixtures, and `closing-report.md`
in planning. Do not edit the ledger/open set or other planning paths.

Source allowlist: `crates/lykn-lang/src/analysis/match_check.rs` (production and
inline tests), optional focused `crates/lykn-cli/tests/match_guard_usefulness.rs`.
Book allowlist: `src/part2/chapter10/4-guards.md` only. No dependency/lock/API,
reader, registry, lowering, public JS analyzer, structural, traversal or other
feature edits. No merge/rebase/integration/push/publish/release/remote CI. Local
commits only; never edit Git identity. Use exact paths and git commit --only;
every commit has contiguous trailers:

Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>

No mocks, fake tools/services/harnesses, or secondary implementations as evidence.
All authored research/helper/orchestration/validator/evidence-processing/JSON/
command-construction logic must be Lykn; native direct CLI/simple lifecycle is
allowed. No Python execution is permitted; there is no temporary parity exception.
Generated outputs stay in ignored target/ paths. Never insert safety bypasses,
broader wrapper permissions, exclusions or warning suppression to make gates pass.

## Binding behavior and recommended shape

Root built exact release and independently saw frozen Project11 guard-fallback
warn 4:3 yet print fallback. The cause is `check_match_with_owner_lookup`:
`decon_patterns` carries `(DeconPattern, guarded)`, coverage filters guarded rows,
usefulness's `full_matrix` strips guarded flags and supplies every prior row.

Binding: only earlier UNGUARDED rows guarantee coverage. Still check every
current row, guarded or not, against that prior unconditional matrix. Keep
original warning message, severity, suggestion and current clause span. Keep
coverage/error and runtime semantics unchanged; no evaluate-constant-guard work.
Even `:when true` is guarded. No public signatures change.

Recommended: replace full_matrix/prefix-copy loop with a private typed
`Vec<Vec<DeconPattern>>` prior matrix. Iterate `(i, (pattern, guarded))`, create
current row, query existing real `maranget::is_useful`, emit warning at clauses[i],
then push row only if not guarded. Exact private names/mechanics are local
judgment. This preserves single-pass ordering and avoids full prefix cloning.
Rust AP-04 AVOID: annotate collection; AP-08 AVOID: avoid repeated prefix
allocation; AP-58 SHOULD: enumerate where index is needed for diagnostic span.
No concurrency/resources/failure API change, no new analyzer.

Add meaningful regressions using existing real AST helpers, plus actual CLI
checks/runtime where suitable. Required discriminating oracles:
- guarded constructor followed by same unguarded constructor: no unreachable;
- two guarded rows with same constructor followed by unguarded fallback: no
  false unreachable warnings (reject skipping current guards or counting prior);
- unguarded constructor followed by guarded same constructor: exactly original
  Warning on later clause (reject suppression or ignoring current guards);
- retain actual unguarded duplicate warning and guard-only non-exhaustive error.
Run tests against old production before edit where practical to demonstrate
red/green; disclose exact counts and expected failure, not a new investigation.

Replay original frozen audit fixtures from planning
`project11-adt-research/arc01-adt-capability-audit/slice02-exhaustiveness-audit/artifacts/cc/fixtures/`:
guard-fallback, guard-only, duplicate, structural-wildcard, structural-only.
Preserve exact bytes. Native check+compile both; execute accepted outputs with
real Deno. Expected candidate change only guard-fallback warning disappears;
it still prints fallback. Duplicate warns/prints first; guard-only rejects;
structural warning/throw observations stay held and unchanged. Review generated
output manually; report real exits/warnings/output including failures.

## Book delivery

Rewrite only §4 as a short readable walkthrough beginning with fully defined,
valid Lykn source: ADT, selected value and false guard followed by legitimate
same-constructor fallback. Show actual paired output, explain why false guard
continues, distinguish guard coverage from reachability, then genuinely
redundant unguarded clause and its Warning. Preserve wildcard alternative and
chapter pacing. Use lisp tags and Lykn source/user commands. Prefer ordinary
`consl` import when output is needed, with local source-package resolution
provided during proof, or use an observed return-value example without inventing
implicit globals. All shown positive and negative snippets must define their
inputs; no undefined opt/use/fallback examples. Compile the exact authored
excerpt (not an adapted easier specimen), observe its result/output, and compile
the guarded-only negative through the same candidate CLI. Fence runner coverage
may skip expected-errors: disclose and replay that witness separately. Do not
claim uniform native expression-position coverage or fix §3 Boolean/§5 structural
claims. Parent source-only philosophy governs normal user instructions.

## Real checks and substrate

Use Rust1.97.0 through `/Users/oubiwann/.cargo/bin`; real Deno2.9.6 at
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`. Existing dependency cache source
`/private/tmp/lykn-11-deno/{npm,remote}` may be copied into your isolated DENO_DIR.
Use isolated XDG_CACHE_HOME. Never mutate a shared cache during scanners.
Source target is task-owned. Cargo available offline; actual frozen baseline
build is `/private/tmp/lykn-p11-warning-preflight.hsjeTL/source/target/debug/lykn`
for old behavior only, never candidate proof.

Run focused Cargo tests, then canonical `make check` at candidate source with
real tools (includes docs; do not append duplicate test-docs). Preserve full gate
exit and actual test denominators in gate log. Existing tests may emit expected
warnings, not grounds to suppress them. On substantive failure outside this
bounded contract stop affected work with exact failure and owner, no unrelated
repair. Tools/setup issues may be resolved safely with disclosed retry.

Book focused gate: candidate `bin/lykn test --docs <absolute Book §4 path> --fence lisp`
using correct real local package config, followed by exact excerpt/output and
negative witness replay. mdBook toolchain exists at
`/private/tmp/lykn-arc08-book-baseline.snbNbOvZ/toolchain/bin/` (mdbook,
mdbook-mermaid, mdbook-epub). Real Book build, generated under target/ via mdbook
--dest-dir (or supported command option). Record warnings and render coverage.
Serve real built Book with mdbook serve --hostname 127.0.0.1 --port 38123 or an
available port, generated only under target/, and supply exact §4 loopback URL to
CDC/root for actual in-app readability observation. No new server authored.

Commit source and Book separately using exact allowlisted files once checks
pass; no unrelated staging. Return both exact commits and branch status. A local
commit is reviewable task delivery, not release integration. In planning
`closing-report.md`, identify this prompt, intake record and each GU-01…04 row;
keep claims attested until CDC review, list artifacts, exact source/Book pins,
commands/exits/counts, unrun checks and actual scope-as-delivered. Bubble up held
structural component and remaining Project11/public coverage obligations honestly.
Hand mutation ownership back to CDC and report any conflict before further edits.
