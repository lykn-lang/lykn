# Independent F1.2 verification

**PASS for isolated monomorphic v2 exports and consumers.** No remaining
blocking finding in this independent pass. This does not complete applied
producers, trusted imported profiles, L3 handoff, migration or promotion.

Compiler: 9ff3fcae3b6c2fdd9c71709a4d5db5c321b7e4cd.
Book: f7a2d1e780018cc2c0931e9610ebbc56d0fae0ed.
Baseline: compiler e286159c, Book 68939ec.
Actual binary: verified-final/lykn in the private task workspace, SHA-256
5678eef2b7005bfe81440de7dcf6b761bff163e7c39a56899267641d4bb08240.
Actual stage config SHA-256:
395a34cd02282b0d3dce87a2cea5e61ccee95af0933a44421c83a28d9b6d0dea.
All 245 final candidate/baseline files match in before/after manifests.

## Independently reproduced checks

| Check | Result |
| --- | --- |
| Four-route default exports and consumers | 20/20 observations pass |
| Checked/stripped native packages and Public/browser runtime exports | 36/36 pass |
| Seven ABI collision/scope/generic inputs × five routes | 35/35 pass |
| Fresh default JS/declaration bytes versus baseline and fresh candidate | 6/6 comparisons pass |
| Bare Node/Deno JS and strict TS package consumers | 12/12 pass |
| Same-process default/v2/default/error/default export sequence | 8/8 runtime products pass |
| Actual cleanup unit from the exact compiler test build | 1/1 test passes |
| Additional portable PATH `node` package replay | 12/12 pass |

Selected v2 token/case exports agree with namespace values, brands and emitted
declarations. Selected v1 aliases are absent; unselected Other/Mirror remain
v1 with writable fields. Freeze is shallow and retains payload references.
Real JS/TS forwarding preserves identity. Independent evaluation produces
distinct tokens/singletons. Wrong-version ESM imports reject before effects.
Strict TS accepts referent edits and rejects readonly outer writes, fabricated
structural values, same-shaped wrong owners and both v1/v2 assignments.

Direct-file TS explicitly attaches the real emitted declaration. Separate
scratch node_modules copies use unchanged compiler-produced package files;
bare TS has no type hint and resolves through the actual ordered types/import
conditions. Node and Deno execute the same bare package. Source and tests prove
existing/empty destinations reject, existing package bytes remain unchanged,
and invalid selection creates no package. Semantic collision and held-generic
diagnostics are checked separately from lint.

## Cleanup and source review

The final delta replaces recursive directory cleanup with a list populated
only after each successful create_new open. On failure it removes those owned
paths and attempts non-recursive directory removal. The real focused test
inserts foreign metadata, observes create_new refusal, then verifies owned JS
is removed while foreign bytes and their nonempty directory remain.

CDC independently executed that exact test from a copied parent-built main.rs
test binary, SHA-256
a12989361ab649d2e7c91fa51f720a8083301e5c981ffb7f683ef322cfd5f44f.
No Rust rebuild or shared-target mutation occurred. The initial lib.rs binary
ran zero matching tests and was not counted. The final recorded run requires
exactly one passed test. This proves the tested real filesystem interleaving;
it is not an exhaustive concurrency model.

The central implementation keeps explicit selected-owner identity through ABI
collision checks, JS emission and readonly declarations. Other owners retain
v1. Native output remains an isolated fresh-directory route; ordinary staging,
managed interfaces and publication are not upgraded. Public/browser deliver
runtime emission only. Book source correctly labels the trial and its direct
declaration hint. Parent owns final browser, Book execution/render and full
compiler gates; those are not claimed as CDC reproduction.

Prior acdde5f2 functional counts were the same 20/36/35/6/12/8 passing groups.
Its final acceptance was withheld for the parent-found cleanup issue. Deno
also added a lockfile during that replay; all original 245 files were unchanged,
but the complete tree was not stable. All final child config invocations use
--no-lock, and final before/after trees match exactly.

[Replay commands, helper inventory and raw receipt paths](artifacts/replay/independent/README.md).
No product edits/builds, Python, mocks, fake functions or substitute compiler
behavior were used by CDC. Drivers are Lykn; JS/TS inputs are real consumers.

Bubble-up: no new language/scope decision required. Applied producers and the
remaining F1/L3 evidence gates stay open under their owning slice.
