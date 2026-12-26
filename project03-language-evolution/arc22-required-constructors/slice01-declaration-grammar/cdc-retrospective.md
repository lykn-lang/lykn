# S01 · CDC retrospective

Author: Sol CDC, 2026-12-26. Scope: initial S01 implementation through
correction 01, final candidate tree `efd43c046f6e881a9a2cc3d734eb7b67175bc3d0`.
This analyses the collaboration; acceptance is in
[CDC verification](cdc-verification.md). The lead owns closure and later work.

The slice delivered one declaration shape in native and Public, with shared
early readers and focused behavioral proof. The clean break deliberately
leaves module composition, the remaining corpus and teaching to S02–S04.
One correction pass repaired tests; no review-driven production correction
was required. This does not establish a general model or workflow advantage.

## What helped

The early-consumer trace mattered. Generic validation/lowering, binding
projection, frozen-write checks and producer admission all consumed the old
positional layout before ordinary emission. CC updated those paths and kept
original nodes rather than adding a compatibility reader. CDC's independent
binder projection and runtime controls checked consequences of that decision.
The hierarchy stayed useful: CC implemented, CDC reviewed, and the lead
provided a distinct broader native check and actual composed-program witness.

The lead resolved the array-sugar boundary promptly from actual reader
representations. Testing `#a()` exposed a consequence that a declaration-only
description could miss; the decision retained existing reader semantics and
avoided an unplanned provenance system. Comparing apparent duplicate-field
failures with exact baseline code likewise kept an old Public gap from turning
into unauthorised S01 scope. The old/new minimized inputs and runtime failures
remain available for the separate follow-up.

Build ownership prevented concurrent heavy builds on a nearly full disk.
The dedicated target and debug-free, nonincremental profiles left enough room
for native tests and independent release checks without borrowing another
checkout's artifacts. Explicit frozen candidates and staged patch identities
made it possible to retain unaffected evidence across the test-only correction.

## What hindered the work

The initial native filter (`classify_type`) was too narrow to expose a nearby
existing test that depended on type syntax. The lead's complete classifier and
binding filters found the stale `:void` fixture, 312/313 green. This is evidence
for selecting the whole owning test module early on this kind of grammar
change, not for running every unrelated suite during every iteration. The
bounded correction preserved the intended specific diagnostic and independently
passed all 313 relevant tests.

Several initial assertions proved too little: generic `Error`, string type,
or an incidental word in generated output. Correction 01 tied the assertions
to owner/arity/exhaustiveness messages, actual export bindings, object values
and the unchanged quoted payload. CC initially guessed two export spellings
and corrected them after inspecting actual output. CDC independently checked
those output roles and categories rather than treating the better assertions
alone as proof.

CDC also contributed avoidable probe noise. An initial quote test assumed
standalone runtime data semantics, and a three-segment owner access assumed a
path the existing ownership checker does not recognise. A diagnostic substring
expectation was also too generic. These failed attempts were preserved and
corrected using actual baseline behavior and source semantics. One CDC identity
check used `git write-tree` despite lead-only Git authority; it was disclosed
and subsequent checks remained read-only. No index or implementation repair
was performed by CDC.

## Follow-through

- For S02 preparation, CDC/lead should select owning compiler and binding
  test groups before dispatch, while leaving broad corpus gates with their
  planned slice. Observe whether those groups catch stale fixtures during
  the first pass; do not infer improvement merely from fewer corrections.
- For output-role tests, prompt authors and reviewers should inspect the
  existing export/quote behavior before choosing an oracle. S02's fresh
  module consumers will provide the next meaningful check of generated
  declarations; this slice's compile-only export observations do not replace it.
- The lead owns follow-up for the minimized pre-existing duplicate-field/case
  emission gap and the later human review of reader sugar. This record does
  not authorise either repair.
- Retain serialized build slots, task-local targets and exact freeze/delta
  review for the next slice. Their observed benefit here was avoiding artifact
  collisions and keeping tested input identity clear; effort/cost savings were
  not measured.

No framework change or model reassignment is proposed from this one slice.
Revisit these watch items at the next relevant close, including contrary
evidence and any follow-up that has not yet been tried.
