# S01 current types — independent CDC verification

2026-12-19. Status: accepted as a bounded baseline audit and S02 contract
handoff, using the CC return and independent evidence reconciled below.
Assigned reviewer: Sol CDC. The Luna CC research context and arbiter
are distinct from this reviewer. This receipt concerns only release
`746202caef35ea18e27a3a20d7bff6b9fd4a3076` and Book `33abd069`.
The private S13 compiler is excluded from every S01 observation below.

## Inputs and method

**Integration note.** Scratch names below describe the original runs.
The tracked [fixtures](artifacts/fixtures), [matrix](artifacts/replay-baseline.lykn),
[isolation controls](artifacts/s25-isolate.lykn), [file replay](artifacts/file-replay.md)
and [CC proposal](artifacts/cc-return.md) provide reusable evidence.
The [integrated report](closing-report.md) records the final disposition.
The scratch logs are unnecessary for replay.

Read planning `db9f402b`, both S01 and S13 assignments/ledgers, Project11's
parametric contract, exhaustiveness and Option/Result proposals, Arc06
application, Arc01 current-support/Some records and original AT-01 source.
Source inspection and execution use an independent `git archive 746202ca`
under `sol/source`. The actual CLI is the arbiter-provided pinned release
binary, SHA-256 `9fb491ddf1fce24d1b918733284d8d7154d08668b19591f9789d1923dd8f6f1d`.
Deno is 2.9.6, SHA-256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
The native workspace builder produced the actual local `@lykn/consl` and
maintained Public compiler inputs. Tests use that real package, not a logger
substitute. All authored research/orchestration logic is Lykn; no Python,
handwritten JavaScript logic, fake substrate, generated-source edits or new
dependencies were used.

The independent matrix source is `replay-baseline.lykn`; its actual
executable/argument/status/stdout/stderr receipts are in `target/current`.
Original sources copied from the CC are retained under `baseline-cases`,
separately from later changed CC copies. The matrix directly invokes the real
CLI and strict `lykn(source)` API. Public stripping is not claimed: this
maintained API exposes strictness, not the native strip CLI policy.

## Current guarantees by route

| Witness | Native checked | Native stripped | Strict Public |
| --- | --- | --- | --- |
| Qualified construction, alias and complete open match | Compiles/runs | Compiles/runs | Compiles/runs |
| Wrong constructor arity | Check/compile reject: expects 1, got 0 | Compile rejects identically | Compile rejects identically |
| Uncalled wrong-return body | Check/compile/run succeed | Succeeds | Compiles/runs |
| Same wrong-return body called | Compiles, then return TypeError | Executes without return guard | Compiles, then return TypeError |
| Incomplete direct-root bound/alias match | Check/compile reject missing Beta | Compile rejects | Compiles; selected Alpha runs |
| Same Public match selecting Beta | Native rejects before emission | Native rejects | Compiles, then defensive unmatched Error |
| Typed callback with string formal invoked with number | Compiles, then callback argument TypeError | Executes and prints 6 | Compiles, then callback argument TypeError |
| Payload changed by ordinary set! | Match returns `mutated` | Same | Same |
| Helper imported from a separate emitted module | Structural consumer prints `alpha:23` | Not separately rerun by this reviewer | Structural consumer prints `alpha:23` |
| Decoder absence/null/invalid/success | Four distinct expected labels | Same labels | Same labels |

The decoder outputs `rejected:missing`, `rejected:null`, `rejected:invalid`
and `decoded:ok`. These are actual local decoder results; they establish
neither a shipped generic Result API nor an automatic error conversion policy.

For the module control, the producer exports a nominal Choice and an ordinary
helper returning `:any`; the actual consumer imports the helper, uses a
structural match with an explicit fallback and executes across ESM. The
generated declaration says `produce(): unknown`. This establishes usable
runtime value delivery and an honest declaration boundary, not imported ADT
metadata or a statically proved helper-result family.

## S25 scope isolation

The apparently inconsistent native alias result was treated as a possible
serious issue and expansion/closure paused. Nine independent sources varied
the enclosing call, the import and fresh/bound/alias subject independently.
All 27 native check/checked-compile/stripped-compile observations matched:

* Fresh fielded constructor subjects reject the missing case at root and
  inside `console:log`.
* Bound and immutable-alias subjects reject at the direct root, but are
  accepted as call arguments.
* Adding the consl import or changing the enclosing call to `consl:log`
  changes neither decision.

This is S25's accepted boundary, not a regression. Its plan lines 202–215
retains the legacy pattern-derived direct-root policy without applying it
recursively to unproved nested subjects. Lines 250–255 explicitly defer
aliases/bound results and broader subject provenance. Root alias rejection
must therefore not be described as proof of alias membership. The original
inputs, every command/result and asserted expected exit are preserved in
`s25-isolate.lykn` and `target/s25-isolation`. The arbiter reviewed the same
scope boundary and authorized continuation without fixes or expanded scope.

## Foreign mutation and validation

`baseline-cases/foreign-mutation.lykn` is compiled unchanged to an actual
JavaScript ESM exporting a mutator. A separate Lykn consumer imports that JS
and passes it a number-bearing nominal case. The JS overwrites its writable
payload with a string. Checked native and strict Public print
`foreign-field string` then catch TypeError at the later local named-type
boundary. Native stripped output prints `foreign-field string` and
`unguarded foreign`. No handwritten/edited generated JS is used.

Mutation itself is not guarded. Revalidation at a checked boundary can detect
the bad payload. This is separate from static alias invalidation, invariant
generic containers and any future decision to recover a payload fact after
validation. Runtime owner-family identity is also distinct from the future
static type arguments: the current nominal token does not encode them.

## Exact prelude and application controls

The historical example was retrieved unchanged by `git show
57182213:examples/surface/data-types.lykn`; SHA-256
`917e691bffd9e08e6368050a2701cffa74d159b6c0e4ac03491cc62499870176`.
On the current release native check and both native compile modes reject
before emission: five explicit-`:any` matches lack fallbacks. Strict Public
compiles that exact source and, using the real local consl, throws
`ReferenceError: Some is not defined` at its first Some application. This is
not relabelled as a new native reproduction of the old historical runtime.

A separate minimal native control prints four `undefined` typeof results and
then throws the same Some ReferenceError. It isolates missing runtime
bindings from the original example's earlier native diagnostics. The current
release example, with explicit local qualified Option/Result declarations,
runs successfully with real consl and prints the expected 14-line trace.

Exact original final AT-01 source SHA-256 is
`af504459e9265bf1466833c174b3f64937cb690698d3867ad7da002943a58e17`.
Independent native checked, native stripped and strict Public compilation
each passed three real-file operations: successful replacement increments
4 to 5 while preserving another nested key and source bytes; malformed JSON
raises a chained SyntaxError and preserves the destination sentinel; a missing
file raises a chained NotFound and preserves that sentinel. These 9 operations
are captured by `replay-at01.lykn` and `target/at01/*.log`. The old 66-case
matrix remains historical and is not claimed as rerun.

## Documentation and receiving boundaries

The source map consulted includes native analysis/prelude.rs, analysis/mod.rs,
analysis/match_check.rs and match_subject.rs; local owner facts; emitter
guards and dts.rs; and Public mod.js, surface-type-context.js,
surface-helpers.js and maintained compiler.js. Prelude registration supplies
analysis metadata, not runtime bindings. The actual Public entry reads,
strictly expands and writes Source; it does not run the native S25 checker.

Guide 05 line 74 promises compile-time return-value checking, but the same
guide's rationale describes an inserted runtime check. The uncalled/called
controls distinguish those claims: the present boundary is runtime checking,
not an abstract-body static guarantee. This is the existing D-2611-RTCK,
not a newly opened finding. Guide 05 explicitly postpones
parametric types and uses `:any` for generic-like behavior. The exported
helper's `unknown` declaration also does not preserve a generic relationship.

At Book `33abd069`, Chapter 10 §8 still promises automatic `lykn/core`
Option/Result imports; the exact prelude controls contradict that promise.
Chapter 10 §7's bounded native/fresh-subject language and alias exclusion are
consistent with the S25 isolation, even though direct-root legacy diagnostics
can reject an unproved alias. Do not correct that distinction away in prose.
Guides 03/05/19 and the file/decoder lessons remain paired-delivery inputs.

Receiving owners remain Project03 for compiler/type/interface delivery;
Project11 Arc03 S02–04 for the parametric contract and receiving scopes;
Project11 Arc06 RP-07/08 for prelude and file/decoder migration; Project07 for
the original AT-01/application/authoring evidence and human review; and the
Book/guide delivery gates recorded by those owners. Public exhaustiveness and
trusted helper-result closure retain their existing explicit implementation
owners. No new syntax, optional package, release, library or Book edit is
selected by this audit.

## CC return reconciliation and future contract inventory

Read the complete actual Luna return at
`baseline/target/return/closing-report.md`, including its intake, four-row
disposition, source map, commands, exact original controls, notation, receiving
owners and limitations. Inspected its actual returned Lykn inputs and emitted
module/callback outputs. The seven-witness Public claims in that return remain
separate from this reviewer's larger directly executed matrix; the passing
13-test existing Public suite is not used as a substitute for negative probes.

The future notation correctly distinguishes `identity<A>(x:A)->A` from the
constant-42 body even when uncalled; fresh instantiation per call; map's
changed success and preserved error relationship; map-error's dual;
and-then's compatible error/family return; and fold's common result and
selected-callback behavior. It retains Some/None/Ok/Err missing-argument
contexts without silent `:any`, invariant mutable containers, erased type
arguments, family-only runtime tokens and a trusted helper-result obligation.
These are contract expectations, not a selected Lykn grammar or proof that
the current compiler enforces those relationships. Later slices still decide
the detailed return/argument/join/explicit inference policy.

Two CC narrative corrections were requested and also supplied directly to the
arbiter for integration. Luna corrected the same return, and this reviewer
read back the corrected passages before acceptance. Guide 03 ID-25 declares local Option at
line 713 and uses qualified Option:Some/None at lines 717 and 721–722; it is
not a current unqualified prelude-call discrepancy. The concrete automatic
runtime-import error is in Book Chapter 10 §8. Guide 05 ID-02's incorrect
timing claim is specifically D-2611-RTCK. The logged wrong-return source is
`wrong-return-call-logged.lykn`, emitted as `logs/wrong-return-call-stripped.js`;
it must be distinguished from the original unlogged call fixture. These
corrections change no runtime observation or source. This independent record
retains the distinction from the initial inaccurate CC wording.

## Final row disposition

Four opening rows equal four reviewed rows. Recommend the following canonical
dispositions after the arbiter retains the actual evidence and corrections:

| Row | Verdict | Independently reproduced or reconciled basis |
| --- | --- | --- |
| CW-01 | done / reproduced | Native checked/stripped and actual strict Public matrix, arity, returns, callback, matching/root-position limits, emitted JS/DTS and real helper ESM |
| CW-02 | done / reproduced and reconciled | Runtime counterexamples discriminate current guarantees; complete future relationship inventory reviewed as contract notation, with no generic syntax selected |
| CW-03 | done / reproduced | Exact historical Some source plus isolated prelude/current example, original unchanged AT-01 across three routes, actual file sentinel controls and decoder outcomes |
| CW-04 | done / reproduced and reconciled | Pinned Book/guide statements, corrected D-2611-RTCK and prelude attribution, source/owner map, S25 independent isolation and usable S02 receiving handoff |

No implementation, Book edit, promotion or push occurred. S02 is a contract
discussion handoff, not automatically opened execution. The broader Arc03
contract and Project03 receiving implementation gates remain open. This
review accepts evidence capture and honest limitations; it does not accept
the future parametric design or close its implementation obligations.
