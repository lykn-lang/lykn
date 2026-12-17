# Delivery 10 — Migrate the directly owned private ADT test fixtures

2026-12-17. Project 03, Arc 04, Slice 11. Predecessor:
[Delivery 09](cc-prompt-iteration09.md). This authoring pass migrates
confirmed private fixture consumers while preserving their observable
assertions. Luna 6 High implements. Sol 6.1 High verifies independently.
The operator authorized private migration and paired Book work. Promotion
remains held.

Read this prompt, [plan](slice-plan.md), [ledger](ledger.md), compiler
AGENTS, and the [source migration census](artifacts/d07-source-migration-census.md).
Read S01's local source and runtime sections and the parts of
`skills/lykn/SKILL.md`, `docs/guides/05-type-discipline.md` and
`docs/guides/16-testing.md` covering local case syntax, typed fields,
patterns, and real unit/integration verification. Summarize intake,
readback and exact commands in your allowed scratch receipt. No Python
authoring or execution. Use actual repo compiler, writer, runtimes and
fixtures. Use Lykn if an additional research helper is necessary.

## Scope and implementation

Own only these private fixture paths in the task compiler worktree:
`test/fixtures/semantic-roles/adt-pattern-correctness.lykn`,
`test/fixtures/semantic-roles/adt-pattern-macro-hygiene.lykn`,
`test/fixtures/semantic-roles/adt-unexported-fields.lykn`,
`test/fixtures/tail-try-contract/runtime.lykn`, and
`test/surface/type_test.lykn` for its runtime section below `type Color`.
Do not edit the default activation probe, implementation files, embedded
mirrors, JS/DTS ABI, the inline-export fixture or explicit legacy, raw,
lax or fragment emission assertions. Book delivery stays with D08.
The private branch receives only one assigned author at a time. Start
authoring in your own scratch copy if D08 still owns that worktree. CDC
will identify the exact accepted parent before any writes to the private
branch. Commit explicit paths with the standard coauthor trailers.

- Qualify fielded constructors and their patterns with the declared
  private family, and qualify every owned use including values and zero
  patterns. Do not qualify declarations or ordinary property names.
  A separate bound qualified value is clearer than relying on chained
  member recognition where the test is about direct zero-case visibility.
- In the recursive pattern fixture preserve the original `:any` payload
  so false, zero, null and other existing inputs still express the
  test's contract. Use `Option:Some`, `InnerValue:InnerNumber` and
  `ZeroForms` cases for normal inputs. Instantiate genuine nominal
  cases for the positive getter and positive outer/wrong-inner paths,
  then override their configurable payload properties with the same
  getter bodies. Preserve the plain wrong-outer and wrong-inner
  objects and the `obj` shape tests. The full original stdout and
  once-only getter order must still match across modes and routes.
- In the unexported fields fixture create the getter subject via
  `T:E` and attach exactly the previous getters to its writable,
  configurable payload fields. Keep `[42,["getter-text",29],["a","b"],"guard-fallback"]`
  as the unchanged stdout. The analogous exported fixture remains a
  legacy ABI control, untouched.
- In macro hygiene keep the user private-lookalike names and actual
  macro invocations. Qualify their ADT selections while preserving
  all existing distinguishable values and the completion-aware match.
- In the tail fixture keep the abrupt-tail and cleanup witnesses, and
  qualify the two TailOption conditional expressions. In the type DSL
  file migrate the live runtime declarations' consumers. Preserve its
  separate compile-string assertions of old flat emission until the
  activation work supplies the correct replacement test semantics.

## Evidence

Compare the unchanged existing oracle byte-for-byte with all real
affected harnesses on the actual code. Run the native semantic-roles
integration tests including the new private fixtures in both modes
where the harness supports them. Run the actual maintained JavaScript
writer on native kernel output and actual Public/browser Source on
the private cases. Run the real embedded package route for its
existing runtime fixtures. Run the actual tail effect test and type
DSL tests. Report how you executed each and preserve the current
passing controls. Do not weaken or replace an expected output just
to get qualification to compile. If a fixture raises a new ambiguity
about the old behavior, bring the exact witness to CDC. Do not assume
a new default, migration compatibility or public export policy.
