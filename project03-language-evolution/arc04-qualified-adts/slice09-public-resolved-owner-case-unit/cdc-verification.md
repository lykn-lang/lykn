# Independent S09 verification

## Initial delivery, PO-01

Reviewer: Sol 6.1 High, separate CDC context from Luna CC.
Verdict: accepted for the first issued PO-01 assignment only.
Source: `592465fc676a7a74fc967a409b61535f9ed95b8c`.
Tree: `45625a026564d41c85d9ab0f603d6a4849ca639f`.
Parent: release baseline `1435a8065dedfec3105a372af7f638969e54e775`.
The [replay archive](artifacts/po01-cdc-replay.tar.gz) has SHA-256
`fb4c70cbc03b972b48f3fd0fc85f8818a48ade85b31ec5395c33b774c942a9c7`.
Checkout was clean before and after gates. Source/build lease returned to
coordinator after gates and snapshot copying, before scratch-only comparison.

### Review and interpretation

The exact diff contains eight authorized paths: three public production modules,
their same-name embedded mirrors, `test/forms/surface-type-context.test.js`, and
`crates/lykn-cli/tests/macro_dependencies.rs`. No public facade/export map changes.
Per-context WeakMaps validate authentic owner/case membership; frozen empty handles
cannot be reconstructed by source-shaped objects or copied foreign facts. Prelude
case facts have no owner. Actual emission parses cases once, then registers their
raw fields and declaration occurrence in the same context consumed by compilePattern.
The current flat spelling projection and later-declaration Map.set behavior remain.

Coordinator interpretation recorded explicitly: the initial normalized-key phrase
requires keeping normalized case emission metadata owner-relative and separate from
exact source identity lookup. It does not authorize an unconsumed normalized
reservation table or new collision diagnostics in this increment. Normalized runtime
export/member collision enforcement stays with S11 activation and ABI work. The
current consumer uses exact raw case membership and converts field access keys at
emission; no evidence establishes a consumed S09 normalized-key table requirement.
PO-02 must discriminate distinct source spellings that normalize alike.

### Reproduced gates

- Standard workspace `make check`, owned DENO_DIR and XDG_CACHE_HOME: attempt01
  exited 2 during lint after a Deno macro subprocess closed unexpectedly. Raw log
  retained. Unchanged attempt02 with authorized subprocess access exited 0.
- Attempt02 passed build, cited-path gate (64 documents, 601 historical citations),
  Clippy, formatting, syntax/lint, all Rust gates, JS/Lykn 1667 passed (76 steps),
  and documentation 482 passed, zero failures. Raw log retained.
- Cold M6 in canonical run passed. Raw receipts preserve actual copied-CLI compile,
  mirror/materialization byte comparisons, cache preparation, strict materialized
  test invocation, and `89 passed (6 steps) | 0 failed`. This is actual Deno output,
  not an inferred source count. The test census increased by the five new tests.
- Separate focused command: `deno test --config project.json -A --cached-only
  test/forms/surface-type-context.test.js`, owned cache, exit 0: 11 passed.
- Additional owned-emitter Lykn witness compiled with the exact candidate CLI and
  executed via Deno. It uses real read -> classifySurfaceForm -> emitSurfaceForm
  to obtain owned case facts, then the actual compilePattern consumer. It verifies
  exact declaration occurrence, raw payload fields, owner-relative membership,
  foreign/forged misses, zero-field facts, prelude owner:null, one selected named
  field, wildcard non-reads, and unregistered positional Object.values fallback.
  Final runtime exit 0 with the explicit success message. First witness runtime
  failed because importing AST helper `array` shadowed the syntax-lowered #a array;
  aliasing that import to ast-array fixed only the witness. Original failure log
  and both compiler logs remain; no production fix was needed. CLI unused-binding
  warnings in witness compile logs are retained.

### Baseline/candidate parity

Copied the coordinator's exact baseline-cases.lykn and frozen generated
baseline-cases.js into separately owned baseline and candidate directories.
Frozen helper SHA-256 is
`631bd29491956e54d84df4d8145a25371c6212bc0f6e2f201b2dce5554055a5b`
in both. Baseline packages were copied from the supplied pre-change oracle;
candidate packages were copied under the exact review lease before returning it.
Both helper invocations exited 0. All three emitted JavaScript artifacts compare
byte-for-byte: inline exported declaration, actual macro-produced declaration,
and pattern before a later declaration. All six ordinary Deno executions exited 0
with empty stderr. Baseline and candidate stdout respectively agree: 42, 42, 0.

### Boundaries

This accepts owned declarations and the existing flat field consumer. It does
not close PO-02/03, activate lexical aliases/qualified syntax/nominal runtime,
change guards, or accept all S09 rows. No source/planning edits, external Git
actions, integration, push, or publication were performed by this reviewer.

## Delivery 01, held after independent source review

Sol reviewed `29ef52d9` (tree `a6480cfe`) on published release
`7fb021a3`. `c63a9aed` retained the accepted PO-01 patch and the new
release supplied scoped `let` ahead of S09. The independent full and cold
gates passed. All 15 frozen artifacts and eight actual runtime executions
agreed with the refreshed release baseline. The
[review](artifacts/delivery01-cdc-hold.md) and
[replay packet](artifacts/delivery01-cdc-hold.tar.gz) retain those
observations and the three material alias findings. [Delivery 02](cc-prompt-iteration02.md)
corrects those source roles before final acceptance. The
[release replay](artifacts/release-rebase-replay.tar.gz) retains the rebase
range comparison and the 12-case scoped-let baseline.

## Delivery 02, one scalar result-shape case held

Sol independently replayed `8d081a74` (tree `bc880e99`) and
confirmed the three original initializer-role fixes. Full canonical
checks, 36 focused checks, 102 cold materialized tests, 15 exact output
comparisons and all eight ordinary executions passed. The remaining
case is a scoped-let initializer that consumes the sole result of a
macro. The new observer sees the array before the single-value consumer
forwards its item. The 24-case census distinguishes this actual value
from a direct-statement expansion whose item is discarded. The
[review](artifacts/delivery02-cdc-hold.md) and
[replay packet](artifacts/delivery02-cdc-hold.tar.gz) retain both outcomes.
[Delivery 03](cc-prompt-iteration03.md) applies that existing distinction
to private alias observation.

## Delivery 03, final source and slice verification

Sol 6.1 High independently accepted source `b6903e121653fa0d57f3f3f3e58d5f84ffc8870f`
(tree `b6447924d488fff6ac05dcfb7fe1497ede0b7043`) for PO-01 through
PO-04. The clean composition descends linearly from the synchronized
release `7fb021a3`, including the patch-equivalent initial declaration
work and both corrective commits. [Source review](artifacts/delivery03-cdc-review.md) ·
[Independent replay](artifacts/delivery03-cdc-replay.tar.gz)

- PO-01. The accepted owner/case registration and actual flat field
  consumer were replayed in the final compilation and private source
  witnesses.
- PO-02. Authentic source owner and case requests preserve scope,
  occurrence and payload identity. The new forwarded scalar aliases its
  actual owner and the direct-statement and grouped discarded results
  remain ordinary values. The original atom roles, alias counts and
  callable, grouped and scoped-let witnesses still pass.
- PO-03. Exact whole and fragment finalization, interleaved calls, caller
  Set, request ownership and plain serialized kernel checks pass.
- PO-04. Exact standard-workspace canonical verification, focused 37,
  cold M6 103, mirror comparisons, all six export paths, 15 frozen
  artifact comparisons, eight runtime runs and the 24-case result
  shape census pass.
- PO-05. The [closing report](closing-report.md) walks the same five
  criteria and names the durable evidence. The
  [retrospective](cdc-retrospective.md) and
  [Arc04](../ledger.md) and [Arc06](../../arc06-adt-modules-and-library-integration/ledger.md)
  handoffs preserve the uncompleted feature and audit obligations.
  Sol independently accepted the 11-path closure after verifying all
  five dispositions, the seven packet hashes, the two held candidate
  records, and the exact final source and downstream scope.
