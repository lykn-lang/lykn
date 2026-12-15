# Proposed return-only void admission

Status is proposed for explicit review. No compiler edit is authorized by this
note. Book authoring and generator design are independent.

Evidence is pinned to local source `codex/adt-typed-boundaries-11` at
`70db112d703b360a7735f8223c42ad25c674974b` in the assigned
`.worktrees/contract-predicate-lowering` home. D12 and independent root/CDC
replays agree on the current behavior.

The proposition is to admit void only in existing return-annotation positions.
Keep implicit and bare returns producing undefined. Preserve explicit returned
values, including ordinary/async functions and the already tested generator
completion values. Do not introduce generator return checking or claim every
explicit void return is undefined.

The eventual implementation should clarify source guide
`docs/guides/00-lykn-surface-forms.md` at its func return-policy paragraph.
Its current statement that void suppresses the return value should say that
it suppresses the implicit last-expression return and return-type check.
Explicit return values remain unchanged. The supported-annotation tables
there and in `05-type-discipline.md` already say returns only. This is a
small guide correction, not an expansion of the two Book authoring paths.

For recognized typed value positions, reject void at source classification.
These are plain/default/rest/destructured formal annotations and parent aliases,
constructor fields, single/grouped bind, typed local let, and generator yields.
Preserve existing form/shape validation. Once a valid annotation role is known,
the void placement error precedes literal compatibility checks and runtime
assertion emission. Native stripping must not change source admission.

Recommended diagnostic is `:void is only supported in :returns`, located at the
annotation keyword. Native uses the existing classification Diagnostic error.
Public Source uses its existing compile-time Error route. This intentionally
replaces the generic bind-literal mismatch when void is the misplaced annotation.
No raw keyword blacklist or new predicate semantics is proposed.

Native construction sites are `classifier/forms.rs` classify_bind,
parse_bind_group/classify_let, parse_simple_typed_params_with_capture,
parse_typed_params_with_capture and its nested parsers, parse_genfunc_clause
and classify_genfn. Keep the separate return fields in function/generator
clauses exempt. Public equivalents are classifier.js bind/group/let and yield
construction, surface-helpers.js parseTypedParams, and surface.js default/rest/
object/array parsers. Constructor emission already uses that typed-param parser.
Validate actual annotation roles there rather than scanning arbitrary syntax.

Current emitter/type_checks.rs and public buildTypeCheckFor otherwise send void
through generic tagged-object fallback. Real checked code rejects undefined but
accepts a foreign tagged object. Stripped code accepts both. Thus the proposed
change deliberately rejects programs that currently compile, even in stripped
mode. That compatibility decision must be accepted explicitly.

D12's explicit-spelling census has 75 hits, reconciled by CDC as 40 source return
annotations, 16 Markdown examples, 14 embedded return specimens and five prose
entries. It finds no value-annotation migration in that population. It does not
prove absence of generated or dynamically constructed annotations.

Acceptance should cover actual expanded value annotations, each recognized
placement, literal and nonliteral inputs, unchanged return effects and completion,
and legal object-key/quoted void data plus kernel void expressions. Native check,
compile and stripped compile must agree on rejection. Existing public/browser/
embedded routes must compose. Preserve unknown user-type behavior and all nominal,
ABI and wider traversal obligations. A scoped implementation prompt follows only
after this proposition and diagnostic ordering are accepted.
