# S02b readiness — design only, gate pending

No behavioral work is authorized until lead confirms S02a under-cap and green.
The frozen S02a candidate is f75a5961…, 114,686 gzip bytes, two bytes below the
unchanged cap. This establishes no usable budget estimate for S02b.

The first priority is the native pattern-shadowing soundness defect documented
in [local controls](../../artifacts/s02-local-binding-controls.md). Native
check_initializer evaluates the initializer, then returns for non-atom names
before clearing outer facts. Reuse crate::binding::binding_names_in_pattern with
BindingKind::Bind to invalidate every actual bound site after incoming-scope
evaluation. Keep property keys/discards excluded, alias/nested pattern sites
included and unrelated names intact. Do not infer component types from an
enclosing value. Array/object shadow cases must reject in checked and stripped
modes; no-outer rejection and untouched-name 42 are separate controls.

Next, carry exact local function signatures through existing do/let lexical
paths, preserving declaration identity and scope. Public classifyLocalBindings
currently recognizes only generic applied annotations; existing parseType /
sameFact / inferExpression and local/instance call machinery should be reused
for exact function annotations. No parallel binder/checker or wider module
authority. Audit native function_slots installation/restoration: local signatures
must not enter a top-level catalog or escape a lexical scope.

The native ordinary-body visitor currently installs Any for local names, while
infer_expr checks a let then returns no fact for the entire expression. Keep
these separate causal boundaries. A bounded callback-let result proof must not
silently become general ordinary-return inference. let-literal/let-number and
let-shadow-outer positives need exact results; do-erased must not prove numeric
capture from an explicitly erased initializer, matching let-erased. Preserve
initializer/effect ordering, finite-literal provenance and shadow restoration.

Use the original ST-04 local controls plus new array/object/group/alias/any
controls, standalone and beside a generic neighbor, wrong output including
skipped branches, wrong argument/arity and name shadowing. Track any genuinely
unresolved ordinary-return traversal as an explicit prerequisite. S02 remains
open until native soundness negatives, local obligations and teaching evidence
are disposed, with fresh functional/full/route and pinned size gates.
