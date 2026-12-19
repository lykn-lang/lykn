---
project: project03-language-evolution
arc: arc04-qualified-adts
slice: slice13-trusted-initialization-purity
status: active
version: "1.9"
depends-on: [slice12-public-adt-exports-and-declarations]
---

# Trusted ADT initialization purity

## Current composition assignment

The [composed pair](artifacts/release-composition.md) passed the bounded
local replay on 2026-12-19. [Independent review](artifacts/composition-review.md)
distinguishes reproduced controls from inspected build results. Use these
private commits for the next decision. Keep the original pins below for
historical reproduction. No support policy or promotion has changed.

2026-12-19. Operator authorizes local composition and remaining verification
beside Project11 Arc03 S01. [Iteration 06](cc-prompt-iteration06.md) is a
verification handoff after the two successful retention repairs. It carries
the existing correction history forward. OpenAI Sol 6.1 High coordinates
and independently verifies the two disjoint Luna 6 High execution tracks.
The primary assistant arbitrates, owns planning writes and integrates the
evidence. Replay the private compiler and Book commits on isolated branches
from release `746202ca` and Book main `33abd069`. Keep shared checkouts
and original branches untouched. Stop for serious issues. TDZ, Public
opt-in, optimized Book claims and promotion retain their decision gates.

2026-12-18. The operator approved the plan and the first host-support
proof before either compiler changes, with paired Book work. Promotion
is held. Sol 6.1 High coordinates and independently verifies.
Luna 6 High executes the proof and Book assignment in isolated homes.
Use Lykn and Deno for research and verification. Python and Node
execution and Python authoring are outside the assignment.

Compiler `release/0.6.x` is
`89b1ad72f16d4d7a0e18a15e3bc55c9924ff862b`. Book `main` is
`56ccd982b6496b936205dbc4351da780d147253c`. These exact refs were read back
from GitHub for [the preflight](artifacts/release-preflight.md). The
[Slice 12 delivery](https://github.com/lykn-lang/lykn/blob/79af01bfda3fe612a85f8adf4480bc94e0ca93f6/project03-language-evolution/arc04-qualified-adts/slice12-public-adt-exports-and-declarations/closing-report.md)
supplies the explicit public owner ABI and verified real package consumers.

## Deliverable

An actual compiler-owned local ADT declaration can carry a private proof
that the construction of its owner token, namespace and cases is removable
when the complete initialization is unused. The writer emits a bundler hint
only for the precise expression covered by that proof. Unbundled JavaScript
still initializes declarations normally. Used owners retain fresh identity,
case values, descriptor semantics, and all JS and TypeScript exports.
An application calling a fielded constructor still evaluates the qualifier,
arguments, checks and body in the existing order, even if it discards the value.

The
[accepted host and purity contract](../slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md#host-and-purity-prerequisites)
and [LC-06 and LC-07](../slice03-local-qualified-nominal-core/ledger.md)
govern. The approval is for the bounded local proof. S11 owns default
activation and its wider Book migration. Arc06 owns imported owner identity,
reexports, and the separately approved L1/L2 comparison and production
selection. The 90 KiB browser **compiler** cap stays the same. A downstream
consumer bundle is a separate measurement.

## Approved design direction

1. **Bind trust to the whole owned initializer.** In native code, start at
   the activated analyzed declaration and carry an internal typed expression
   or writer request. In Public, start from the sealed owner actually selected
   for nominal emission and carry an equivalent private request through the
   shared expansion and writer path. A call name, text comment, enumerable
   field, or detachable marker on a callee is insufficient. Bind the proof
   to the complete expression and owned support it covers. The proof either
   survives a verified reconstruction of that expression or expires.
2. **Make the serialization boundary conservative.** Keep the optimization
   on the compiler-owned whole-source paths. Plain kernel JSON and formatted
   kernel text carry code and preserve runtime behavior, without conveying
   proof to their readers. The maintained public JSON writer and fragment
   APIs still accept their normal inputs. A real Source declaration reanalyzed
   along the whole-source path can obtain a fresh proof. Mutable public
   expansion results and cloned or transplanted nodes must be unable to
   manufacture a trusted call. Use private in-process transport for the
   preferred design. Revisit a protected cross-process transport only if a
   real production caller needs to recover the optimization through JSON.
3. **Prove the host support boundary before enabling hints.** Existing
   protected-host v2 handles lexical capture and known writes. It leaves
   foreign mutation and dynamic aliases observable. Inventory each local
   intrinsic capture and shadowing fallback import and the exact code that
   executes eagerly. Deduplicate or retain shared support where another
   operation needs it. Make the existing protected-host assumption and any
   additional optimization precondition explicit before treating a host
   read or call as removable. Retain unproved reads, imports and calls.
   Escalate a required host-contract change instead of silently extending
   the trust claim. This includes the fixed data module used when roots
   are lexically shadowed.

## Host-support checkpoint

The [host-support proof](artifacts/host-support-proof.md) establishes
observable eager external host reads and calls under protected-host
v2. This blocks unconditional removal of the current initialization
and support graph. Retain those effects under v2. A proposal for an
additional trusted-host premise or mechanism needs an explicit
operator decision before either compiler changes.

The paired current-release Book lesson and cross-link passed
independent verification on private commit `6f62fa6f`. That checkpoint
explains emitted initialization and preserved application effects.
The final TI-05 gate remains tied to what can actually ship in S13.

## Approved stable-host build and first increment

The operator approved `--with-stable-intrinsics`, a separate
native application output tree, and stable standard intrinsics
as an explicit build premise. See the
[approved policy](artifacts/stable-host-build-proposal.md).
The [first native increment](cc-prompt-iteration01.md) establishes
output ownership and successful generation publication.
The [second native increment](cc-prompt-iteration02.md) emits
authenticated owner allocation and namespace IIFE hints. Its
[placement and forgery receipt](artifacts/native-initializer-provenance.md)
records independent acceptance of that gate. The
[pinned esbuild gate](artifacts/native-bundle-removal-gate.md) measured
partial removal. Public ABI projections and exclusive intrinsic captures
remained in that run. The [repair proposal](artifacts/removal-repair-proposal.md)
scopes two native checkpoints. The
[public case checkpoint](artifacts/native-public-case-projections.md)
passed the pinned public-owner removal and live ABI controls. The
[host capture checkpoint](artifacts/native-host-capture-removal.md) passed
native exclusive removal and live shared capture controls. The
[separate esbuild TDZ discovery](../../../backlog/discoveries.md#d-2612-estz--esbuild-changes-the-top-level-forward-alias-tdz-error)
tracks the observed compatibility difference. Promotion is held.

## Sequence after approval

1. **Freeze the proof and controls.** Repin the promoted pair if needed.
   Trace token allocation, the owner IIFE, zero-case allocation, factory
   instantiation, ABI member aliases and local or imported intrinsic
   support. Distinguish creating a factory from running its body. Establish
   the real effect oracle for declaration order, qualifier TDZ before
   argument evaluation, selected getter and guard effects, and a genuine
   side-effect import. Freeze the actual emitted AST and writer strategy
   once the owned and untrusted routes can be distinguished without syntax
   guessing. If the host assumption or fallback route cannot be made sound
   under an agreed contract, pause the affected route for review.
2. **Implement private provenance and writer delivery.** Thread the native
   proof through name rewriting and host lowering to the Rust writer. Thread
   the Public proof through strict Source expansion, reconstruction and host
   lowering to the actual astring-based writer. Prove expression-level hint
   placement with the real writer and preserve canonical and embedded parity.
   Native and Public implementation legs may run in parallel after the shared
   eligibility, serialization and effect decisions are frozen. Compose them
   before asserting parity. Kernel JSON mode, reparse and fragment paths are
   compatibility and anti-forgery checks. Their generated strings may differ
   from the trusted Source route in optimization hints.
3. **Prove the whole emitted dependency graph.** Bundle one unrelated export
   from a real producer and verify the unique unused owner token, namespace,
   cases and exclusive support have disappeared in a supported application
   build. Include the local alias path, the root-shadowing data-module path
   and a path where an unrelated live guard still uses shared support. Use the
   real esbuild version and metafile with both output inspection and execution.
   Walk the graph to prove which item can disappear. A namespace hint with
   orphaned support, or a grep of minified names alone, is insufficient.
   This is a single-layout removal and effect check. The frozen Arc06
   L1/L2 experiment keeps its separate operator checkpoint.
   If the shadowed or shared-support lane cannot safely meet the agreed
   criterion, report the precise residual to the operator with its evidence.
4. **Replay product routes.** Run native checked and stripped, maintained
   Public Source, exact browser-bundle compile-to-ESM, cold embedded, plain
   native JSON through the maintained writer, and source or kernel negative
   cases. Forge plausible Source, macro, kernel and JSON shapes and attempt
   clone or transplantation at real public entry points. A macro that expands
   to a real activated declaration supplies a positive control. Preserve complete
   effect traces, including arguments before a throwing field check,
   getters, actual qualifier reads, user module effects, aliases, and the
   existing checked/stripped difference. Compare live owner namespace,
   token, singleton, factory and required ABI reads. Run the actual
   workspace build/dist and JS/strict TypeScript root/subpath consumers,
   `make check` and the unchanged official `make bundle-size-check`.
   Independently rerun the discriminating cases and check the exact
   compiler/Book composition before naming any row done.

## Paired Lykn Book

Chapter 33 §4, **The Three Compilation Phases**, is the primary lesson.
Add a runnable two-module example showing how the compiler distinguishes
a compiler-generated declaration from a user call to its factory.
Show the trace from an argument and a module initialization effect.
Explain what can disappear in the measured production-bundling route and
what persists, including the difference between compiler-generated output
and a general purity promise. Tie the example to the existing Chapter 16
§6 **Module Design** owner-export lesson. Add a short link there beside its
tree-shaking discussion. Teach the behavior verified on the supported
routes. A provenance-only result or residual required support needs
an explicit scope decision and leaves TI-02 and LC-06 open.
Replay the changed fences, the exact two-module example
and its documented output, and configured HTML and EPUB. Review the lesson
for a reader who knows Lykn and ESM and has never seen the private IR.

The [ledger](ledger.md) defines exit conditions. The
[first assignment](cc-prompt.md) bounds the host-support proof and
paired Book work. Native implementation starts with the output
isolation assignment referenced above.
The reserved compiler task branch is
`codex/s13-trusted-initialization-purity`. The paired Book branch is
`codex/s13-adt-initialization-book`, from the exact Book main pin.
Independent acceptance belongs in the slice verification record.

## Version history

- 2026-12-19 v1.9. Record private release and Book composition and the
  independently replayed execution, package and removal checks.

- 2026-12-19 v1.8. Open local composition and verification against the
  refreshed compiler and Book. Keep TI-01–05 and prior results visible.

- 2026-12-19 v1.7. Record independent acceptance of native exclusive host
  capture removal and live shared capture retention.

- 2026-12-18 v1.6. Record independent acceptance of native public case
  projection removal. Retain host capture removal as the next gate.

- 2026-12-18 v1.5. Propose native public-case and host-capture changes for
  review. Track esbuild TDZ compatibility separately.

- 2026-12-18 v1.4. Record the adverse pinned esbuild whole-graph check
  and the ordinary/stable top-level TDZ comparison.

- 2026-12-18 v1.3. Record the independently verified native provenance
  and hint placement checkpoint.

- 2026-12-18 v1.2. Approve the stable-host flag and isolated native
  application generations. Open the output ownership increment.

- 2026-12-18 v1.1. Record the adverse host-support proof and the
  verified paired Book checkpoint. Hold compiler work for an operator
  decision on the host contract.

- 2026-12-18 v1.0. Record the approved design direction and open
  the host-support proof and paired Book work. Keep promotion held.

- 2026-12-17 v0.1. Pin the published pair, record the read-only preflight,
  and propose the trust, writer, deployment and Book boundaries.
