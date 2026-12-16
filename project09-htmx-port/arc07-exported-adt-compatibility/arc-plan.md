---
project: project09-htmx-port
arc: arc07-exported-adt-compatibility
status: active
version: "1.4"
planned-release: null
depends-on: [arc01-compatibility-baseline]
---

# Exported ADT compatibility

Establish whether the htmx port can declare a typed ADT, export it from its
own Lykn module, and match on its fields in that same module using the compiler
the port will actually build with. Verify the result through the real package
and browser delivery routes. Where the port uses the pattern, prove one
representative call path while preserving htmx's public JavaScript contract.

## Authorized execution

On 2026-12-13 the Operator authorized Autonomous Mode for Slice01 only,
with Sol 6.1/high as CDC and Luna 6/high for implementation and fresh
independent review. Local scoped commits are authorized. Stop after Slice01;
Slice02, integration, remote mutation, publication and release remain outside
this execution decision. The [Slice01 plan](slice01-compiler-and-package-witness/slice-plan.md)
records exact worktree ownership, role assignments, gates and artifact homes.

Arc01 recorded actual compiler `2d0470ea`; no later active port compiler pin
exists in current Project09 records. Slice01 explicitly selects
`72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830` as its port verification pin,
the remote release/0.6.x tip checked at dispatch. Its dedicated task branch is
`codex/project09-arc07-slice01-adt-witness`, worktree
`/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc07-slice01`.
This selection does not relabel Arc01 or Project08 historical observations.

Slice01 is now [independently accepted](slice01-compiler-and-package-witness/cdc-verification.md).
Its unchanged compiler pin passed both semantic routes and the real fixture
build/dist, fresh entrypoints and browser formats. The later observed local
`0ad98903` is a direct test-only child and is not claimed as another rebuilt
pin. Build declarations contain the owner signatures; dist declaration paths
are forwarding shims, so no substantive staged typed API is proven. This
selected JavaScript delivery witness closes HA-01/02. HA-03/04 remain open;
Slice02 and arc composition are outside this execution endpoint.

The Operator subsequently authorized **Slice02 only** in the same Autonomous
Mode with Sol 6.1/high CDC and Luna 6/high CC plus a distinct fresh Luna
reviewer. This later decision supersedes the Slice01-only stop for Slice02;
integration, remote mutation, release and separate Arc02 implementation remain
unauthorized. The [Slice02 plan](slice02-htmx-caller-and-delivery-contract/slice-plan.md)
records its actual dependency, ownership and bounded reference-only assignment.

Current canonical repository/remote evidence contains no approved Arc02
response caller. Slice02 therefore starts with readiness and two real upstream
mutation/cancellation oracle cases. The adoption/no-op decision and candidate
parity/delivery criteria remain held until an actual approved Arc02 source
home, immutable revision, response owner and intended path are supplied.
Missing input is not a justified product no-op. This dependency changes no
product acceptance obligation or structural slice scope.

On 2026-12-14 Slice02's [upstream-only readiness oracle](slice02-htmx-caller-and-delivery-contract/cdc-verification.md)
was independently reconciled: the positive callback mutation and fresh canceled
request produced the observed selected DOM/event projections using actual
pinned upstream bytes, HTTP and the in-app browser. This completes HC-01/02,
not the product criteria. Slice02 is now dependency-blocked on the actual
approved Arc02 response caller/source; HA-03/04 remain open. The routine
evidence-backed adoption choice is covered by existing Arc07 authority once
that approved input exists; only newly widened scope/material changes require
new approval. No product no-op or candidate parity was inferred.

## Starting evidence

- [Issue #9](https://github.com/lykn-lang/lykn/issues/9) concerns a type declared
  with `(export (type ...))` and matched in the same module. The old native
  compiler at `64161801` raised `ReferenceError: b is not defined`. The
  unexported case and the old public compiler ran the pair successfully.
- [Project08 Slice03](../../project08-maintenance/slice03-exported-adt-pattern-bindings/closing-report.md)
  independently verified both forms at release `9e67f980`, including the staged
  public package, browser compiler and materialized compiler. Local candidate
  `1a1cb052` adds a paired regression with runtime checks. The source fix
  predates the regression. At planning time GitHub #9 is open and the
  regression is a local commit.
- GitHub's `release/0.6.x` tip at planning time is
  [`72c7e3e5`](https://github.com/lykn-lang/lykn/commit/72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830).
  It changes native lexical field ownership after `9e67f980`. Pin the actual
  port compiler and replay the pair before relying on it. The verified release,
  local regression branch and newer tip are separate observations.
- [Arc01](../arc01-compatibility-baseline/closing-report.md) proved a real
  `lib/htmx` stage and fresh consumer for root and opt-in `./sse`, along with
  ESM and classic browser sentinels. Its package fixture uses ordinary
  functions and values. It supplies the delivery recipe for this arc.

## Recommended module boundary

Keep the typed declaration, field matching and any needed validation in the
owner module. A constructor can be exported from a Lykn source module for an
actual consumer while the package root exposes the agreed htmx API. Prefer
ordinary functions across modules when clients need a decision or operation.
Browser event details, callbacks and extension objects follow the pinned htmx
contracts, including their observable shape and mutation behavior. A source
export, a package export, and typed field matching on an imported constructor
are three distinct checks.

The useful first candidate is a local swap/no-swap decision inside the Arc02
response path. Choose it only if the port design benefits from an ADT there.
Keep the ADT behind the public event surface. If the port has no corresponding
ADT use, record that design decision and keep the package-level witness for
future adoption. The slice is then complete as an evidence-backed no-op for
the product path.

Typed matching on a constructor imported from another module belongs to
[Project03 Arc06](../../project03-language-evolution/arc06-adt-modules-and-library-integration/arc-plan.md).
If an actual htmx caller requires it, capture a minimal two-module witness,
the expected fields and the affected port behavior. Link that requirement to
Arc06 S01 and gate the dependent call path on the accepted compiler result.
A working JavaScript import alone does not establish imported type metadata
or its ABI. Compiler regressions within the original same-module #9 contract
return to Project08 Slice03 with the exact failing compiler pin and witness.

## Slice breakdown

| Slice | Useful result | Required input |
| --- | --- | --- |
| 01 Compiler and package witness — closed | Pin the actual compiler. Reuse the verified #9 pair and exercise the same owner-module pattern in a real `lib/htmx` fixture, through fresh native, public and staged consumers. Classify any discrepancy by compiler or delivery owner. [Accepted result](slice01-compiler-and-package-witness/closing-report.md) | Arc01's staging recipe, Project08's regression and exact evidence, and an approved clean source/toolchain pin |
| 02 htmx caller and delivery contract | Apply the verified boundary to one approved Arc02 response path, or record the evidence-backed product no-op. Reproduce the affected browser behavior and verify that the actual staged package keeps the existing root/SSE boundary. | Slice01 accepted. For product adoption, the corresponding Arc02 request and response path and Arc01 upstream reference |

### Slice01 verification

Replay the exported and unexported forms unchanged except for the export
wrapper. Both must return `42` for `(E "x" 41)`. Reuse the stronger fixture
to distinguish named field binding from positional reads by checking renamed
locals, reverse-installed getters, declaration read order, one read per
field and guard fallback. Retain a discriminating negative control using the
historical failure or a deliberate expected-result mismatch with the real
comparator. Record exact command exits and runtime output.

Stage the actual fixture using `lykn build` and `lykn dist`. Run a fresh
consumer from the bytes produced by the stage. Exercise a supported ordinary
function across the module boundary and the typed match within its owner.
Verify syntax, actual imports, runtime values and any generated declarations
needed by the selected package surface. Check both native and public compiler
paths on the selected pin. Rebuild the browser artifact for the route the port
will use and exercise its real compiler or compiled code. Keep source, runtime
and declaration evidence distinct.

### Slice02 verification

For product adoption, run one successful swap and one canceled or suppressed
swap against the Arc01 pinned upstream implementation and the Lykn candidate.
Use real HTTP and the in-app browser. Compare the selected fragment, resulting
DOM and ordered events on that path, including observable
`htmx:beforeSwap` behavior. Use upstream observations as the oracle for event
cancellation, payload mutation and settlement. Compile and stage the candidate
through its regular package path before running the consumer. Recheck root and
`./sse` resolution and core-only exclusion of SSE using the existing graph
checks. In the no-op case, retain the accepted Slice01 evidence, the reason
the port has no ADT call path here, and the trigger for re-entry.

## Scheduling and exit

Arc07 is a conditional dependency for the first ADT-bearing path in
Arcs02–04. Slice01 can run alongside work whose design uses the already
verified Arc01 surfaces. Slice02 follows the specific Arc02 path it checks.
Arc05 consumes the verified boundary at its chosen release compiler pin and
reruns affected package and browser checks if that pin changes. Full htmx and
SSE parity still belongs to the corresponding port arcs.

The [ledger](ledger.md) defines the independent exit checks. Compose the
compiler result, package result and port decision at one recorded source and
toolchain pin. Record source revisions, compiler versions and hashes of
consumed artifacts. Use repository-native verification and real browser/HTTP
fixtures with the existing in-app practice. Implementation or investigation
dispatch requires its own scoped execution decision. This planning packet
creates no source assignment or release action.

## Version history

- 2026-12-14 v1.4 — Slice02 independently reconciles the real upstream
  mutation/cancellation readiness oracle, preserves the failed fixture and
  clean replay, and stops on the actual Arc02 caller dependency. Product
  adoption/no-op, delivery and composition remain open; clarify that routine
  in-scope adoption does not add an Operator approval gate.

- 2026-12-13 v1.3 — Operator starts Slice02 in Autonomous Mode with the same
  explicit models. The absent approved Arc02 caller holds product adoption;
  open bounded source-grounded readiness and the real upstream oracle without
  inventing a port or treating absence as no-op.

- 2026-12-13 v1.2 — Slice01 independently passes the selected-pin compiler,
  package and browser witness. Close HA-01/02, preserve the staged declaration
  limitation, and stop at the Operator's Slice01-only endpoint. Slice02 and
  higher-scale composition remain open; no structural scope change is made.

- 2026-12-13 v1.1 — Operator starts Slice01 only in Autonomous Mode with
  explicit contributor models. Establish its current port verification pin
  separately from the historical Arc01 compiler.

- 2026-12-13 v1.0 — Open the planning arc for htmx's use of the verified #9
  behavior. Record the later native ownership change and the conditional
  handoff for imported ADTs.
