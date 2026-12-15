# S08 delivery 07 CC return

## Exact source pin and lease

- Branch: `codex/adt-native-nested-forms`
- Commit: `cc4adeee93da8620629cd8be5e4465fba2b8666d`
- Tree: `f1a3bc68b5957ec15b234a2d7939c91dcf98b2d7`
- Parent: `54de31b4bd6442c6fbba70f7d0f21a395893e0d9`
- Worktree was clean when returned to the coordinator; Sol now owns the source/build lease.
- Committed source paths: `crates/lykn-lang/src/analysis/lexical_owners.rs`, `crates/lykn-lang/src/binding.rs`, `crates/lykn-lang/src/resolver.rs`.

## Corrections

- Expression visitors now borrow their incoming owner map. Independent operands no longer clone the whole map before visiting; mutable isolated maps remain for executable sequences that introduce aliases or shadows.
- Raw-list classification queries the existing map through a private resolver shadow predicate. It no longer builds a vector of ordinary names for each raw expression.
- Raw class members remain opaque unless the classifier identifies an admitted field or method slot. The negative test uses the original `(class-expr () ((fn (:Alias marker) marker) ()))` form, proves its ignored raw member really contains a reclassifiable typed callable, and confirms there is no owner fact for that nested occurrence.
- Explicit `kernel:for` initializers advance the loop-local alias scope and restore the incoming scope after the loop. Explicit `kernel:for-of` uses the existing iterable/body boundary and loop binder roles; the iterable captures its incoming owner while the body sees the binder shadow. Only the existing explicit `kernel:for-*` spellings were added to the loop binding and scope match arms.

No writer behavior, runtime owner activation, nested Type support, or case/pattern admission was added.

## Focused checks

- `cargo fmt --all -- --check`: passed.
- `cargo test -p lykn-lang analysis::lexical_owners --lib`: 23 passed, 0 failed (`focused-owner-net.log`). The first offline attempt failed on the cold JSR macro fixture with `Operation not permitted`; the narrow network-authorized retry passed.
- `cargo test -p lykn-lang emitter::dts --lib --offline`: 32 passed (`focused-dts.log`).
- `cargo test -p lykn-lang resolver:: --lib --offline`: 40 passed (`focused-resolver.log`).
- CLI focused tests: `native_semantic_preparation` 5 passed and `contract_predicate_lowering` 1 passed (`focused-cli-net.log`). The offline first attempt hit the same cold fixture network denial; the authorized retry passed.
- New tests cover the ignored raw member, loop-only `kernel:for` alias/restoration, and `kernel:for-of` iterable positive/body-shadow negative at their original raw locators.

## Canonical gate

- Final exact-tree `make check` exited 0. Receipt: `canonical-iteration07-retry02.log`.
- Rust library suite: 1,279 passed, 0 failed.
- Documentation suite: 482 passed, 0 failed.
- The committed citation check passed: 64 documents, 601 historical citations.
- First attempt `canonical-iteration07.log` is preserved; it reached Clippy and failed on 8 `unnecessary_mut_passed` warnings after the visitor signatures became immutable. Those calls were corrected. Retry01 passed before the final test-strengthening assertion; retry02 passed on the final tree.

## Exact-binary scaling replay

The benchmark is the existing Lykn-authored `compare.lykn` tooling and its compiled runner. It warms each executable, then interleaves five successful checks per executable on the same 6,401-form `input.lykn`; stderr is empty. It is a local scaling witness, not a general compiler benchmark.

- Exact base binary: `before-lykn`, SHA-256 `b6218d9a96ef689553e58cf158f00d8f6f0849e3e84a84b578b6babd7ae4375e`.
- Final release binary from the canonical run: `candidate-final-cc4adeee-lykn`, SHA-256 `305988483447aa8c4d6f68158485feeddb73af591cde9c3ea610e60973f78e0e`.
- Final base samples (ms): 68.497875, 68.064458, 68.121292, 68.726375, 68.582083. Median: 68.497875.
- Final candidate samples (ms): 68.254291, 69.897333, 70.331541, 68.582375, 68.809250. Median: 68.809250.
- Every check exited 0. Raw samples: `timing/corrected-final-commit.jsonl`; empty stderr: `timing/corrected-final-commit.stderr`.
- Held `54de31b4` replay samples remain in `timing/interleaved.jsonl`: baseline median 69.919792 ms, held median 632.114292 ms. The original hold's candidate SHA-256 was `f73d587afb7468ed823a48b1073ace1f8ff77f6dc6815b04def7e9d971c0ba57`. Its map-copy slowdown is absent in the corrected exact-binary replay.

## Linked behavior replay

Both exact-base and final-release binaries checked the same typed fixture; checked and stripped file compilation and checked and stripped kernel JSON compilation all exited 0. Checked/stripped JS, both kernel JSON files, all four DTS files, typed check streams, and warning sets compared byte-identical (warning ordering normalized). The separate ordinary fixture compiled and ran in both modes; each printed `42`, exited 0, and produced empty stderr. Full before/final outputs and statuses are under `replay/before/` and `replay/final/`.

## Boundaries and evidence

The work is proposed done for independent review; Sol's disposition remains outstanding. NO-03/04/05 and later runtime, public API, qualified case/pattern and acceptance gates remain open. This report makes no release or slice-closure claim.
