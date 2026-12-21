# CC return — function head diagnostics

## Finding and repair

Pinned baseline `c2fdff160fb5e300373de03630dc3b5181bb5b9a` panics on
`(func (f A) :args () :returns :number :body 1)`. With `RUST_BACKTRACE=1`,
the panic path is `binding::walk_source_function` → `BindingOccurrence::project`
while `validate_reserved_names` runs. The shared
`lexical_regions::source_function_regions` helper treated any present second
slot as a function name path, including lists and other non-atoms.

The helper now only returns source-function regions when the required name
slot exists and is an atom. This prevents binding projection for missing or
non-atom names across its callers. Normal classification still reports the
existing `func`/`genfunc` first-argument diagnostic, now located at the bad
name span (`1:7` for `func`, `1:10` for `genfunc`). Valid atom names retain the
existing layout.

A distinct malformed-atom issue was also found: `(func || :args () :body 1)`
returns rc=0 and emits invalid `function ||()`. Per routing instruction this
was not broadened into identifier validation; it needs separate routing.

## Focused evidence

Commands run with the requested PATH, DENO_DIR and `CARGO_NET_OFFLINE=true`:

- `cargo fmt --all` — passed.
- `cargo test -p lykn-lang source_function_regions_require_an_atom_name_slot` — passed (1 test).
- `cargo test -p lykn-lang malformed_source_function_names_do_not_reach_the_native_binder` — passed (1 test).
- `cargo test -p lykn-cli non_atom_source_function_names_keep_located_classifier_errors` — passed (1 test; exercises both `compile_source` and `check_strict`, `func`/`genfunc`, list and missing-name slots, and source locations).
- `git diff --check` — passed.

The full arbiter-owned gate was not run.

## Remaining paired-check gap

A later probe showed a nested malformed source function in an outer function body
can fail compilation while `check_strict` succeeds, because the current
`validate_nested_fn_params` traversal only checks anonymous `fn`-family
parameter shapes. This was reported to the arbiter with the existing traversal
as a narrow candidate; no nested-traversal change is included here.
