# S07 correction 03 — complete native writer roles and acceptance

Start at clean `62229a8c85aaff332dd7249ebf995747f2976082`, tree
`cd8cc2da37e4b01d36218e9e1e301c0db789fd05`, in
`contract-predicate-lowering` on `codex/qualified-adt-core`. CC remains
Luna 6 High. Independent CDC remains Sol 6.2 High. This is the third
formal pass under the existing S07 plan. Preserve the candidate, issued
prompts, failed aggregate checks and prior focused proof. NI-01–07 stay
open pending independent verification.

## Read and report

Read this assignment, the current slice plan and ledger, iteration02,
the binding and interop contract in `artifacts/root/activation-design.md`,
the CC activation record and the independent activation report in full.
Reconcile the held revision with `AGENTS.md`. Read the live consumed
sections of `codegen/emit.rs`, `codegen/names.rs`,
`emitter/runtime_names.rs`, `protected_host.rs`,
`classifier/mod.rs` and the actual native compile/check and JS-backed
test entrypoints. Read the relevant Rust guideline, test and evidence
guides from the original manifest. Return a concise intake readback
and receipt with the implementation result.

Use Lykn for authored scripting, validation and evidence processing.
Named Rust product tests may use the existing static JavaScript public
consumer style. Direct shell and Git remain available. Edit the existing
runtime-name planner and applicable private writer-name, protected-host,
classifier and CLI routes and their existing tests. Keep product API,
dependency and JSON schema scope as defined in iteration02. Preserve raw
kernel writer and one-form boundaries.

## Runtime scope and role corrections

1. In `predeclare_vars` and `visit_try`, match the actual structure
   consumed by the writer. A three-clause `for` can declare a hoisted
   `var` in its header. Record its binding in the callable or module
   before resolving reads and account for the writer's raw declaration
   dispatch in the header. The selected catch and finally are the last
   of each. The catch body begins after its parameter. The finally body
   begins immediately after the head. Use the same chosen clauses for
   precollection and occurrence visits. Other operands stay inert under
   the writer's cardinality checks. A label emits its first statement
   after its own name. Precollect an admitted var through that statement
   without entering its separate label namespace.

2. Model the legacy catch parameter shape that the writer emits. An
   admitted array or object binding uses actual definition and default
   roles. For a simple catch parameter with a same-exact-spelling `var`
   in its body, retain separate catch and outer hoisted VarEnv identities
   and couple their emitted name. An initialized declaration in the
   catch writes the catch local, while the hoisted var outside remains
   undefined. Use the existing deliberate coupling mechanism and
   keep different-spelling or out-of-scope cases distinct. Use the
   actual runtime outputs in the independent report as the oracle.

3. Resolve recognized bracket reference operands by exact Lykn spelling
   in their own lexical scope. `box[some-name]` has both a root and a
   simple executable index. Keyword dot method atoms such as
   `:child[some-name]` supply only an index read, with the receiver a
   separate writer operand. Visit both actual keyword call sites and
   reconstructed threading methods. Give multiple executable pieces of
   one atom separate private occurrence identities. Preserve the
   actual writer spelling for a free piece, and reconstruct a changed
   bound piece using the chosen physical spelling when composed text
   normalizes differently. Respect colon property and quoted key roles.
   Reuse existing identifier and escape handling. Preserve opacity
   and direct eval behavior for fragments that cannot be structurally
   identified. Any forced change to their observable physical binding
   keeps the approved source-located diagnostic. Require simple and
   opaque counterparts, narrowed free/opaque controls, and the
   distinct contextual bang spellings in both native and JSON output.

4. Record original shorthand roles before applying leaf renames.
   For expression shorthand, an actual physical rename uses the
   original normalized key plus the selected lexical reference.
   A changed shorthand `__proto__` is an own computed string property
   in an object expression. For object binding and assignment
   shorthand, use the writer's existing `(alias key local)` or
   `(alias key local default)` structure. Mark static keys as data and
   run full path-aware pattern tests for aliases and defaults that
   distinguish definitions from writes. A named-import shorthand
   whose local renames becomes `(alias originalRemote selectedLocal)`
   before the writer. Import paths, remote names and export public
   names keep their existing spelling. Apply all replacements that use
   original occurrence positions before expanding inline exports, or
   reconstruct the module once in original order after leaf rewriting.
   Test an early moved inline export and a later moved plain live export
   in the same package/module, with an importer and value change.
   Verify both public keys and declaration-file agreement. A named
   function emitted directly in `export default` is also a declaration
   of a module-local name. Predeclare it in the module and preserve
   the `default` export when its local spelling changes. Apply the
   same rule to supported named generator and async declaration
   wrappers. Anonymous or genuinely expression output keeps its
   expression scope. Reexports keep both remote and public names.

5. Complete the protected-host spelling/dialect separation in the
   actual pre-strip native reader route. `kernel:function` and escaped
   var declarations must contribute the same structural scope and
   hoisting facts as the consumed canonical equivalents. Normalize an
   escaped structural head for that node's processing, while preserving
   each child's own dialect. Keep the existing protected write negative
   control, unprefixed Surface equality control, exact-bound root
   controls, and physical final-kernel checks. Inspect the public
   JS-backed `compile_lykn_test_files` route separately. Preserve its
   prior syntax admission and policy across S07, with the downstream
   public compiler owning the public lexical decision. The existing
   strict and kernel-only per-expression classifier calls can preserve
   syntax preflight without selecting native exact host lookup. Verify
   actual rejected protected writes and actual public-policy controls
   before selecting the narrowest integration. Use a temp-owned
   `--out-dir` for `lykn test --compile-only` and separately replay its
   normal entry after fresh artifacts. Preserve source-located errors
   and the final physical validation on rewritten kernels.

6. Clear canonical Clippy's five needless range loops, one
   let-and-return and one single-element-loop using iterator bounds
   that preserve the emitted operand cardinalities and original
   occurrence indices. Update the stale test-only module header to
   describe the actual production phase and private scope. Preserve
   the earlier focused transport, live export, label, sentinel,
   generated-name, host support and opaque behavior. Cover any newly
   confirmed fixed writer roles in the independent activation report.

7. Keep the actual bound-call JSON witness, and handle a form-spelled
   foreign callee already selected as an ordinary call. Its physical
   foreign name must survive serialization as an inert spelling if the
   emitted writer dispatch would otherwise turn it into a form. Preserve
   the behavior of a genuine form with the same spelling. Test the
   selected call metadata through the raw JSON boundary using the
   existing private Rust test construction and public compiler consumer.

## Validation and return

First run the exact independent discriminators that drove the
correction through their intended runtime or check route. Use checked
and stripped `.lykn`, admitted `.lyk`, package and DTS, actual
kernel JSON then public writer, and pre-strip source checks as
applicable. Run `cargo fmt --all -- --check`, focused tests, and
canonical `make check` once the correction candidate is immutable,
with docs once and actual M6 command/status and comparisons retained.
Recheck cited paths and size at committed HEAD. Record focused and
aggregate counts from the real outputs, and record any denied,
failed or interrupted run alongside later evidence. Keep exclusive
source/build ownership and return it after terminal tests.

Commit exact named paths with `git commit --only -F` and a single
message file containing the two contiguous AGENTS co-author trailers.
Verify the actual parsed trailer block. The preceding malformed
candidate message stays in the history as an observed receipt.
Send immutable source revision, tree, changed-path census, test
commands and results, per-NI dispositions and artifact locations for
independent Sol. Root maintains planning and downstream bookkeeping.
