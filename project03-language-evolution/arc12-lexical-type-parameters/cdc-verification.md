# L1 independent CDC verification

2026-12-21. **Acceptable for the authorized private L1 delivery. No blocking finding remains in this review.** This verdict covers lexical declaration resolution and its stated declaration-only boundary. Construction, inference, imported generic identity, C1 callable parameters, F1 producer freezing, promotion and publication remain separate.

**Archive note.** The relative paths below describe the original CDC
scratch directory. Use the [tracked inputs and programs](artifacts/independent/README.md)
and [gate receipt](artifacts/gates.md) for reconstruction.

## Frozen pair and independence

- Compiler: `../compiler`, clean `06cc2343f3f611549720e494d20132f450d8d3d8`.
- Native `../compiler/bin/lykn` SHA256: `39e84d5ab532a107da278deadd0b879a393c1a1afddb82879813228881a1023a`.
- Book: `../book`, clean `b5bf4d1ef7cdbe59b865e559625fb105646042ce`.
- Public component was first independently checked at `8e46cf5f48f0efa67dc20d3d25cbf818a5b84e26`. Final source hashes remain `2db6143d3cbcdd9b357eb4bb27b74a87ace69ede0c85a8841766bf7761922d5d` (`expander-core.js`) and `a2b295f6bcab7e6f2a3c1753cbb632565a925cc590d801438841b3c6c71e5d89` (`surface-type-context.js`). Final direct `cmp` confirms both source files equal their built and embedded copies. That makes the earlier independent Public run applicable to this final pin.

I reviewed the actual final diff against L0 `ee48ef22`, the L1 delivery/contract/acceptance plans and relevant guides. I independently invoked the real native compiler, Public/browser entry points and prebuilt repository test executables. All authored probes/verifiers are Lykn, compiled with the unchanged L0 release compiler. No mocks, alternate resolver implementation, product writes, builds, commits or Git mutation were used. Work is confined to this CDC scratch. Full canonical recipes were run by the arbiter; their actual receipts were inspected separately and are attributed below.

## Acceptance rows

| Row | Disposition | Evidence and scope |
| --- | --- | --- |
| LT-01 — existing source preservation | Pass | `preflight.md`, `census.lykn`, `target/census.json`: 873 tracked source/document files, 1480 extracted chunks, 101 raw type candidates, zero reader errors. The one non-atom raw `type` candidate is object-property data in the existing macro fixture, not a declaration. Original baseline observations remain in `target/baseline.json`: 37 sources, 74 reader observations and 222 semantic routes. Candidate controls retain monomorphic types, old unknown field behavior, concrete constructors, flat non-strict Public behavior, actual data roles, ordinary/shadowed calls, L0 head/return rejection and macro behavior. Historical quote runtime errors remain historical errors. This census is bounded to the recorded tracked files and selected names, not a proof about all downstream users. |
| LT-02 — lexical ownership and ordered slots | Pass | `public-graph.lykn` uses real `prepareExpansionUnit` and `pass0ImportMacros`, with 13 passing assertions over the retained graph: owner identity, ordered slots, declaration-local same spelling, exact spelling `a-b`/`aB`, nested and forward owners, nearest-slot shadowing, binder-only rename and full alpha rename. The actual strengthened native graph test passes (`target/native-graph.log`); five actual native strict-parametric tests pass (`target/native-tests.log`). Source review confirms native graph retention, per-declaration ordered slots, complete owner registration before resolution, proper kinds/arity, regular self arguments and cross-owner cycle rejection. |
| LT-03 — malformed and staged uses | Pass for the explicit L1 boundary | Independent Public/browser: 69 sources, 138 compilations, 80 expected rejections and 58 runtime executions. Independent native: 72 sources, 216 check/checked/stripped semantic observations, 120 expected rejections and 64 executions. Declarative malformed cases reach binder/field/kind/arity/recursion reasons without an executable-module barrier masking them. Unsafe construction, aliases, namespace/dynamic accesses, exports and applied value annotations are rejected. Nested/function/class/branch and macro-generated generic declarations are rejected. Native duplicate/free-field/Book arity locations are checked against source positions. Native empty-case declarations correctly retain `type requires a name and at least one constructor`; no new category is invented for them. No rejected compile creates JS or declaration output in the fresh paths. |
| LT-04 — integrated and browser/package controls | Pass, with tight size constraint | Both checked and stripped native generic-only output is empty JS with no `.d.ts` sidecar for 12 complete standalone schemas. Mixed monomorphic/generic Book output retains the monomorphic declaration and excludes generic Box/Parcel/Wrap/Pack declarations. All 72 formatter invocations succeed; the 12 schemas also pass exact idempotent formatting and real check round trips. Eleven actual repository Public tests pass independently. Canonical full check, staged distributions, actual browser bundle and replay receipts also pass as detailed below. The measured browser gzip is 92,144 bytes against 92,160: only 16 bytes remain. |
| LT-05 — guides and paired Book | Pass | `book-review.md` records full changed-source comparison against release `c711761`, actual HTML and actual EPUB chapter payload review; the pin remains unchanged. Nine exact relevant Book fences are included in the independent corpus, including the skipped incomplete Result negative replayed as a real rejection. Concrete programs produce the recorded `0 g` and `0 g`/`check the scale`; generic examples erase. The Box/Parcel shadow and rename experiment is checked through the actual graph. Guides 00/05 correctly replace the old independent-`:any` claim with lexical relationships, direct declaration modules, no generic constructors and regular recursion limits. Final targeted Book gate receipts are 5 + 7 passing runnable blocks, not universal whole-book acceptance. |

## Important behavioral distinctions

L1 accepts only strict direct top-level declaration-only modules for generic schemas. Existing monomorphic forms remain usable for runtime values. Generic declarations do not introduce runtime owners, constructors or parameter bindings. Unknown fields in the new generic schemas reject; compatibility behavior of existing monomorphic forms is separately preserved.

Native nested/macro-generated generic declarations report the intentional `parametric type module:` stage error. Public nested/macro-produced cases reject through the documented legacy `type: first argument must be a type name` boundary. Direct generic modules with executable uses get the module-stage rejection on both paths. These are rejection guarantees, not a claim of identical diagnostic prose or identical compiler staging. The Public reader has no native location guarantee. The Public verifier's retained summary string says `located-category/legacy`; its actual assertions check categories/legacy reasons only and make no location claim.

Native macro stability is independently demonstrated by three additional positive controls, each checking and compiling in both modes and printing `42`: a macro-preserved monomorphic declaration, a shadowed ordinary `type` function inside a macro-preserved form, and a callable parameter shadowing a macro whose unused body contains a generic declaration. These complement the nested-generic negatives.

The native verifier initially expected the Public owner category for the empty-case specimen. The actual native diagnostic was inspected directly and the oracle was corrected to its precise existing constructor-count reason; the source, rejection status and raw observations were retained. This was a verifier correction, not a product defect or weakened success criterion.

## Reproduced evidence and reconstruction

The original run used the following scratch paths.

- `public-pass.lykn`, `verify-public-pass.lykn`, `target/public-8e46cf5f/observations.json`, `target/verify-public-pass.log`.
- `public-graph.lykn`, `target/public-graph.log`.
- `native-pass.lykn`, `verify-native-pass.lykn`, `target/native-06cc2343/observations.json`, `target/native-pass.log`, `target/verify-native-pass.log`.
- `target/native-tests.log`, `target/native-graph.log`.
- `book-review.md`, `target/book-review/epub-2-type.html`, `target/book-review/epub-8-option-result.html`.

Native observations SHA256: `1dfba152a766b59f09e41b7afa2d8a03aa43096e292253178ee0afcd3c2b5dc4`.
Public observations SHA256: `4bc387bfae9fbbe0081e031592d72cddc432ce58dedcc50031489c969b810bca`.

The original native verifier ran in the CDC scratch directory with this command.

```sh
env PATH="/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools:$PATH" DENO_DIR=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/gate-deno XDG_CACHE_HOME=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/gate-cache deno run --cached-only --allow-read --allow-write --allow-run target/verify-native-pass.js /private/tmp/lykn-pt-l1.d3UVPhLA/compiler/bin/lykn
```

It reports 72 sources, 216 semantic observations, 120 expected rejections, 64 runtime executions and 12 idempotent schema format/check round trips. The raw population was generated by the retained Lykn `native-pass.lykn`; it invokes actual check/fmt/compile and executes each successful JS output in a fresh process. Public compilation also uses fresh processes, avoiding the earlier discarded shared-process macro-global confound. `target/shared-process-baseline.*` is retained for provenance, not accepted evidence.

## Inspected canonical receipts

The following were run by the arbiter, not independently rerun in this CDC pass:

- `../target/pinned-make-check.log`: real Rust suites pass; 1840 JS tests (121 steps) and 493 documentation tests pass; final all-checks-passed marker.
- `../target/final-docs2.log`, `final-docs8.log`: 5 and 7 targeted runnable Book blocks pass. The skipped negative is independently replayed above.
- `../target/book-tools.log`: 15 actual EPUB image-path protocol tests pass. Zero-test units are not counted as additional tests.
- `../target/render.log`: actual HTML and EPUB render completion. Existing Mermaid 0.5.0/mdBook 0.5.4 warning remains; no device-reader or pixel-layout certification is claimed.
- `../target/frozen-size.log`: unchanged measurement, 92,144 gzip bytes, within the 90 KiB budget. Existing dependency export-condition warnings remain.
- `../target/staged-final-dist.log`, `staged-final-browser.log`: actual staged package and browser artifacts built. `final-bundle.log`: actual bundled compiler, 23 accepted and 31 rejected controls.
- `../replay/target/native-final-summary.log`, `staged-final-summary.log`: each reports 54 cases, 285 semantic routes, 100 executions, 160 rejections, 40 checked declaration files, `Failures []`. Their actual JSON files have the same SHA256 `85aa54a20fa444929430072e7db122f5efb4ee85d89fd2637373ddb86f6ffda2`, confirmed directly. These receipts supplement rather than replace the independently authored corpus and actual graph tests.

The final binary, source hashes, component equality and clean compiler/Book state were checked again after the independent tests. No additional Book change is requested. Promotion and planning acceptance remain with the arbiter/operator.
