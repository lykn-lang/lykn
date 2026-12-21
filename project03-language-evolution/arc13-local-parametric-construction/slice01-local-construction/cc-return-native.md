# Native Rust L2 handoff

Date: 2026-12-21

## Delivered

- C1 supports direct local generic ADT families with ordered type arguments,
  primitive constructor payload facts, fully applied typed-bind context, and
  contextual `Result:Ok` / `Option:None` construction. It keeps one ordinary
  runtime owner per family and erases static arguments.
- C2 adds nested and regular recursive substitution, direct binding facts,
  conservative invalidation at opaque calls and writes, exact normal-branch
  joins, literal boolean reachability, and keyword `:else` recognition.
- C3 supports direct local named single-clause `func` boundaries with fixed
  positional parameters. Applied formal annotations check direct call
  arguments; applied return annotations check normal exits and explicit
  returns. Function call results do not create constructor facts. Applied
  signatures with aliases, exports, shadowing, unsupported clauses, or other
  escaped uses receive a diagnostic.
- Applications on non-parameterized local owners are rejected even when the
  unit declares no generic owner.

## Verification evidence

- Native integrated replay: **64 sources / 320 route checks passed** (arbiter
  replay, C3).
- Focused analysis tests: `cargo test -p lykn-lang
  analysis::parametric_construction::tests -- --nocapture` — **20 passed**.
- Clippy: `cargo clippy --locked -p lykn-lang -p lykn-cli --all-targets --
  -D warnings` — passed.
- `cargo fmt` completed before the final focused test and clippy runs.

The integrated replay exercises real CLI modes and outputs. Full workspace
validation is left to the arbiter’s final `make check` and independent tests.

## Main implementation points

- `compiler/crates/lykn-lang/src/analysis/parametric_construction.rs`
- `compiler/crates/lykn-lang/src/classifier/forms.rs`
- `compiler/crates/lykn-lang/src/ast/surface.rs`
- `compiler/crates/lykn-lang/src/emitter/forms.rs`
- `compiler/crates/lykn-cli/src/compile.rs`

Static constructor facts are analysis-only. Runtime ADT representation remains
the existing nominal owner and is shared across applications. No generic
`.d.ts` surface is claimed.

## Deliberate limits

Patterns, `let`-local generic facts, imported/exported proof receipts,
foreign or mutable flow, aliases, dynamic/computed callable access, multi-clause
dispatch, defaults/rest/destructuring callable proof, and function-call result
inference remain outside this checkpoint. The complete callable contract and
cross-module delivery still belong to their receiving stages.
