# Slice 11 default activation, S12 compatibility, and browser compiler budget

**Status** Proposed for operator review, 2026-12-17. Approval is required
before source or Book implementation. Promotion remains on hold. Sol 6.1
High coordinates and reviews independently. Luna 6 High performs assigned
work after approval. No Python. Use real compilers, consumers, and package
outputs. Any new investigation helpers use Lykn. The decision requested
here is the private implementation sequence and the bounded size experiments.
Bring the concrete legacy-to-v1 public producer transition back for approval
once the compatibility inventory and runtime oracles are available.

This proposal continues the current [Slice 11 plan](../slice-plan.md)
and scopes its S12 integration dependency under the
[Arc 04 roadmap](../../arc-plan.md). The
[accepted S01 contract](../../slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md)
governs language semantics and the public v1 representation. The
[D09 disposition](d09-activation-disposition.md) and
[verified migration](d08-d10-joined-verification.md) establish the
starting behavior and limits.

## Current baseline

The private compiler is `85dbb48207edc5215374f502618fc32b85e2df95` and
the private Book is `385e35fa0058c3e9afa7c9367c7d669100ddad4f`. Read-only
queries pinned upstream compiler `4bd75e45b7dea4abb7a06ebde0183b8b158ac8c7`
and Book `51ae10d9b8454d318ef01663be4bca8c68844326`. The private patches
passed `git apply --check` on those archives. This was a patch application
check. The full validation receipt remains on the earlier verified pair.
The latest upstream changes include normalized package exports and
literal staged payload files, so final package checks must cover the new
stager alongside compiler emission.

## Recommended behavior for approval

| Source situation | Proposed behavior |
| --- | --- |
| Strict whole source unit, private top-level owner | Every resolved declaration introduces its nominal namespace and fresh runtime token at the declaration. Case/annotation use is optional. An annotation-only owner gets nominal guards in checked mode. Stripping removes those guards and preserves the runtime namespace and nominal matching. |
| Private case with the same name as an ordinary binding | An independently declared function, value, or imported binding retains its role. Cases introduce no implicit flat bindings. Reject collisions involving the namespace itself under the existing name rules. Compare exact source binding identity before normalizing names for JS collision diagnostics. |
| Existing working legacy flat export or inline public type | Preserve the proven, functioning legacy JS and declaration surface in a compatibility lane until the S12 disposition explicitly moves that producer to v1. Classify the owner from the resolved export target. A short name shared with an ordinary binding does not make that export an ADT export. |
| Legacy public boundary mixed with incompatible qualified source | Where the ownership evidence is exact and the old candidate produces an invalid ESM module, prefer a targeted strict-Source diagnostic that names the unsupported boundary. Preserve working mixed cases. An undecided case can stay on the bridge, with its exact owner and evidence recorded. |
| Export of a binding that directly aliases an owner namespace | Carry the alias target as a separate provenance fact. Authorize the namespace as a public ABI only through the reviewed S12 transition. In particular, default activation alone must not turn a formerly broken alias export into a supported public namespace export. |
| Explicit kernel escape inside strict Source | Raw forms keep their raw meaning and do not participate in qualified Source validation. They can observe actual runtime bindings initialized by surrounding strict declarations, subject to lexical order and TDZ. Explicitly approve the consequent change to the old strict-module `typeof Owner` witness. Whole-unit lax/legacy and fragment routes retain their existing policy. |

Use default activation for proven private owners so declaration-only
namespace access works. Adding annotations to the existing trigger
set would leave declaration behavior dependent on use sites. Keep
the D06 bridge during the compatibility census and until the affected
boundaries can be classified. The long-term public v1 syntax and
representation remain governed by S01. An explicit migration or
compatibility decision for existing producers is part of S12. This
proposal introduces no new Source syntax, automatic nominal aliases
for flat exports, or promise of permanent flat bindings.

## Delivery sequence after approval

### 1. Resolve the actual export target before emission

Build one per-expanded-unit export disposition from declaration, case
and value binding facts. Use the native lexical owner and source role
machinery and Public's existing Pass 2 owner/emitted-form facts. Anchor
export targets to real declaration or binding occurrences before
deciding owner activation. Align pre-analysis export validation with
those facts so acceptance cannot refer to a binding later removed from
the emitted module. Keep the ordinary binder and macro controls.

Native seams include `analysis/mod.rs::analyze_strict_source` and
`exported_runtime_names`, `analysis/local_types.rs::activate_private_owner`,
the enclosing binding walk in `resolver.rs`, and
`classifier/forms.rs::validate_exports_declarations`. Public seams
include `surface-type-context.js::recordEmission` and
`activateQualifiedDeclarations`, plus unit expansion and finalization
in `expander-core.js`. These are starting points for reuse. A new
resolver or a module-wide intersection of short spellings would lose
the distinction between a case and an ordinary binding export.

Freeze real producer/consumer cases before changing emission. Include a
working named flat ESM producer, the inline producer and existing JS
consumer, a macro-emitted export, the documented dangling-export
baseline, same-spelled independent functions and imports, direct
namespace alias exports, and normalized collisions. Query exported
signatures and value initializers that visibly carry a local ADT,
including typed return/field paths, even when they do not export a
case or namespace by name. Record what the existing evidence can
classify. Dynamic or external reachability is an audit limitation,
and the previous repository search cannot establish downstream absence.

### 2. Make the private default coherent in both compilers

Apply the proven private/export disposition in native Source and Public
Source. Migrate the remaining confirmed owned fixtures. Preserve
structural object matching and existing unregistered compatibility
probes. Inventory the 26 failures from the broad D09 probe before
changing expected output. A legacy control still needs a legacy
oracle. A fixture for a transitioned private owner can migrate to
qualified cases. New findings about ordinary code, raw mode, or
working exported APIs need a diagnosis.

Prove declaration-only runtime namespace and TDZ, annotation-only
checked rejection and stripped behavior, ordinary same-case
bindings, inline and same-module scope, import barriers, alias scope,
reserved type/field names, macro-generated export collisions, and
raw/strict separation. Retain the accepted order, selected-value
and guard/read-effect oracles. Exercise native check, checked and
stripped emission, Public and browser Source, native kernel JSON
through the maintained writer, and a fresh materialized embedded
Public route. Keep the canonical and embedded code aligned where
the source has mirrors. Public Source has its existing checked API.

### 3. Finish the S12 local/public ABI and real consumer contract

S12 produces the S01 versioned ESM bindings and precise declarations
for an approved v1 public owner. Verify the merged namespace/type
name, real token and case exports, zero-case values, case-specific
factory results, readonly tag/brand and mutable typed payload. The
native DTS emitter currently produces structural unions. Share the
verified export disposition across JS and declarations so the two
cannot disagree after name conversion or under stripping.

Use a real ESM importer, including imports of the generated names
from staged package output. Adapt the repository's strict
`deno check` pattern in `crates/lykn-cli/tests/discard_declarations.rs`
for real TypeScript consumers of emitted declarations. Prove payload
inference and allowed payload mutation, plus expected rejections for
zero-case payload access, readonly writes and same-shaped wrong
owners. Check emitted names before and after the actual `lykn build`
and `lykn dist` staging path on the refreshed baseline. A compile
string or declaration snapshot alone cannot prove the consumer.

The S12 local producer/consumer test can use real JS and TS imports
of the emitted module. Imported Lykn owner resolution, reexport/barrel
identity, loader-instance rules and rebasing package templates remain
Arc06 work. Its tests stay at their current ownership boundary.
The local S12 work leaves the frozen L1/L2 layout experiment and S13
typed initialization/purity provenance with their existing owners.
No public browser metadata API or assertion-strip switch is implied.

The private activation and ABI work can use separate commits on
reviewed bases. The export disposition and JS/DTS contract are a
shared dependency. Build the consumer oracles independently once
that contract is agreed. Require one composed candidate for eventual
release acceptance, including the browser budget and paired Book.

## Browser compiler size investigation

I reran the unchanged official recipe on macOS arm64 using Deno 2.7.7
and the frozen lock. Historical DD-37 is 27,906 gzip bytes. The current
release is 79,132 bytes. The private compiler is 84,362 bytes, **2,442
bytes over the 81,920-byte cap**. The published package-staging update
does not change the meter, its lock, or compiler package sources.
The prior broad default-activation probe measured 84,303 gzip bytes.
That experiment is useful directionally and did not include a synced
embedded mirror or a valid final ABI.

I used esbuild's real metafile with the exact repository entry, plugins,
alias, and minification settings. The diagnostic runner was Lykn and
used the build configuration copied verbatim from the real meter. Its
minified output length matched the official meter. Bytes below are
minified contributions. Gzip is measured for the complete IIFE.

| Source | Whole minified | Type context | Classifier | Surface helpers | Expander core | DOM scripts | Whole gzip |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Live `4bd75e45` | 276,567 | 5,550 | 31,340 | 37,380 | 49,420 | 330 | 79,132 |
| Qualified calls `839d01d8` | 278,675 | 6,878 | 31,340 | 37,380 | 50,200 | 330 | 79,730 |
| Construction `6dee4e44` | 283,201 | 8,471 | 33,712 | 37,410 | 50,740 | 330 | 81,195 |
| Matching `275dfcb6` | 288,615 | 11,589 | 34,002 | 38,933 | 51,203 | 330 | 82,770 |
| Private migration `85dbb482` | 294,656 | 13,012 | 35,932 | 41,326 | 51,450 | 330 | 84,362 |

The four changed compiler modules account for 18,030 of 18,089
added minified bytes. The matching checkpoint crossed the cap, and the
guard checkpoint increased the excess. The DOM script path contributes
the same 330 minified bytes throughout. Dropping it would change existing
browser behavior, and it is a poor target for the observed growth.
A [prior diagnostic-builder consolidation](d07-independent-preflight.md#bounded-size-remediation-prospect-and-s13-boundary) saved 89 gzip bytes. The
first implementation experiment therefore needs to test larger shared
structures.

| Order | Proposed experiment after approval | Proof required |
| --- | --- | --- |
| B1 | Share the private owner/case request resolution and settlement logic across qualified uses and annotation checks. Reuse the resolved owner and case facts that are already computed. Keep provenance exact through macro expansion and late finalization. | Compare one treatment with the frozen control. Preserve inspection shape, strict diagnostics, failure isolation, exact selected owner and export provenance. Measure the unchanged complete gzip gate. |
| B2 | Share the compiler's AST construction for nominal membership and case tests across pattern dispatch and named checks where the primitive checks are the same. Keep pattern qualifier timing, selected reads and diagnostic machinery at their existing boundaries. Look for duplicated capture/lowering in the classifier as the next connected seam. | Prove identical owner/case, getter/guard order and checked/stripped behavior, including first reached reads and raw compatibility. Measure B2 alone, then compose it with B1 if B1 preserves behavior and produces reproducible savings. |
| B3, conditional investigation | If B1 and B2 leave the budget open, use the new metafile to look for a genuinely host-only dependency still retained by the browser. The expander and ESTree/private invocation already have browser-specific routes. Scope any further split by import reachability and observable behavior. | Return the exact retained dependency and route evidence for operator approval before implementing any further host split. Preserve synchronous compile, run, load, automatic DOM handling and the current bundled entry. |

Use the unchanged `make bundle-size-check` on the exact composed
candidate, including S12. Record raw/minified/gzip, frozen pins, log,
and measured headroom. Begin with one isolated candidate for each of B1
and B2, plus one comparison of the combination if both earn it. Return
to the operator with any remaining budget gap before widening the work.
The acceptance ceiling stays 81,920. Minified
module contributions are non-additive for gzip, and no proposed edit
has proven savings yet. Keep browser compiler payload separate from
the size of htmx or other applications generated by the compiler.
Run actual browser entrypoint controls for compile-to-ESM, existing
script-compatible run/load and auto processing. The ESM output test
and browser eval test have distinct input expectations. No new
compression baseline or runtime dependency is proposed.

## Paired Book and acceptance

In Chapter 10, explain declaration-time namespaces, named checks
when an annotation is the only use, and the strict/escape distinction.
Keep qualified matching and reconstruction examples tied to tested
routes. In Module Design and the relevant Chapter 30 release/CLI
material, show the concrete old named import and the accepted v1
producer/consumer once S12 defines their migration policy. Keep
public JS/TS declarations and package staging distinct from imported
Lykn owners. Update Chapter 33 only where the proof shows changed
compiler behavior. Use real executable examples and preserve exact
diagnostic text. Retain independent Book reading, configured HTML
and EPUB and the existing edition acceptance.

The final private acceptance gate joins the full compiler and Book
checks, real native and public consumers, cold embedded evidence,
compiler and writer mode matrix, actual build/dist and the browser
budget. Default activation turns on only after the compatibility
lane is proven for affected source. Implementation, integration
and promotion are separate approvals. If the first two size
treatments cannot meet the cap on the composed candidate, bring the
measured residual and proposed larger change for review.

## Reproducing the size attribution

Use the actual `make bundle-size-check` on the private compiler tree.
Run `make bundle-size` on a Git archive of upstream with the same
Deno and frozen lock. For attribution, copy the unchanged prefix of
`scripts/bundle-size.js` through the `shared` config to scratch and
append the compiled output of `(export (names esbuild shared))` from
a `.lyk` file. Invoke the Lykn-authored diagnostic compiled to JS
with the original project config and lock. Read esbuild's
`metafile.outputs` first entry, its `bytes` and each reported
`inputs[name].bytesInOutput`. Only the `metafile: true` option is
added to the original minified build configuration. The gzip result
continues to come from the unchanged official tool.
