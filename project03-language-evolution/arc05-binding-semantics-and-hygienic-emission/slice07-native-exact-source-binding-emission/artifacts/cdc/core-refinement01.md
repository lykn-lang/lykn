# S07 core refinement 01 independent verification

Independent CDC Sol 6.2 High reviewed Luna 6 High's refinement in Autonomous Mode. The preceding HOLD's repairs reproduced in the test-only core. The one-operand `if` finding below must be corrected in the activation assignment and independently reviewed with that candidate. All seven NI criteria remain open.

## Pin and reproduced checks

The source worktree `/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering` was clean on `codex/qualified-adt-core`, commit `44b158c9ef15be65221cd526d986be915156f138`, tree `86ccf22ded92bf0df2fc63df9b19a9ab98b5acf6`, direct parent `91e6df7b15edfb49ded5b6dcd6a207020f12ad93`. The issued assignment is `cc-prompt-iteration01.md` at planning `cdf39db8`. Only `crates/lykn-lang/src/emitter/runtime_names.rs` changed. Both required co-author trailers are adjacent. The module declaration and private rename accessor retain their test-only gates.

| Command | Fresh result |
| --- | --- |
| `git diff --check 91e6df7b 44b158c` | Exit 0, no output |
| `cargo test -p lykn-lang --lib emitter::runtime_names::tests` | Exit 0, 6 passed, 0 failed, 0 ignored, 0 measured, 1224 filtered out |
| `cargo check -p lykn-lang` | Exit 0, no diagnostics |
| `cargo fmt --all -- --check` | Exit 0, no output |

All five original tests reproduced, including the 11 Deno subprocesses recorded in [core.md](core.md). The new `correction01_branch_callee_slots_function_identity_and_undefined` test adds 11 subprocesses for a combined 22, including two expected TDZ rejections. The runner invokes Deno on generated JavaScript from the real Rust writer. It captures each process result internally. The new inert-operator and block-local cases assert exact stdout and leave exit status implicit. The table distinguishes those cases from explicit status assertions.

| New execution | Reproduced assertion |
| --- | --- |
| Implicit `if` arm with distinct inner spelling | Exit 0, `41\n` |
| Explicit block arm with distinct inner spelling | Exit 0, `41\n` |
| Implicit arm with same-exact lexical self-initializer | Nonzero status with `ReferenceError` on stderr |
| Computed arrow callee reads a colliding foreign name | Exit 0, `41 1\n` |
| Incomplete `?`, `=` and `+=` operands | `1\n`, with the preferred `someName` spelling asserted separately |
| Simple parameter, body-hoisted function and var | Exit 0, `7\n`, one `item` binding ID asserted separately |
| Block-local function beside a same-exact parameter | `5\n`, two `item` IDs asserted separately |
| Async declaration | Exit 0, `41\n` |
| Nested arm var hoist | Exit 0, `41\n`, one `branch-name` ID asserted separately |
| Local `undefined` parameter beside `undefined!` | Exit 0, `2\n` |
| Free `undefined` beside `undefined!` | Exit 0, `undefined\n` |

## Source review of the preceding HOLD

- `runtime_names.rs:644–670` precollects direct declarations in an implicit one-statement arm at the existing occurrence path. Explicit blocks reuse exactly one block scope. The consumed var-hoist traversal still reaches nested branches and stops at callables (`:259–289`). The discriminating case now survives the former TDZ while the same-exact control still rejects.
- `runtime_names.rs:410–459` walks a computed callee as an expression before visiting call arguments. Atom callees retain the existing callee role and earlier dispatch. The computed-callee case now exposes the foreign occurrence to allocation.
- `runtime_names.rs:382–403` restores ternary and assignment minimum arity and retains writer cardinality for surplus operands. A partial `(default item)` does not define a parameter, visit a value, or split the var environment (`:537–574`, `:593–641`). Its internal control asserts both one `item` var binding and no split environment.
- `runtime_names.rs:138–163` shares the simple parameter ID for direct body functions, including selected async payloads (`:218–250`), when they occupy the callable var environment. Block-local functions take the ordinary lexical route. Scalar parameter expressions retain their separate body var identity and same-spelling coupling. The original default-coupling execution reproduces `5` with two IDs. The two new controls distinguish simple-coupled and block-local cases.
- Exact or free `undefined` reaches ordinary lookup at `runtime_names.rs:685–705`. Both opposite collision witnesses reproduce. The compiler-produced semantic sentinel audit is separately required for activation.

## One-operand `if` remains executable

The refinement prompt gave the wrong writer minimum. `runtime_names.rs:360–363` treats an `if` with only a condition as inert. Its new `incomplete_if` plan assertion encodes that rule. `codegen/emit.rs:706–725` consumes the condition whenever it is present. With a following statement, the generated header guards that statement. The statement-position classifier admits the shape (`classifier/forms.rs:394–414`, `:937–998`).

Canonical admission was independently exercised using the checkout's existing `target/release/lykn` binary. This is a baseline producer witness. The new planner cannot run on this route at the checkpoint. The exact stdin input was:

```lykn
(bind some-name 41)
(set-symbol! globalThis "someName" false)
(if someName)
(console:log "bare" some-name)
(kernel:if someName)
(console:log "escaped" some-name)
```

`target/release/lykn compile /dev/stdin --source-context-path .` exited 0. It emitted `const someName = 41`, assigned the string-keyed global `someName` to false, and emitted two `if (someName)` headers followed by the respective `console.log` lines. Piping the same producer command to `deno run --no-config --no-remote --cached-only --no-npm --deny-net --no-prompt -` exited 0 and printed exactly `bare 41\nescaped 41\n`. This is a separate Deno invocation from the 22 focused-test subprocesses.

The activation assignment must visit the consumed test as a free occurrence for both spellings of the `if` head. In this input the exact free condition then reads false and neither print runs. Retain the zero-operand inert control, the existing implicit and explicit arm regressions, and the other genuine incomplete-operand controls. Root confirmed that this correction will be included before production activation and independently reviewed with that candidate.

Source status was clean at handback. Build and runtime commands reached terminal status. Exclusive build ownership returned to root. This review did not run aggregate gates or edit product source.
