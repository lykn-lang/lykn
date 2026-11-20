# S07 core checkpoint independent verification

**HOLD on source proof.** Independent CDC Sol 6.2 High reviewed Luna 6 High's committed test-only prototype in Autonomous Mode. Fresh focused execution passed all five selected tests. The in-scope branch and callee traversal findings below block acceptance of the current core. NI-01 through NI-07 remain open.

## Source and reproduced checks

The inspected `codex/qualified-adt-core` worktree was `/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering`. HEAD was `91e6df7b15edfb49ded5b6dcd6a207020f12ad93`, tree `45f690b68d792a453716b5ceb9aa393a0c005869`, direct parent `a170be580888198ec7da1a99c4731a1d177157a1`. Source status was clean before and after. The commit has the required adjacent co-author trailers. The diff contains exactly three paths.

| Path | Observed change |
| --- | --- |
| `crates/lykn-lang/src/ast/sexpr.rs` | Test-gated private atom rename mutates the spelling in place and preserves metadata and span |
| `crates/lykn-lang/src/emitter/mod.rs` | Test-gated private module declaration |
| `crates/lykn-lang/src/emitter/runtime_names.rs` | New prototype and five tests |

| Command | Exit and result |
| --- | --- |
| `git diff --check a170be58 91e6df7b` | 0, empty output |
| `cargo test -p lykn-lang --lib emitter::runtime_names::tests` | 0, 5 passed, 0 failed, 0 ignored, 0 measured, 1224 filtered out |
| `cargo check -p lykn-lang` | 0, no diagnostics |
| `deno --version` | 0, Deno 2.9.6 on aarch64-apple-darwin |

The selected tests were `unsupported_recognized_structural_roles_fail_closed`, `selected_operator_head_keeps_writer_dispatch`, `exact_spelling_shadowing_and_escaped_physical_collision_are_distinct`, `tagged_bound_callee_rewrites_and_fresh_plans_are_deterministic`, and `executed_shadow_foreign_hoist_tdz_defaults_and_dispatch_witnesses`. The tests executed 11 generated `.mjs` modules through Deno. The runner invoked `deno run --no-config --no-remote --cached-only --no-npm --deny-net --no-prompt` on each temporary module. The table records outcomes asserted by the reproduced tests. The harness captured subprocess output internally and reports the rejection by error class and nonzero status.

| Witness | Required and reproduced result |
| --- | --- |
| Outer `some-name` with inner `someName` parameter | Exit 0, `1\n` |
| Same exact spelling shadow control | Exit 0, `2\n` |
| Unicode-escaped parameter with the same physical preference as `alpha` | Exit 0, `1\n` |
| Free `someName` next to local `some-name` | Exit 0, `41 1\n` |
| Call to later function `helper` | Exit 0, `41\n` |
| Same-spelling lexical self-initializer | Nonzero status with `ReferenceError` on stderr |
| Defaults excluding body-only lexical and var bindings | Exit 0, `15\n` |
| Scalar defaulted parameter and same-exact body var | Exit 0, `5\n`, with two `item` binding IDs asserted separately |
| Selected `+` form with a binding of that spelling | Exit 0, `3\n` |
| Surplus scalar `const` operand | Exit 0, `1\n`, with emitted `const someName = 1` asserted separately |
| Normalization collision and tagged bound scalar callee | Exit 0, `41\n` |

## Source findings

1. **Blocking. An implicit if arm omits its direct lexical declarations.** `runtime_names.rs:568–582` constructs a block scope but calls `visit_expr` on a non-block arm without `predeclare_direct`. `codegen/emit.rs:729–738` writes the implicit braces. With `(const some-name 41) (if true (const someName some-name))`, the inner definition gets no occurrence entry and remains physically `someName`. The initializer resolves to the outer binding and also emits `someName`, predicting a TDZ in the rewritten module. The explicit `(block (const someName some-name))` arm takes the correct sequence path. Require both arm shapes to execute successfully and a same-exact self-initializer to keep its TDZ.
2. **Blocking. Ordinary computed-callee descendants are skipped.** `runtime_names.rs:372–380` applies `visit_atom` to a head even when that head is a list. `codegen/emit.rs:233–248` emits non-atom heads as real expressions. In `(= globalThis:someName 41) (const some-name 1) (console:log ((=> () someName)) some-name)`, the only free `someName` read lives in the IIFE callee. The plan misses it and leaves the preferred local physical spelling available, predicting `1 1` instead of `41 1`. Require the real computed-callee output and retain the tagged atom-callee control.
3. **Blocking identity error masked by coallocation.** Simple parameters and ordinary same-spelled `var` share the parameter ID when `declare_var` reaches the parent (`runtime_names.rs:106–135`). A direct body function or generator instead enters the body scope via `declare` (`:188–200`, `:452–459`). In `(function owner (item) (function item () (return 7)) (var item) (return (item)))`, parameter, declaration, and var are one runtime identity. The prototype yields a parameter ID and a separate body ID, then gives both the same text. Verify one ID in this case, distinct IDs with scalar default expressions, and distinct IDs for a nested block-local function. The split and unsplit rules follow `docs/ecmascript-2025/10-ordinary-and-exotic-objects-behaviours.md:707–750`.
4. **Consumed-slot mismatch.** `runtime_names.rs:323–342` visits any present operands of `?`, `=` and compound assignment. The writer only consumes operands when it has at least three for `?` or two for assignments (`codegen/emit.rs:1048–1074`, `:1161–1168`). A standalone `(? someName)` or `(= someName)` can reserve a phantom free name beside `(const some-name 1)`. Require a byte or plan-level control for both missing required and surplus operand slots. A partial parameter `(default item)` has the same shape mismatch: the planner collects a definition and splits the scope, while the writer consumes neither argument unless it has the default value (`runtime_names.rs:467–475`, `:522–544`, `codegen/emit.rs:1363–1370`).

These findings are source findings with discriminating inputs. The focused run did not contain those inputs. It did execute the positive and negative witnesses in the table.

## Reviewed invariants and remaining boundaries

- Occurrence paths key definitions and ordinary uses. Direct lexical names for real statement sequences and var sites in consumed `block` and `if` paths are precollected. The var scan stops at callable boundaries. Named expressions use a private child scope. The async branch uses the writer's raw first callable marker, and an async declaration path records its outer binder before sibling visits. The focused tests execute neither async nor nested branch-var hoisting. Add runtime proof while correcting the in-scope traversal.
- The scalar defaulted parameter gets a distinct body-var binding with an exact-spelling allocation group. The scalar simple-parameter case reuses the parameter ID for var alone. The top-level var and direct module/function hoisting paths otherwise preserve repeated sites. Both `let` and `const` participate in lexical precollection for actual sequences.
- Allocation reserves actual foreign physical keys before ordinary choices, tests decoded Unicode collision behavior and reserves all preferred keys against fallback. The committed test hits the occupied `someName__lyknName0` fallback and requires `someName__lyknName1`. The resolver keeps a chosen form head structural and a tagged atom call executable. Scoped interference and opaque diagnostics belong to the reviewed activation design at planning `9a3644fd`.
- Positional `undefined` needs a resolved admission rule before activation. `declare` accepts its spelling but `visit_atom` excludes every use (`runtime_names.rs:86–104`, `:598–605`). The reader and writer admit the JavaScript binder in a raw-kernel parameter. `(const undefined! 1) (function pick (undefined) (return undefined)) (console:log (pick 2))` can thus rename that parameter without its reference. Separate explicit admitted bindings from compiler-generated literal `undefined` when settling the checkpoint's literal requirement. Preserve the low-level raw writer behavior.
- The reachable implementation is confined to tests by `#[cfg(test)]`. The source proof and plain `cargo check` agree on that boundary. Compilation, protected-root reconciliation, opaque-member diagnostics, plain-kernel transport, DTS and package behavior remain activation and final acceptance work. No aggregate suite ran at this checkpoint. No source edits, commits, integration, or remote actions were performed by CDC. All command invocations terminated and the exclusive build can return to root.
