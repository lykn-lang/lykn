# Verify and protect exported ADT field binding for issue #9

Project 08 Slice03. Operator selected Sol 6.1/high coordination and
Luna 6/high implementation and independent review in Autonomous Mode.
Use the managed Lykn source worktree on
`codex/lykn-9-exported-adt-bindings` at
`9e67f9800a15e6747977ea5ba83a0ae389d8a4cf`. Planning stays canonical.
You own only the two new Lykn fixtures and the two existing test lists
named below. Preserve other work. Return the local candidate and EA
row walk to CDC and the independent reviewer. Publication, release
integration, or a GitHub update are outside the assignment.

## Required reading and intake

1. Required-full before edits. This prompt, [slice plan](slice-plan.md),
   [ledger](ledger.md), and source `AGENTS.md` from the named task
   worktree and exact baseline. Load collaboration-framework 3.2.0's
   Autonomous Mode and CC execution sections for working and return rules.
2. Required-section before fixture authoring. In the pinned source
   `skills/lykn/SKILL.md`, read Before You Do Anything and Document
   Selection. In `docs/guides/00-lykn-surface-forms.md`, read Types &
   Pattern Matching and in `10-project-structure.md` read ID-19. In
   `09-anti-patterns.md` read the surface-vs-kernel convention, and in
   `16-testing.md` read ID-01 and the integration-testing guidance.
   Use the Rust guidance for the existing Rust test table and
   JavaScript/Deno testing guidance for the existing Deno test table.
3. Required-section before dependent edits. At the same pin read
   `crates/lykn-cli/tests/semantic_roles.rs` FIXTURES table and its
   generic compiler/runtime runner, and `test/forms/semantic-roles.test.js`
   CASES and shared public runtime runner. Read the complete existing
   `test/fixtures/semantic-roles/adt-pattern-correctness.lykn` to distinguish
   the new case from accepted nested/zero and field-read tests. Inspect
   `analysis/local_types.rs::direct_type` and
   `native_semantic_preparation.rs::inline_exported_type_is_registered_for_matching_emission_and_dts`
   for the current native boundary and coverage. Read out the baseline,
   owned files and evidence result before dependent changes.

## Test-only recipe and oracles

CDC's actual reproductions in `/private/tmp/lykn-issue9.BunfoN83`
use the two issue forms with a call to `(f (E "x" 41))`. Historical
native CLI at `64161801` compiled both, then the exported one failed
with `ReferenceError: b is not defined` while the other printed 42.
Both spellings currently print 42 using both the native CLI and public
ESM at the pinned source. Production repair is unnecessary.

Add `adt-exported-fields.lykn` and `adt-unexported-fields.lykn` under
`test/fixtures/semantic-roles/`. Each keeps the issue's declaration and
match function with its actual call. The files should differ only by
the inline export wrapper. Include a renamed-binding control with a
guard and wildcard fallback and a subject whose named properties are
getter-backed and installed in reverse order. Expect locals to receive
the declared names in order, each getter to run once for the selected
clause, and an independent negative call to take the guard fallback.
Use a single exact output expectation for the pair, including 42 from
the original call, distinct text and number, order/count and fallback.
Reuse the existing two fixture lists to execute both files in the
real native and public compiler routes. Retain the existing recursive,
zero-field and metadata-isolation tests and their expectations.

Run the focused actual CLI test target for the shared cases and scoped
Deno test under the real project import map with the pinned tools.
Run the related nested/zero/guard and public compilation-isolation
controls via existing tests. CDC will independently stage the real
packages and replay a cold materialized compiler, then run the full
`make check` at the exact candidate from a space-free Git checkout.
Check author-ready output against the existing exported type guide
example. A guide change can be a documented no-op because the existing
source guides teach inline exports and local matching already. Return
the historical/new comparison, observed output and all unrun checks.
If evidence reveals a new regression, send the exact failing witness
before expanding into compiler code.

Use authored surface Lykn for research tooling, orchestration, validation,
evidence-processing, JSON and command construction. Native shell or
CLI is for direct invocation and simple filesystem lifecycle. No Python
execution and no replacement compilers, services or harnesses. Keep
generated output under target or in owned disposable scratch. Use the
existing Git identity and both contiguous co-author trailers in a
scoped local commit. Preserve existing fixture, compiler and delivery
payload paths. Project 09 consumes the local binding result only.
