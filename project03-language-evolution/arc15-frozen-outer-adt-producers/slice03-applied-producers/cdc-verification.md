# Independent F1.3 verification

**PASS for the applied producer and staged composition scope.** No blocking
finding remains in this independent replay. Reviewer context `/root/f13_cdc`
made no compiler or Book edits/builds. Full compiler/Book/classic/in-app gates
are root-owned and remain separately attributed below.

Compiler `51bc61c1399a39a6bac515b865c99489242cccda`; Book
`cbe9970732d2a6f570c2abfdf5af66794b8f5370`. Baseline compiler
`9ff3fcae3b6c2fdd9c71709a4d5db5c321b7e4cd`, Book
`f7a2d1e780018cc2c0931e9610ebbc56d0fae0ed`.
Actual final binary SHA-256
`0a82e5dce7ad762fa66296784a27c3e6444b7ed7fbbc86029cfc05182bdcfe32`.
Actual final config SHA-256
`395a34cd02282b0d3dce87a2cea5e61ccee95af0933a44421c83a28d9b6d0dea`.
Actual classic script SHA-256
`e92cf460346f819bdb7dffd5e0a9b8cb4b13db5dcd361babb2d8b22a527f0a9d`.
253 actual final/baseline/fixture files have identical before/after manifests,
including a final check after cross-slice execution. Product worktrees were
clean at the final check.

## Reproduced checks

| Check | Exact result |
| --- | --- |
| F1.2 original baseline, both labelled profiles and six routes | 34 sources; 408 observations; 92 executions; zero failures |
| Supplemental F1.2 baseline | Six sources; 72 observations; 26 executions; zero failures |
| Final original L2 matrix, both profiles and six routes | 408 observations; 184 executions; zero failures |
| Final supplemental composition controls | 72 observations; 38 executions; zero failures |
| Exact baseline regression comparison | 480 observations reconcile; all v1 emitted JS/runtime streams equal; original negative primary diagnostics unchanged on both admitted profiles |
| Same-process Public/browser cross-slice composition | 12 observations; ten runtime executions; zero failures |
| Input stability | All 253 files and complete inventory unchanged |

Six routes are native check, native checked emission, native stripped emission,
strict staged Public, strict staged browser API and non-strict Public. The
last is a distinct rejection/control lane, not credited as generic support.
Every successfully emitted program executes in a fresh real Deno process.
Native selected compilation uses the real stdout interface; config reads use
--no-lock. Raw executable, args, exit status and both streams are preserved.

The original source population is unmodified: 24 constructor/context cells
plus ten branch/ABI cases. Selection uses the actual primary defining owner.
Nested Option<Result> selects Option, while its diagnostic owner may be Result.
The Option/Other ABI case selects Option only. Ordinary no-owner control code
is replayed unchanged without inventing a producer selection.

Original ABI reflection remains accepted: Reflect.set prints `changed` in v1
and retains 42 in v2. It is a runtime operation. A separate direct `set!`
through a local alias succeeds in v1 and produces the targeted frozen-write
diagnostic on every strict native/Public/browser route in v2, including
stripped emission. The non-strict profile route rejects profile use explicitly.

Reflection before inner mutation proves outer freeze/extensibility, ordinary
prototype, exact field/tag/brand descriptors, erased key counts, one None
across applications, a fresh fielded identity and distinct owner tokens.
A mutable local Reading<number> remains the actual shared referent and can
change after outer inspection. Recursive List retains its actual tail and one
Nil across applications. A selected Option around Result freezes only Option;
the unselected Result slot still changes. None of these sources uses matching.

The same-process composition alternates ordinary generic, frozen generic,
monomorphic v2 explicit exports with a real ESM consumer, a generic export
failure, an ordinary generic default, and a final frozen generic. Both real
compiler APIs preserve the requested behavior and recover after the error.
The consumer imports actual v2 names and checks namespace/case/brand identity,
frozen runtime writes and successful referent mutation.

## Final source and emitted artifact review

The six-file compiler delta removes the monomorphic selection prohibition,
keeps direct/unambiguous declaration selection, and passes the selected
original occurrence through the existing generic-to-erased-form map before
runtime expansion. Existing L2 construction checking and the pre-lowering
known-write check remain in order. Native analysis adds an explicit generic
type-export hold even for already-classified inputs. No matching implementation,
runtime representation, package cleanup or public declaration emitter changed.
The embedded expander mirrors the source; the final staged expander compares
byte-for-byte with committed source.

Native/Public emitted ABI and recursive products contain one Option/Other/List
namespace per declaration and freeze completed selected cases before returning.
Generic application names do not become runtime T/E checks. Runtime reflection
and source execution, rather than code-string matching alone, establish freeze,
identity and shallow sharing.

Generic exports remain rejected. Original L2 negative primary messages are
compared exactly by emitter after removing only the native path/span wrapper.
Selected native export rejection permits the source-inspected explicit export
message as well as the earlier generic-owner escape message. Full raw location
and warning differences remain in the receipt; no location-parity claim follows.

## Scope reconciliation and external gates

The original construction population, erased applications, recursion, shared
references, writable controls, ordinary default behavior and real staged API
outputs are reproduced at the final pin. Root separately reports matching
workspace results, broader 71-source workspace/staged default replay, real
Node/Deno/strict-TS monomorphic consumers, generic package rejection without
output, exact Book checked/stripped examples and 13 fences, HTML/EPUB/in-app
review and a 97,959-byte gzip classic bundle whose bytes match the live browser.
Those are root-owned checks and are not relabelled as this context's execution.
Root subsequently attested final make check exit 0 at the exact compiler pin:
2,340 Rust tests/doctests, 1,859 JS/Lykn tests with 121 steps, and 495 language
documentation tests. Root also attested 80/80 classic-script cases, 13 §10.8
fences plus six prior Book fences, 15 Book-tool tests, valid HTML/EPUB and the
actual in-app console/render review. These complete root's separately owned
integration gate; this context's independent executed counts remain as above.

L3 matching, generic exports, imported generic proof, managed negotiation,
migration and release promotion remain with their explicit receiving gates.
This verification does not open L3 or authorize publication.

## Evidence and authoring corrections

The [raw receipts](artifacts/replay/receipts/) preserve the staged matrix,
comparison, composition and before/after files as gzip-compressed JSON.
The [independent protocol](artifacts/replay/matrix/protocol.md) names the
original scratch paths and exact oracles.
Original receipt SHA-256 is
`e413fd7e6f1a774d3e3c179ead07f7cf95691f99e55211253754851f70079d2d`;
supplemental is
`a23b6b318cfecd30c87464f147a27f8dffc60c5903818aadcc3d42e3016929c0`.

All authored generators, command construction, JSON, orchestration and verdict
helpers are Lykn. Generated files stay under target/. Superseded driver/probe
errors and warnings are preserved and disclosed in protocol.md; none is counted
as a product defect or a passing final run. No Python, mocks, fake CLI/service,
foreign helper implementation, product rebuild or product edit was used.
