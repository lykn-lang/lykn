# LS-04 correction — canonical native typed binding slots

Same Luna 6 High CC / Sol 6.1 High CDC, callbacks worktree and LS-04 assignment.
Lead explicitly authorizes resolver.rs, binding.rs and focused native tests as
a bounded prerequisite. Preserve fc890a superseded: 79 module tests do not
justify interpreting BindingDef as a use. ast/sexpr.rs says it never dispatches.

Required-full: this prompt, slice-plan.md, ledger.md and cc-prompt-ls04.md.
Required-section: resolver grouped_bind_slots, scoped_let_slots and their resolve
callers; binding source pair/let traversal; ast/sexpr NameRes definition; matching
tests. Load complete function bodies and record ranges/readback in
artifacts/cc-local-signatures.md before dependent work. Input is dirty LS-04
on 4d6dcb27; record actual hashes. Main assignment constraints remain active.

Cause: keyword-only slot indexing treats an exact list annotation as a name
and can mark initializer identity BindingDef. Reordering two slots changes
acceptance. Lead identity-inputs generic-let/generic-let-wrong and 12
layout-inputs are witnesses. Fact-gated unresolved use is no substitute for
correct source roles.

Recommended: one internal source-binding slot decomposition shared by canonical
binding traversal and grouped/let resolution. Recognize typed annotation slots
using existing type syntax; retain caller-specific minimum-length/completeness,
initializer order and scope restoration. Definitions stay on actual names;
value references stay references. Remove the new BindingDef generic allowance.
Audit whether Unresolved allowances introduced solely for this slot bug can
now be removed. No wider spelling lookup or module authority. Unknown locals
still mask outer callable evidence explicitly.

Test exact generic let and first/last grouped/let layouts, BindingDef on each
introducing name, BindingRef on initializer/use, alias order, shadowed generic,
nested/sibling scopes. Preserve patterns/discards/raw kernel/reserved names and
imported provenance. Run focused resolver/binding tests and full native module,
format touched Rust, compare mirrors and freeze exact hashes. Lead supplies
fresh CLI/full gates; no competing release build. LS-05 module host-argument
and result work and S02d size edits remain held.

All helper/script/orchestration/validator/evidence/JSON/command logic is Lykn.
No Python execution, Ruby, Fennel, handwritten JS/Node tooling or shell logic.
Rust product/tests and native CLI/simple lifecycle allowed. No Git/make clean,
bin replacement, API/syntax/cap/metric changes, other worktree/Book edits,
delegation/model change, merge/push/publish or external action. Preserve red
tests and malformed shadow fixture failure. Original five-cycle bound remains;
report unresolved issues before widening.
