# Nested function diagnostics return

## Repair

Extended the existing `validate_nested_fn_params` walk to validate nested
`func`/`genfunc` headers through `validate_typed_source_function_header`, which
reuses the regular classifier for grammar and diagnostics. The walker follows
shared `FunctionRegions` paths for actual function bodies/default expressions
and `match_clause_scopes` for guards and bodies. It suppresses only the new
named-header check in quote/type data, function parameter slots and match
patterns. Existing anonymous `fn`/`lambda`/`genfn` validation still runs in
those contexts as before. No new public validator or compile validation group
was added, so existing group priority remains in place.

## Focused evidence

With requested PATH, DENO_DIR and offline Cargo settings:

- `cargo fmt --all` and `cargo fmt --all -- --check` passed.
- `cargo test -p lykn-cli check_rejects_nested_named_function_header_errors_only_in_code` passed. It covers nested malformed `func` names, nested `genfunc` names, and nested `func` return-list shape; it also confirms `check_strict` accepts:
  - `(type Example (func :number x) Missing)`
  - `(kernel:function f (func) (return func))`
  - `(let (func (+ 20 22)) (console:log func))`
  - quoted malformed-looking function data
- `cargo test -p lykn-lang nested_void_validation_respects_quote_and_bound_form_heads` passed, preserving the existing quote and bound-head behavior.
- `git diff --check` passed.

No full gate was run; the arbiter owns `make check`.
