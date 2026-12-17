# S12 legacy-to-v1 transition for public ADT producers

**Status** Proposed for operator approval, 2026-12-17. Review the
public producer selection and declaration-staging scope before making
either change. Promotion remains on hold. Sol 6.1 High coordinates and
independently verifies. Luna 6 High implements after approval. No Python.

This proposal follows the [approved delivery scope](../cc-prompt-iteration11.md)
and the [private activation and browser budget plan](default-activation-s12-browser-budget-proposal.md).
The [S01 contract](../../slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md)
defines the existing nominal runtime and v1 JS/TS ABI requirements.

## Working legacy contracts and the gaps

- Both the named flat producer and the native inline type producer
  work for a real JavaScript importer. The inline producer also has
  a real named `Outcome` type in its direct compiler declaration.
  Working legacy callers use the separate `Accepted` constructor
  and `Rejected` singleton. Preserve these during the transition.
  Public and browser already reject the original multi-output inline
  witness in an expression slot. The controls use each route's
  currently supported legacy forms.
- An ordinary same-spelled `Text` function is the real JavaScript
  export for the mixed fixture. Its direct compiled declaration also
  advertises a phantom `Text(value: string): Label` overload. Strict
  Deno accepts accessing `.value` through that overload. The actual
  ordinary function returns a string. This is a pre-existing
  declaration/export mismatch that S12 should resolve with the same
  export facts as JavaScript.
- A direct `(bind Alias Outcome)` export with no activation trigger
  can compile and fail in module evaluation because the namespace
  is missing. With a qualified trigger the alias is a real JS
  namespace, and the declaration still calls it `unknown`. Preserve
  the working qualified-trigger export and its existing declaration
  during this transition. New alias admission needs a separate decision.
  Treat namespace aliases as a separate case from exact owner
  opt-in.
- Bare owner exports already diverge. With a qualified trigger, a
  real Public-compiled producer exports `Outcome` and its ESM
  consumer prints `29 Rejected`. Native rejects the same producer
  as an unknown top-level export. When a legacy case already
  admits the bare export, native can emit an already-active owner
  namespace under that name. Actual consumers of those bindings
  and a dormant surviving case print `Third 8 Common`.
- On the newest measured stager, `lykn build` emits the real
  structural types, while `lykn dist` copies JS and writes
  `export * from "./mod.js";`-style declaration stubs. The generated
  npm `files` list also omits those declarations. A local Deno ESM
  consumer importing the real staged root and subpath succeeds even
  when only those listed files are copied. That establishes runtime
  package compatibility. The TypeScript declarations checked direct
  from `build` cannot be inferred to ship with that payload.
- A directly exposed function, value or field can already carry a
  local ADT across the boundary. Its declaration is structural
  today and may describe a runtime branded value on the private
  compiler. A real strict TS consumer accepts a plain tagged value
  at the exported `payload(value: Outcome)` boundary, and the actual
  checked runtime rejects it. Freeze the observed behavior and make an explicit
  disposition before changing the representation. Source inventory
  cannot establish the absence of consumers in external repositories.

## Recommendation for approval

Keep functioning legacy producers source-compatible and give v1 a
dedicated type-export request. I recommend extending the top-level
`exports` form with an explicit `(type Owner)` item. Native and
Public both reject this item today because they require bare atoms.

```lykn
(type Outcome (Accepted :number count) Rejected)
(exports (type Outcome))
```

Resolve bare exports against existing value bindings as today. The
actual legacy `(type Box (Box :number value)) (exports Box)` exports
its case. An ordinary `Outcome` function can own `(exports Outcome)`
beside a dormant type. Public can already emit the unversioned
namespace under that spelling when a qualified use selects it.
Preserve those bindings and leave the existing compiler disagreement
on unversioned source as an explicit compatibility item. A bare-name
opt-in restricted to otherwise unresolved names would either differ
between compilers or change this existing Public contract.

An explicit type request addresses the exact module-local declaration
by source spelling. It covers an owner and case named `Box` without
repurposing the bare export. Apply existing emitted-name collision
rules to the namespace and generated ABI names. Reject missing,
nested, imported and duplicate owner requests. Macro expansion
uses the same authenticated source roles. The nominal lane
emits the namespace under its public name plus the S01 versioned
owner token and exact per-case bindings. For this example those are
`Outcome`, `__lykn_adt_v1_owner_Outcome`,
`__lykn_adt_v1_case_Outcome_Accepted` and
`__lykn_adt_v1_case_Outcome_Rejected`. Consumers use the namespace
and its precise type. Existing inline `(export (type ...))` and exact
working flat `(exports Accepted Rejected)` retain the compatibility
lane for this release. This is a proposed transitional distinction
from the inline example in S01. It deserves an explicit approval
before any public emitter work.

Prefer this over changing the meaning of working legacy producer
source during recompilation. Reject `(exports (type Outcome) Accepted)`
when `Accepted` selects a legacy flat case of that owner. A same-spelled
independent ordinary binding continues to follow the existing collision
rules. Reject explicit v1 requests combined with an inline type export
of the same owner. If a real package needs a compatibility entrypoint,
name its consumers and review that contract on its own evidence.

In the first v1 delivery we should defer implicit namespace alias
promotion. `(exports Alias)` is insufficient to select a new nominal
owner when `Alias` is merely an ordinary bound value. Bring a known
legacy alias that needs migration back with its exact ESM and TS
contract. Imported Lykn owner resolution, reexports and loader-instance
identity remain with Arc06.

Keep existing unversioned producers' exported function and value
signatures in the compatibility lane unless their authors opt in.
An annotation or exported initializer alone does not promote an
owner. Before default private activation, review each discovered
public escape where switching the representation would change runtime
behavior without a correspondingly precise published declaration.
The measured `payload(value: Outcome)` mismatch is the first
acceptance control for that handoff.

## Delivery order after approval

1. **Freeze producer and declaration baselines.** Verify real compiled
   ESM consumers for named flat, inline, macro-expanded and ordinary
   binding cases. Separate the invalid mixed qualified/flat case,
   formerly broken alias, and guarded private type exposure from
   working output. Preserve existing legacy results where supported.
2. **Add the explicit public owner path and precise local ABI.** Use
   existing export provenance in both compiler routes. Align native
   JS and DTS with the exact marked output. Resolve the phantom
   ordinary overload from the emitted binding's provenance. The
   legacy lane keeps its structural declaration surface for genuine
   flat exports. The nominal lane gets the S01 merged namespace/type
   declaration and unique-symbol branded case declarations.
3. **Deliver matching declarations in real distribution output.**
   Scope the stager repair to declarations paired with current owned
   JS outputs. Preserve actual compiler-emitted declarations when
   present. Keep inference stubs for existing JS-only entrypoints
   without a compiler declaration. Admit matched declarations to
   the literal payload and check actual root and subpath type
   resolution. Test removed source, fresh versus repeated staging
   and unrelated JS-only package behavior. Reuse the existing
   package export and current-owned-output rules. Return any broader
   change to package export conditions or registry policy for review.
4. **Compose privately and pair the Book.** Explain the two source
   producer forms, actual JS/TS imports and declaration staging
   in the Module Design and relevant CLI lessons. Extend Chapter
   10 only after the separate private activation behavior is
   accepted. Verify the whole source-to-consumer flow, including
   meaningfully failing examples and configured Book renders.

## Acceptance before any promotion decision

- Exact outputs for native checked and stripped, Public/browser
  compile-to-ESM, real JavaScript writer of native kernel JSON,
  and freshly materialized embedded Public. Include zero-case
  values, type patterns, normalized collision and compile-time
  rejections for the recognized unsupported mixed cases. Public
  browser evaluator routes retain their own script-mode checks.
- Import the actual emitted and staged v1 producer with a real ESM
  consumer. Verify the versioned names and own descriptors. Test
  old ESM modules through both the original and staged paths. Check
  explicit owner export when the owner and case are both named
  `Box`, and preserve the bare legacy `Box` case in a separate
  producer.
- Strict Deno TypeScript checks against the installed files from
  the actual generated manifest, in addition to direct build output.
  Prove precise case inference, writable payload, rejected wrong
  payload/readonly writes, rejected wrong owner of equal shape, and
  rejected field access on a zero case. Ordinary `Text()` remains a
  string and the false constructor overload is rejected. Confirm root
  and subpath declaration selection, not just that files exist.
- Re-run the real `lykn build` and `lykn dist`, `make check`, cold
  materialization, Book doctests and configured renders. Keep the
  unchanged DD-37 cap at 81,920 bytes on the final composed browser
  compiler, including S12. Arc06 and S13 retain their separate
  module graph and purity obligations.
