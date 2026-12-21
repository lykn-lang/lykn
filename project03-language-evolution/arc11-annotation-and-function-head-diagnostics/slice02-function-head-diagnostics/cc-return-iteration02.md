# CDC follow-up — nested function diagnostics in executable roles

## Design and result

The broad raw-tree nested header walk was removed. The original
`walk_nested_fn_params` implementation is restored. Nested source-function
failures now come from the one result returned by the existing nested
classifier attempt in `LexicalOwners::observe_expr`, which is only reached for
expressions selected by its existing role-aware analysis walk. The observer
retains only `func`/`genfunc` diagnostics classified by a predicate over shared
classifier message constants for missing/non-atom names and list-shaped return
annotations. It does not reclassify or duplicate diagnostic text.

Collected diagnostics are appended to analysis diagnostics. The owner walk's
empty-ADT fast exit remains for non-strict mode; strict-source walks proceed
without ADTs so source diagnostics still run.

## Focused checks

With the requested offline Cargo environment:

- `cargo fmt --all -- --check` passed.
- `cargo test -p lykn-cli check_rejects_nested_named_function_header_errors_only_in_code` passed. It covers nested `func` invalid/missing name, nested `genfunc` invalid/missing name, list-shaped returns in nested functions and method bodies, an anonymous `fn` error in a method body, and the same invalid name with a local ADT.
- The same test confirms green checks for the class method, class parameter, object pattern `#o((func (+ 20 22)))`, import local, type constructor, kernel function parameter, let binding, quoted form, and an unrelated nested function error.
- `cargo test -p lykn-lang nested_void_validation_respects_quote_and_bound_form_heads` passed, confirming the prior fn-family quote/bound-head behavior remains.
- `git diff --check` passed; the pair worktree was clean at HEAD `ee48ef22b25b24bd97e9b6913c0c2dd5e60e9d3e` after integration.

The full canonical gate is owned by the arbiter.
