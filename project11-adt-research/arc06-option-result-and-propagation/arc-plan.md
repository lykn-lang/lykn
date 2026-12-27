---
project: project11-adt-research
arc: arc06-option-result-and-propagation
status: active
version: "0.6"
planned-release: null
related: [project03-language-evolution, project07-core-library-research, project15-named-options-and-filesystem, project21-functional-composition]
---

# Option, Result and structured propagation

2026-12-27. [Applied review](../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/source-review.md) resolves the helper question.
Drop `and-then-with`. Revisit the checked constructor and nominal
payload cases after compiler delivery. Keep the remaining S01 decisions open.

2026-12-23. Pause the next design step for [Project21](../../project21-functional-composition/project-plan.md).
Duncan placed `and-then-with` on hold. Compare adapting a stage's
failure before `and-then` with a specialized helper. Bring back an
idiomatic, typed example and any compiler limits. Preserve the
[walkthrough](slice01-local-result-design/artifacts/option-walkthrough.md)
and decisions on Option defaults, qualified constructors, value-first
helpers and composable errors. No new overload, protocol or S02 opening.

2026-12-23. [S01 review](slice01-local-result-design/cdc-verification.md)
is ready. [A/B/C](slice01-local-result-design/artifacts/contract.md)
await Duncan. R2 must address actual source returns and checked exits
before a propagation proof. No subsequent assignment is open.

[Slice 01](slice01-local-result-design/slice-plan.md) starts from
[Arc05 promotion](../arc05-parametric-callables-and-modules/promotion.md).
Duncan authorized Autonomous Mode through S01 only. OpenAI Luna 6
High CC owns the private local trial. OpenAI Sol 6.1 High CDC reviews
independently. The coordinator owns integration, prelude reproduction,
the contract and verification of the retained packet. No compiler,
package or Book changes, external publication or S02 implementation.
Keep the API, protocol and sequencing decisions with Duncan.

Compose the optional Option and Result library surface with the accepted
parametric type system and reliable Result propagation, using actual
filesystem and decoder consumers to establish idiomatic Lykn source.
The existing Arc02 [library proposal](../artifacts/option-result-api-proposal.md)
owns the starting API design and comparison evidence. Its choices remain
proposals to settle at the appropriate gate. The earlier
[DD-17 design](../../project01-mvp/arc03-surface-language/artifacts/design/06-final/0022-dd-17-type-match-algebraic-data-types-and-pattern-matching.md#option-and-result--stdlib-with-compiler-recognition)
records a future Rust-style `(try! expr)` form. The current opt-in core
library direction governs library delivery.

## Candidate slices and dependency order

| Slice | Usable result | Dependencies |
| --- | --- | --- |
| S01 private API and concrete local propagation design | Use actual named local Result families and existing matching/guard support to evaluate pure mapping, sequencing and a failure-preserving read pipeline. Settle the recognition mechanism, propagation target, error identity and unknown/foreign behavior. | Arc02 API proposal, current local qualified ADTs; may proceed beside Arcs03–05 |
| S02 bounded local propagation compiler proof | Deliver reviewed local `try!` semantics in specifically admitted positions. Reproduce the current value-match return/IIFE limitations and prove early return reaches the correct callable while preserving selected values and error identity. Cover checked/stripped, async, contracts and cleanup for admitted cases. | S01 approved propagation contract, applicable Project03 lexical completion/return and ADT contracts |
| S03 canonical optional Option/Result packages | Deliver the agreed reusable families and small functional API with matching nominal owner/module interfaces, checks and actual package/declaration consumers. Use parametric payload relationships for the typed public API. | Arc02 accepted API, Arcs04–05 for typed canonical API; relevant Project03 Arc06 delivery |
| S04 generic and imported propagation | Compose `try!` with real optional Result imports and the accepted error-type compatibility/conversion policy. Verify distinct success types and preserved error type or explicitly selected conversion; cover nested/admitted contexts with effect ordering and correct callable/cleanup behavior. | S02, S03, Arc05 type relationships |
| S05 consumer and authoring composition | Prove optional dependency behavior and an actual file/JSON decoder workflow using Project07 evidence. Compare idiomatic source, full result/error payloads and emitted behavior; paired Book/guide, independent review and operator code-shape feedback. | S03–04 and actual supported Project07 specimen |

A concrete local propagation proof is independent of a general parametric
type implementation; the final shared typed pipeline needs the relevant
Arcs04–05 guarantees. A separately authorized dynamic-payload experiment
must retain its actual limitations and avoid premature stable public ABI
or promises about static typing.

The first `try!` investigation should work with resolved owner/case facts
and an explicit protocol for Result-like values. Consider recognition and
error compatibility against real type evidence, rather than special-casing
case spellings. The expression is evaluated once; the success value flows
to the requested use, while a failure returns from the defined lexical
callable, preserving identity or applying an explicitly specified
conversion. Define how async results, return contracts, cleanup and macro
expansion interact. The early-return operation is a language control-flow
contract, distinct from parametric type inference.

The Project07 discussion on release 746202ca observed that a return inside
an initializer's match can emit invalid native JavaScript or return from
a public IIFE. A direct statement guard with pure value matches succeeded
on both compilers. Treat these as leads to reproduce and constrain at slice
entry; the planned proof is a new independent validation obligation.

The filesystem package remains an available host-error boundary; the
design must settle where expected filesystem/parse/validation failures
are translated into typed Result values while preserving underlying
context. Project07 retains production JSON/YAML library, separate
authoring, document fidelity and human acceptance work. Project03
receives compiler delivery, and optional package delivery receives a
separately scoped source assignment after API approval.

## Propagation contract

S01 freezes the following matrix using a concrete local Result and an
explicit-match control. S02 exercises admitted positions on native and
Public compilers, checked and stripped. Reject unsupported positions with
a source diagnostic. Repeat with actual imported generic results in S04.

| Situation | Observable requirement |
| --- | --- |
| Ok and Err | Evaluate the operand once. Extract the success once. On failure skip later effects and preserve the original error payload and cause. Specify wrapper identity separately. |
| Nested function, binding initializer, value match or macro | Target the lexically enclosing source callable. Reproduce the suspected invalid output and generated-IIFE return first. Distinguish generated scopes from a user callback. |
| Async | Explicitly await a promised Result. A rejected promise remains an exception unless an adapter deliberately translates it. |
| Cleanup and contracts | Trace applicable finally blocks exactly once in order and check the enclosing callable's return and postcondition policy for both exits, including a failing contract. |
| Type change | Allow a different success type on the enclosing return. Require the same error type or an explicit mapping before propagation. Reject implicit conversion. |
| Lookalikes and exceptions | Reject unrelated owners with Ok and Err cases, copied objects and unproved dynamic inputs. Preserve unexpected callback exceptions and ordinary catch behavior. |

S01 records how the protocol opts a resolved owner into propagation without
reserving a source name. Keep explicit matching and the synchronous library
API usable independently of `try!`. Record Arc02 API approval after the
private trial and before S03. Imported matching and propagation consume
[PG-06 and PG-07](../arc05-parametric-callables-and-modules/ledger.md).

## Prelude migration

S01 replays [D-2612-SOME](../arc01-adt-capability-audit/slice01-current-support/artifacts/deferred-work.md#runtime-constructor-reproduction-from-slice-26)
on the refreshed release. Native [registration](https://github.com/lykn-lang/lykn/blob/746202caef35ea18e27a3a20d7bff6b9fd4a3076/crates/lykn-lang/src/analysis/prelude.rs)
alone supplies no runtime constructors. Inventory bare names, user-defined
families, shadowing, diagnostics, examples and docs across both compilers.
S03 coordinates the Project03 retirement of implicit prelude assumptions
with the real optional packages. Prove imports work, missing imports have
actionable diagnostics, local names still work and each package can be
used without loading the other. Re-run the original program and its migrated
counterpart. Retain the discovery until its own regression is verified.

## Reference application

Preserve [Project07 AT-01](../../project07-core-library-research/arc02-lykn-authoring-evidence/slice02-json-files-and-modules/closing-report.md)
as the unchanged file control. Its 66/66 result belongs to the recorded
pin. Re-run the relevant cases on the candidate alongside the typed version
using [Project15's staged filesystem macros](../../project15-named-options-and-filesystem/arc04-handoff-and-composition/slice04-composition-handoff/project07-handoff.md).
Keep host errors at the existing boundary. Narrow adapters translate expected
failures at the operation that understands them. For a configuration reader,
use the following contract notation before choosing Lykn syntax.

| Step | Result before conversion | Application error case |
| --- | --- | --- |
| Read text | `Result<String, FileError>` | `ReadFailure(FileError)` |
| Parse JSON | `Result<JsonValue, ParseError>` | `ParseFailure(ParseError)` |
| Decode fields | `Result<Config, DecodeError>` | `DecodeFailure(DecodeError)` |
| Validate | `Result<Config, ValidationError>` | `ValidationFailure(ValidationError)` |

Use explicit error mapping into ConfigError before sequencing these steps.
Preserve the path, failing field and original cause where applicable.
Check absent, explicit null and invalid fields separately. In the file-edit
variant, preserve other keys, exercise successful replacement and explicit
write failure, and prove earlier failures leave the destination untouched.

Carry one example through exceptions, explicit matching, typed helpers and
propagation. Compare returned values, error payloads, skipped effects and
real file bytes for sync and async paths. Keep the original trial separate
from the new cases and retain Project07's human review. Teach each step as
it ships in Book Chapters 10, 13, 14 and 16 and the filesystem lesson,
with runnable examples, a corrected diagnostic and rendered review.

## Version history

- 2026-12-27 v0.6 — Drop the helper after the applied comparison.
- 2026-12-23 v0.5 — Hold the additional sequencing helper for the FP comparison.

- 2026-12-23 v0.4 — Record S01 controls and hold for API and completion decisions.

- 2026-12-23 v0.3 — Open the private local trial after Arc05 promotion.

- 2026-12-19 v0.2 — Specify lexical propagation tests, explicit conversion,
  prelude migration and the paired file and decoder application.

- 2026-12-19 v0.1 — Carry the original Option/Result proposal and historical
  `try!` idea into a staged typed-consumer capability at Duncan's request.
