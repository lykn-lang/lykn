# S03 CC execution

## Intake

Assignment `cc-prompt.md`, `slice-plan.md`, `ledger.md` and arc
`artifacts/offsets-and-scope.md` read in full. Source `codex/p21-a01-callbacks`
clean at 72d9a31c11f9f20fe49f2b92927ad72bfa254110. Book
`codex/p21-a01-book` clean at bce682b9. Planning is the active S03 open set.

The arc assignment, RF-03 opening, increment 3 and per-increment gates,
project design §2 and inventory scope, existing capability and execution
sections were consulted. Lead's 26 factory and 22 extra Surface generators and
their baseline logs were inspected. The existing invalid direct-write control
is independently blocked by frozen-outer protection and cannot alone establish
capture lifetime. Preserve a separate mutable alias control.

Guidance consulted includes source AGENTS, the collaboration framework's
roles/shared invariants, two-contributor workflow and autonomous mode,
project-management iteration routing, testing validation gates, Rust type
design TD-01/02, JS functions ID-06/09/10 and values ID-08, relevant language
and test guidance, source Lykn skill and Guide06/09. Native inspection covers
`parametric_construction.rs` TypeTerm, CallableSignature, FlowFacts, signature
collection, body checks, initializer, let, inline function and call inference,
and both named higher-order effect tests. JS inspection covers
`expander-core.js` type parsing, generic instantiation, lexical fact copies,
expression/callback inference, exact binding, applied functions and output
registration. Existing `test/forms/parametric-callables.test.js` supplies
the Public/browser preservation patterns. No product changes at intake.

## Contract readback

RC-01–04 require definition proof of exact returned signatures, propagation
through direct, stored, aliased and computed calls, and checking normal arms
and ordinary annotated returns. `TypeTerm::Function` and owner-qualified
`CallableParameter` provide existing proof terms. A parsed annotation alone
cannot supply evidence. JS `parseType`, `instantiateCall`, `inferExpression`
and `checkExactFunction` are the existing proof paths. Isolate speculative
lexical state and preserve effect invalidation. Each generic factory call gets
one fixed instance. Definition proof and captured-value lifetime differ, so
require scalar number/string/boolean capture evidence and reject mutable alias
instances. Keep the existing opaque-effect tests unchanged. An arbitrary
number can be infinite, and a runtime finite guard does not refine it. Preserve
broad guard behavior, module capture and terminal emitter controls with
separate dispositions. No arithmetic, grammar, import authority or emitter
expansion. Source/tests and task Cargo/stage are owned until freeze. Teaching
starts after compiler stabilization and notice to CDC. No Git mutations or
release writes. Lead owns full gates, citations, pin/size and Book gates.

Substantive corrections 0/5 at intake. Evidence and attempts follow.

## Reading coverage and chronology

The required-full assignment, slice plan, ledger and offset contract were
loaded before product edits. Source AGENTS was read through its Git/safety and
compatibility-symlink ending. Lead `factories.lykn` and `extra.lykn` and their
base logs were loaded in full, including the 26/22 source populations.
Source was clean at the stated 72d9a31c and Book at bce682b9. The arc
Assignment (14–58), RF-03 opening, increment 3 and final gate paragraph
(179–200), design §2 (44–82), inventory Scope/What exists/Execution (6–69)
were consulted. The latter bounded extents were reloaded in the report audit
after freeze to recover output truncation.

Guidance coverage includes collaboration-framework engineering methodology
Roles and Shared Invariants (85–105), Two-Contributor Workflow (106 onward)
and Autonomous Mode (330 onward), project-management guide03 Per-slice open
set and Issuing and executing an iteration (149–239), testing guide03
Validation Gates in full, Rust routing/type-design TD-01/02, JS/Deno routing
and functions ID-06/09/10, values ID-08 and routed test/anti-pattern guidance.
Source Lykn skill Before You Do Anything, binding/type/function and CLI/Deno
sections and Guide06 ID-01, Store one exact callback signature, ID-06/09/10/14
and Guide09 anti-patterns were consulted. The Guide06 ID-09 and skill function
sections were reloaded for teaching. Source inspection covered TypeTerm,
CallableSignature, FlowFacts, signature collection, body/return checks,
initializer, let, inline and generic/named/direct calls, flow branches and
stored-use traversal in `parametric_construction.rs`; JS parseType,
instantiateCall, copyFactEnv, inferExpression, checkExactFunction,
parseAppliedFunction, rigid verification and output registration in
`expander-core.js`; existing native named opaque-effect tests and
`test/forms/parametric-callables.test.js`. Nested rigid lowering required
inspection of emitter context, forms and type checks.

Book AGENTS and chapter7/4 and 8 were read in full after compiler stabilization
and before teaching edits. Iteration01 was read during initial implementation
before the affected repair. Iteration02 was issued after live narrowing
guidance and read after the corresponding source changes. Its reviewed.log,
original.lykn and diagnostics logs were inspected during the report audit.
The 26 historical differences are the grouped prior/preview diagnostics in
`target/p21-lead/s03/preview2/diagnostics*.log`: typed-mismatch, wrong-output,
typed-return, original, host-to-string, context-wrong, wrong-context,
wrong-result and wrong-result-near, unused-bad and unused-bad-near, and
any/result, across the routes listed in reviewed.log. Narrowing restores
ordinary callback diagnostics and the old applied-ADT neighbor admission.
The typed-return diagnostic changes belong to the newly supported precise
return profile. Lead preview3 reports 2,106 unchanged, four intended
generic-return successes and two typed-return diagnostic changes of 2,112.
This is lead evidence, awaiting final-source independent reconciliation.

## Implementation and retained attempts

Correction count **1/5**, iteration02. Iteration01 supplemented the initial
implementation before any candidate was returned. The early JS result
context and native generic-neighbor exemption were narrowed as directed.
Scoped native rigid preservation applies only during returned-closure proof.
Instantiation checks scalar capture lifetime, including named and exact
specialization paths. Native computed calls reuse the positional argument
checker. Normal return arms and local result evidence are checked. JS retains
proved callable values across opaque effects while invalidating mutable facts,
checks construction-time effects separately from deferred closure bodies,
and lowers rigid nested parameter annotations without suppressing later
nominal guards. The emitter context is restored after each generic function.

Raw logs live under task `target/p21-cc/s03/`. Initial `red-native.log`
rejected generic return proof; `red-js.log` rejected the return list. An initial
red-native log redirection failed because the task directory did not exist;
the directory was then created. Native attempt01 exposed the top-level
computed-call path. Attempt02 failed the embedded freshness build guard.
Attempt03 exposed generic-neighbor admission. Attempt04 passed the first
test, and attempts05–06 passed expanded tests. JS attempt01 used an old build
stage, attempt02 exposed a runtime `A` assertion in native/JS rigid lowering,
attempt03–04 passed focused tests, attempt05 exposed opaque classification of
an exact local bind, and attempt06 passed 26 tests. Build02 failed the stale
embedded mirror guard, followed by refresh02 and build03. Final01 JS failed
the new greeter diagnostic assertion; returned-factory argument errors now
identify expected and actual types. Final02 passed 27 tests. Earlier CLI
keep.js failed at runtime on the unlowered A guard, while keep-fixed.js
printed 42. Existing failed logs and outputs remain in task scratch.

## Proposed evidence by row

| Row | CC evidence |
| --- | --- |
| RC-01 | Native focused tests and JS returned-closure tests, plus factories/fixed, plain, explicit, alias, fresh and ordinary routes in `routes03.log`. 42/5 and local exact return work. `lifetime/call-once` is accepted on native but conservatively rejected on JS for body mutation. The product test instead evaluates a counter in the factory argument once and proves 42/5/1. |
| RC-02 | capture/keep, independent number/text/boolean/zero/false, conflicting fixed instances, wrong rigid literal/B/let shadow and mutable alias rejection. `capture/held` rejects stable-scalar lifetime; `capture/alias` independently fails frozen-outer direct-write policy and is not credited as lifetime proof. |
| RC-03 | Wrong input/arity, ordinary result, computed/skipped calls and both normal return arms are covered in native and Public/browser product tests and `routes03.log`. Wrong factory argument tested with greeter. Broad and erased values remain unproved. |
| RC-04 | `lifetime/finite` produces 42/Infinity on all routes. Arbitrary/Infinity and guarded precise factories reject. Broad guarded runtime behavior remains a separate control. Module-level capture remains unproved. Native explicit-terminal source emits invalid JS in the NE-C05 witness; Public/browser reject construction. No emitter expansion for that terminal path. `compose/returned` remains an unsupported JS factory-chain exploration. Existing higher-order opaque effect tests passed unchanged. |
| RC-05 | Added runnable `examples/surface/returned-closures.lykn`, Guide06 ID-09 and skill guidance, and Book chapter7/4 exact and generic examples. Existing broad/stateful teaching retained. Fresh four-route example output is `42 5` then `42 tea 42`. Book fences/render gates remain lead-owned. |
| RC-06 | Fresh formatted source, embedded/public/staged mirror and debug CLI identities below. Lead owns full make check, committed citations, pin/size, historical composition and Book gates. CDC independent review and final disposition remain open. |

The Surface observer `target/p21-cc/s03/observe.lykn` ran 81 inputs × 4 routes
in routes03.log, with per-family observations and emitted programs under
`routes03/`. The first two runs reused `routes/` outputs, so only their logs
retain those earlier observations. The third run used a distinct directory.
Native checked and stripped explicit-terminal witnesses compile but fail at
runtime, as noted above. Public/browser mean compiler APIs executed in Deno.

## Final checks and freeze

- `cargo fmt --all` and `cargo fmt --all -- --check` passed (fmt02 and
  fmt-check02). `cargo test -p lykn-lang analysis::parametric_construction`
  passed 90 tests, zero failures, in native-focused01.log.
- `cargo build -p lykn-cli` passed in build07.log. After
  `make refresh-embedded-compiler` refresh07, fresh `lykn build`,
  `lykn build --browser` and `lykn dist` passed in build-packages08,
  browser08 and dist08 logs. Browser build reported the existing astring
  export-condition warnings. `deno test --config project.json -A
  test/forms/parametric-callables.test.js` passed 27/27 in js-final02.log.
- Public, embedded, build and dist expander SHA256
  `47466f81b3a743e7718d6ea0156e42d3cf49bccf511e8dbd7b1ed24c6248f500`.
  Debug CLI SHA256
  `c66f8acfe8d11a055f3aaeba1b353a25accd9d6ad543771c15a4c1575d01f6c0`.
- Tracked source diff SHA256
  `5719220a5a733446ce9d12d3e2a9aca3d75de87cae9a7c643595df5db4b0dc12`.
  New untracked example SHA256
  `4d1ab80f0f7824df2e67a547c72bc0b70784fb16fd2a10125750768592b0f32c`.
  Book tracked diff SHA256
  `c51473c10c29490073c36a82fdccf27145057e485545d8fdf96c41eafad40207`.
  Book chapter SHA256
  `b5b70f51e9df4e8ab0ec60dc82ba35e47b8e28b9e12421b9f60452fdd2081c55`.
  `git diff --check` passed in both worktrees.
- Source changes are the native analysis, emitter context/forms/type_checks,
  public and embedded expander-core, existing JS test, Guide06, skill and
  new example. Book changes are solely `src/part2/chapter7/4-closures.md`.
  No Git mutations were performed. Source, Book, Cargo and stage are frozen.
  The shared build window was returned to lead; no task processes remain.
  No subsequent source edits or builds are authorized without reopening.
