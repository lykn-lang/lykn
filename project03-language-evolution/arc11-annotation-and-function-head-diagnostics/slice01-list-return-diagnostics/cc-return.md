# L0a CC return work

Pinned source: `c2fdff160fb5e300373de03630dc3b5181bb5b9a` (`codex/p03-l0a-return-shape`). No commits.

## Change

Native `func` and `genfunc` clause classification now rejects a list in the first `:returns` value at that list's source span with:

> `:returns expects a type keyword, got a list`

The non-keyword atom behavior remains intact as a separate compatibility control. The Public JavaScript classifier uses one shared shape validator in callable clause capture and in `emitGenfuncMacro`; multi-clause capture validates every clause before owner capture. The tracked embedded classifier copy matches `packages/lang/classifier.js` byte-for-byte.

Added native classifier tests for single-clause, second multi-clause, and genfunc returns, including annotation span checks. Added a strict CLI source check covering those forms and keyword, named, and omitted controls. Added Public and browser compiler tests for rejection and real execution of positive keyword, named, omitted, anonymous `fn`, and explicit `kernel:function` cases.

## Evidence

- Baseline built release CLI at the pinned release: `lykn check` and `lykn compile` accepted `(func bad :args () :returns (:number) :body 42)`.
- `cargo test -p lykn-lang --lib test_classify_func_ --offline` passed (31 tests).
- `cargo test -p lykn-lang --lib test_classify_genfunc_rejects_list_shaped_return_annotation --offline` passed.
- `cargo test -p lykn-lang --lib test_classify_multi_clause_func_rejects_list_shaped_return_annotation --offline` passed.
- `cargo test -p lykn-lang --lib test_classify_func_single_clause_returns_non_keyword_atom_is_ignored --offline` passed.
- `cargo test -p lykn-cli check_strict_rejects_list_shaped_return_annotations --offline` passed.
- `target/debug/lykn build` built the real packages used by the project import map.
- `deno test --config project.json -A test/forms/return-annotation-shape.test.js` passed: 2 tests; positive cases compiled and ran in Deno with expected output.
- `cargo fmt --check`, `deno fmt --check test/forms/return-annotation-shape.test.js`, `cmp packages/lang/classifier.js crates/lykn-lang/embedded/packages/lang/classifier.js`, and `git diff --check` passed.

The full canonical `make check` remains with the arbiter. No full Deno formatter check is claimed for the established JS classifier files; their existing formatting differs outside this focused change.
