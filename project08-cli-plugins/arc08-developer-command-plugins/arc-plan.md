---
arc: arc08-developer-command-plugins
project: project08-cli-plugins
status: closed
version: "0.6"
implementation-source: release/0.6.x
---

# Arc08 — developer commands as shipped plugins

CURRENT CLOSED9/9, children24/24 at accepted/delivered/pushed c6593d20/tree42864c7a.
[CDC composition](cdc-verification.md), [closing](closing-report.md), [retro](cdc-retrospective.md)
and [root receipts](root-delivery.md) reconcile sole fresh final technical/delivery
PASS, exact-head Ubuntu6/6, real refreshed canonical bin/all5 packages and own-bin
consumer workflow. P08-A08 done/project12done21open33. STOP at08; no next prompt.
P08-18/seven legacy roots, Arcs09–12/book and human UAT retain owners/holds.
The local-only status below remains execution history with its original scope.

CURRENT local delivery: all three slices CLOSED8/8, children24/24. S03 accepted
at c6593d20/tree42864c7a after independent27/native0/public controls, correction2/5;
product full0 at d3 retained with explicit one-file fixture applicability.
Composition ledger3done/6open9; exact-head Linux, final composition and canonical
delivery remain root-owned. CLI03 consumes actual accepted S03 repair proof.

2026-12-14. [Project](../project-plan.md); [composition ledger](ledger.md).
Duncan explicitly authorized planning and the whole Arc08 in Autonomous Mode
with the same selected models, after GitHub refresh and explicit rebase onto
latest release/0.6.x. Endpoint is Arc08 only. Core remains check/compile/run;
shipped providers are statically linked native Rust. Arcs09–12, Bitwig, book
rewriting and renewed human UAT are outside this authorization.

## Capability and source-grounded design

Scope amendment2026-12-14: Duncan explicitly answered “Include the staging
fix in Arc08.” S03 now repairs the inherited absolute/parent-relative test
output escape within the same nine source paths. Root approved canonical
existence/identity/collision only, normalized LOGICAL tree/basename placement,
preserved compiler identity and inside-cwd nested mapping,
structured external namespace and collision/error preflight before destructive
test output work. [S03 contract](slice03-native-test/slice-plan.md) and actual
[CLI-03 owner](../../project08-maintenance/arc03-cli-cleanup/ledger.md) retain
the earlier OPEN intake/history; [S03 acceptance](slice03-native-test/cdc-verification.md)
now closes that follow-on locally with actual source/runtime proof.

Users retain `lykn lint`, `lykn new`, and `lykn test`, including existing flags,
diagnostics, byte outputs, statuses, paths and generated-project runway. Each
actually executes through Arc07's parser/handler registration and shared typed
outcome; a catalogue relabel or central legacy callback is insufficient.
Engines and actual compiler selection remain intact; no grammar, SDK, ABI,
runtime, dependency or developer-tool feature redesign. S02's narrow additive
Rust overlay-writer service API crosses the existing library/binary boundary;
it preserves existing APIs and is not a new CLI/SDK/schema/user contract.

Dependency is accepted Arc07 af817e59f5b04f3d7eb35d8da866ac5ff46b3009,
tree84a01a9881e323b6284004a676557cbb6a612e9c. Initial execution baseline was
d5dba507541ceca8a9615d9040c53ef8338bbe6b/
tree6ee599195ce1355c85f7a61de9d009eeab7f037a after root's fresh GitHub check,
clean release621→d5 FF and explicit taskaf→d5 rebase, native0. Three incoming
commits (0aea6e2b,62120687,d5dba507) change14 type-boundary/emitter/classifier/
helper/match-warning/test paths. Root's complete relevant S01 source/guidance/
host/lint/corpus/Make/workflow/lock af→d5 delta is zero; design unchanged.
Arc07 proof retains its original identity; new-tree validation remains required.
Source inspection in branch
`codex/cli-developer-commands`, attached task worktree
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`:

- `crates/lykn-cli/src/command_host/native/{mod.rs,fmt.rs}` already pairs typed
  Clap Args/parser/handler and returns CommandOutcome through catalogue.execute.
  Add private sibling modules and registrations, not crates per command.
- `main.rs` owns Test/Lint/New enum variants, dispatch arms and cmd helpers.
  Lint is a standalone read/discover/render wrapper around unchanged `lint`.
  Move orchestration, remove the old variant/arm/helper and preserve its exact
  text/json and 0/1/2 boundary. Do not replace String format with ValueEnum:
  that changes existing unknown-format diagnostics and error timing.
- New owns scaffold templates, binary copy/mode0755, optional local testing
  overlay and best-effort silent git init. Move its owned helpers/templates;
  whole-crate callers are only main New and its existing unit tests. Initial
  planning's presumed shared plugin-create caller was incorrect:
  plugins/scaffold.rs owns separate parse_name/CommandName::parse. Move New's
  owned validation/tests and leave plugin create unchanged. Preserve partial-write behavior, not an
  invented transaction. New must work from a copied binary without a project
  or Deno; generated source/config/templates and local binary remain usable.
- Test owns discovery/output wiping, freshness check, JS compiler bridge,
  effective config and Deno launch. `test_compiler.rs` owns current embedded
  JS compiler resource resolution; do not replace this with the native compiler.
  `doctest.rs::run_doc_tests` currently exits and needs a status-returning path
  so actual registered execution can return to the host. Preserve callers with
  a thin compatibility adapter only if needed; no migrated path may hide an
  exit inside that adapter. Keep docs-only versus explicit corpus+docs order,
  compile-only interactions, selected fence tags, effective config precedence,
  consumer cwd and output rooting. Current test and docs launchers already
  include `-A`; retain existing exact argv without adding grants or choosing a
  new permission policy. Test resource/compiler changes require current-host
  consumer and checkout-local witnesses, not compile-only acceptance.

Native I/O uses invocation cwd/PathBuf; do not mutate global cwd/env or eagerly
construct external context JSON. Preserve native raw-path viability already
established in Arc07. Existing executable/local-Lykn/exact-JSR providers remain
opaque, with their grants, argv, cwd, context and lifecycle unchanged. Static
alphabetical help and protected ownership remain derived from the catalogue.

## Finite usable slices

| Slice | Usable result | Dependencies and proof |
|---|---|---|
|[S01 native lint](slice01-native-lint/slice-plan.md)|CLOSED8/8 at3c4c0922 after1/5 fixture correction; genuine native lint|Initial actual fullfbef and independent21, corrected forced-colour7/native0+fmt/clippy0; product unchanged. Current final full/Linux remains arc gate.|
|[S02 native new](slice02-native-new/slice-plan.md)|CLOSED8/8 atrebaseda7b63596,0/5: native scaffolding/templates/bootstrap/runway|Old-base actual fullc8/0, root cleanrebase onto1f538 and current independent42/native0; no second full.|
|[S03 native test](slice03-native-test/slice-plan.md)|CLOSED8/8 locally atc6593d20,2/5: returning native wrapper and bounded staging repair|Current independent27/public controls, d3 product full0 plus explicit fixture-only applicability/current corrected proof; final Linux/composition/canonical delivery arc-owned|

No validation-only slice. Lint first isolates the smallest migration; new next
establishes the consumer project used to verify test's broader orchestration.
S02/S03 are roadmap entries until their predecessors close. Each slice owns
its affected README/CLI-guide alignment. Book remains Arc12. At final pin:
three core, four native shipped (fmt/lint/new/test), seven legacy shipped and
host help; public inventory remains the same fifteen root rows.

## Execution, acceptance and ownership

Two contributors: CDC `/root/cdc_arc08`, OpenAI gpt-6.1-sol/high (new bounded
planning/review context), one CC `/root/cdc_arc08/cc_arc08`, explicitly OpenAI
gpt-6-luna/high, spawned after root first-packet PASS/commit c61b1daf/GO and
current model-catalog check. Root supplies one fresh Sol6.1/high final
composition context. No inherited/default model substitute. CDC owns planning,
independent slice verification, closure, retrospectives and parent bubble-up;
CC owns authorized source/index/build/test only during explicit lease. Root
owns network, fresh GitHub/local release receipts before EACH source commit,
overlap/rebase/integration and final transport. No stationary-tip prerequisite.

Planning home `.worktrees/planning`, branch planning, initial21489050 and current
concurrentae77cec6fc2d7a9d478384d0d97600d068dc9ebc; preserve incoming Project11
S10 record/tar as well as
the two preexisting untracked Arc06 S04 prestate artifacts. Do not touch other
streams' source or canonical outputs. Root first-packet review PASS; root
commits/ISSUES the initial prompt, then explicit post-commit GO transfers the
CC source/build/test lease. Root sole Git until explicit delegation.
Later commits use exact named paths and `git commit --only`, both contiguous
Codex/Billo AI trailers. No remote action by contributors. Root assesses normal
release FF/nonforce push and six existing Ubuntu jobs under persistent authority
at concrete final review; old Arc06 witness/retry budgets do not transfer.

Local slice acceptance can precede arc platform/delivery acceptance. Arc close
requires all child rows, actual final local full gate and Linux proof, fresh
independent composition, canonical closing/retrospective and agreed usable
source home. Root must run actual canonical fresh-artifacts and public smoke:
ignored bin can remain stale after a source FF. No registry publication.
Project P08-A08 closes only at full arc endpoint; P08-18 remains partial/open
for remaining conversions. Human P08-11/Arc06 and Arc04 remain open.

Capture whole original native exec/poll objects before formatting, completed
exits, actual counts and full direct raws; never rerun solely for printing.
Preserve failures, timeouts and raw-limit attempts. Five executed corrective
passes per slice; stop/escalate at cap. No assertion weakening, skips, hidden
bypasses, retry/sleep/serialization fixes or broadened permissions. All authored
helper/validator/evidence/orchestration/JSON logic MUST be Lykn; direct native
CLI and product Rust are proper. No Python execution/parity exception, Node,
or shell-as-logic. Supporting artifacts only for an actual unmet evidence need.

## Version history

- v0.6 — 2026-12-14: whole arc9/9 and child24/24 accepted/delivered atc659,
  sole fresh endpoint PASS, normal exact-head Ubuntu6/6/canonical workflow;
  P08-A08 done/project12done21open33, no next-arc assignment.

- v0.5 — 2026-12-14: S03 closes8/8 atc659/current27/native0 plus public
  controls, correction2/5; CLI03 accepted locally, children24/24/arc3done6open9.
  Old gates/capture misses explicit; final platform/composition/delivery pending.

- v0.4 — 2026-12-14: root clarifies logical output placement/canonical identity
  only while S03 initial authoring continues, preserving symlink alias names
  and directory discovery. One actual supported-alias regression, no new scope.

- v0.3 — 2026-12-14: S02 closes8/8 atrebaseda7 after actual upstream1f538
  reconciliation/current42/native0; issue S03 at that pin. Duncan explicitly
  includes bounded staging fix, root approves mapping/collision/failure policy,
  actual CLI03 intake recorded109eeadc. No compiler/grammar rewrite or new path.

- v0.2 — 2026-12-14: S01 closes8/8 at3c4c after one test-only fixture
  correction; retained source proof plus fresh affected7/native0. Correct
  prospective New validation ownership from actual whole-crate callers;
  plugin create stays separate. No architecture/sequence/scope change.

- v0.1 — 2026-12-14: authorized Arc08 opens with accepted af817 dependency and
  current refreshed/rebased d5/6ee execution input after14-path upstream delta;
  three source-grounded useful migrations; S01 detailed, all acceptance open.
