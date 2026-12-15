# S10 delivery 09, generator formal mechanism proof

Execute this evidence assignment for Project03 Arc04 Slice10 in Autonomous
Mode. Its predecessor is [delivery 08](cc-prompt-iteration08.md). The Operator
selected Luna 6 High as CC and Sol 6.1 High as CDC and independent reviewer.
Return to the existing CDC. You are not alone in either repository. Preserve
other contributors' edits and do not revert, integrate or publish their work.

## Current state and endpoint

Use the assigned source home
`/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering`, branch
`codex/adt-typed-boundaries-11`, at
`70db112d703b360a7735f8223c42ad25c674974b`. This is D08 rebased onto verified
release `425d4c2df79e53575da2cf8b1f9bf7b359b9fb95`. Root independently found
patch equivalence and passed canonical `make check` on both states. The
[resumption record](artifacts/resumption-2026-12-15.md) retains the chronology.
The task branch is local. The published D08 branch remains intact.

TB-01 is accepted. TB-02 remains open for generators and typed selectors
reached through array iteration. This pass resolves the generator mechanism
before enabling product lowering. It does not close TB-02. TB-03 through
TB-05, the paired Book delivery and the final S10 handoff remain required.
Do not begin S11 or alter the accepted simple-multi default/rest boundary.

Source and Book tracked files are read-only in this assignment. The dedicated
Book home is `/private/tmp/lykn-p03-a04-s10-book`, branch
`codex/p03-a04-s10-typed-boundaries-book`, at
`72fd7b4bc17d4e20dd3f64506e1175c0ae128fd7`. Do not edit it yet.

## Required reading and intake

Load the following before dependent work. Record complete extents and the
contract readback in `target/s10-generator-proof/intake.md`. Recover truncated
reads in contiguous chunks. A hash or heading scan is not a full read.

1. Required-full, this prompt, [slice plan](slice-plan.md), [ledger](ledger.md),
   [formal proof](artifacts/formal-parameter-proof.md),
   [ordinary design](artifacts/ordinary-formal-lowering-design.md) and
   [D08 delivery](artifacts/async-catch-function-delivery.md).
2. Required-full, assigned source `AGENTS.md` and `docs/philosophy.md`.
   Required-section, source `skills/lykn/SKILL.md` through its document
   selection guide, then Functions, Generators, Async & Concurrency and
   Kernel vs Surface. Read `docs/guides/06-functions-closures.md` ID-02a,
   ID-05 and ID-06, `docs/guides/07-async-concurrency.md` ID-20, and
   `docs/guides/09-anti-patterns.md` ID-30 through ID-32. These distinguish
   ordinary authoring guidance from low-level compiler preservation tests.
3. Required-section, installed collaboration-framework v3.2.0 component
   routing, project-management iteration preservation and execution,
   engineering-methods implementation prompt authoring, testing discipline,
   and work-verification independent verification. Resolve named skills
   through the installed catalog. Load rust-guidelines and its relevant
   anti-pattern sections for any Rust inspection. Load
   javascript-deno-guidelines and Functions/Closures ID-05, ID-06,
   ID-12 through ID-14. Generator identity, live binding, TDZ and hoist
   environments are preservation constraints, not merely style choices.
4. Required-section, native `emitter/forms.rs` preparation, projection
   eligibility, `stage_ordinary_callable`, `emit_genfunc_single` and
   `emit_genfn_expr`. Inspect the associated callable regions and binding
   ownership in `emitter/runtime_names.rs`. Public equivalents are
   `surface-helpers.js` selector marks, `stageOrdinaryFormals`,
   `stageCallable`, `bodyVarCopies` and `ownBodyHoistPlan`, the classifier's
   GenFunc/GenFn emission, `compiler.js` object binding writer and
   `binding-projection.js` actual callable occurrence facts. Inspect the
   corresponding ordinary/async formal tests and CLI contract fixture.
5. Required-data, the exact D02 archive named in the formal proof. Inspect
   `root/stage-form.lyk`, `root/stage-key.lyk`, `root/generate-stage.lykn`,
   `root/run-stage.lykn` and `sol/review.md`. The review expressly limits
   the earlier mechanism claim. Extract only into ignored target. Existing
   archived JavaScript is historical generated evidence, not permission to
   author JavaScript research logic or run Python.
6. Required-section, ECMAScript 2026 generator and async-generator
   EvaluateBody, FunctionDeclarationInstantiation, array BindingInitialization
   and IteratorBindingInitialization. Use the actual specification at
   `https://tc39.es/ecma262/2026/multipage/ecmascript-language-functions-and-classes.html`
   and `https://tc39.es/ecma262/2026/multipage/syntax-directed-operations.html`.
   Keep algorithm references with the evidence.

Readback must explain call versus resume, selected value versus an outer
same-spelled variable, source parameter bindings versus body copies, source
arity/rest, unopened cancellation and iterator close. Send the readback and
any contradiction promptly. Once coherent, continue under this assignment.

## Binding contract and bounded question

The existing native generator route initializes its formal pattern at call,
then checks at resume. Its nested parent check can miss the selected value.
The public generator currently checks an unrelated outer variable in the
discriminating witness. Neither is the desired outcome. A valid selected
object must yield 7. An invalid selected string must produce the appropriate
selected-value TypeError at resume, without entering the body. Both calls
must already have observed `get:child`, `default`, `caller` in that order.
Native stripped emission retains eager initialization and yields 7 for the
invalid value with checks removed. Do not move initialization into the body.

The agreed question is whether the D02 call-time computed rest-object
mechanism can support an owned production representation while retaining
the original ordinary or async generator and its source binding semantics.
This is one proof pass, limited to at most two concrete constructions derived
from the existing mechanism and actual scope facts. Stop when one sound
construction and its limits are established, or a concrete failed invariant
requires a different design. Do not build a general walker, effect system,
iterator implementation, parser, runtime library or compiler research CLI.

Recommended first construction is the D02 own-`length` computed key on the
fresh rest array, with per-call retained initialization state. It is only a
candidate. Explain exactly where real source bindings live and how the
original generator body observes their current values. Do not accept blind
parameter copies. If a construction requires occurrence rewriting, identify
the existing native and public ownership facts and the exact missing seam.
Do not silently implement that seam in this evidence assignment.

Keep the original callable kind, generator object/prototype, receiver,
argument observations and signature length. A source rest parameter retains
its source values without compiler sentinels. An initialization error throws
at call with the original object identity. A guard failure occurs only on
resume. Returning an unopened iterator runs neither guard nor body.
Reverse resumption of two calls must not mix their values or closures.

A separate inner generator and `yield*` must not be accepted merely because
it yields the same values. Such a construction can add observable prototype
dispatch and async adoption. Likewise a missing sentinel property can invoke
an inherited getter. The D02 own-`length` access avoids that specific missing
property lookup. Name these invariants and use one discriminating real
prototype observation if a proposed construction introduces such dispatch.
Do not enlarge this pass into every possible prototype mutation.

For iterator crossing, retain the separate open obligation. Ground the next
production recipe in one partial-close and one abrupt nested-selection trace
using a real iterable authored in Lykn. Observe actual `next`, `value` and
`return` order and thrown identity. Do not manually reproduce the protocol
as the evidence oracle or infer correctness from an adjacent object path.

## Execution and evidence

Use real source fixtures and compiler APIs. Existing `read`, `compile-expr`,
the actual ESTree output and the pinned `astring` generator may construct a
mechanism witness from Lykn, as in D02. This does not establish production
integration. Distinguish source compilation, representation construction,
runtime mechanism evidence and later product acceptance.

First replay the named and anonymous source baseline on the exact composed
native CLI and actual public Source route. Root's independent fixture is
`/private/tmp/lykn-s10-root-review/target/generator-formal-projection.lykn`.
Copy inputs into your own target area and do not mutate root evidence.
Use separately observed expected traces rather than deriving expectations
from the candidate output. Retain the actual native checked/stripped and
public generated outputs and errors. Browser integration remains a required
production gate when lowering is enabled, not a claim of this isolated proof.

Then exercise the construction through real Deno. Include named and anonymous
ordinary generators and the supported async wrapper, earlier/later defaults
and TDZ, live binding versus body-var copy, original rest and arity, getter
exception identity, first-resume failure, unopened return and reverse resume.
Use a compact set of combined fixtures with exact labeled observations.
Record a genuine failure as a failure and explain its affected obligation.
If the mechanism needs unavailable source facts or a consequential language
choice, hold only that dependent work and return the exact decision.

Keep all generated output and reports in `target/s10-generator-proof/`.
Use the real pinned Deno 2.9.6 at
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` and the source worktree's existing
isolated caches. Quote PATH expansion. Preserve failed attempts and actual
command exits. Do not run another full make check for unchanged product
source. Root's two canonical preflights remain attributed baseline evidence.

Use Lykn for every new research helper, script, orchestration, validator,
JSON/evidence processing and command-construction operation. Native shell
is limited to direct invocation and simple filesystem lifecycle. No Python
execution is permitted. Do not substitute Ruby, Fennel, handwritten
JavaScript/Node or a Rust research harness. Add no dependency and create no
fake CLI, mock service or second implementation.

## Return and next gate

Return the exact source and binary pins, intake/readback path, helper and
fixture paths/hashes, commands/exits, observation denominators, failures,
and a compact proposed production recipe with explicit supported/held forms.
Write the proposed report at `target/s10-generator-proof/delivery09.md`.
CDC will preserve the useful Lykn inputs and concise receipt in this slice's
artifacts and independently reproduce the mechanism before issuing a new
numbered implementation prompt. Do not commit source or Book, mutate their
tracked files, or enable product diagnostics or lowering in this pass.

Author readiness records a source-grounded evidence assignment. The ordinary
body arrow cannot contain yield, and a plain extension of its branch would
change initialization timing. The remaining mechanism claim is deliberately
unaccepted. The Operator agreed to this evidence-first step within TB-02.
