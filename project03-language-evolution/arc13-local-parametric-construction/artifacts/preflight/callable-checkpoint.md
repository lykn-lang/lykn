# C3 · bounded callable context preflight

2026-12-21. CDC source/design inspection only; no implementation, new helper,
build or runtime claim. Stable references below are compiler L1 `06cc2343`
at `/private/tmp/lykn-pt-l1.d3UVPhLA/compiler`. I also inspected the evolving
C1 tree `/private/tmp/lykn-pt-l2.20yrFqgr/compiler`; its uncommitted construction
hooks are named explicitly and are not accepted evidence.

## Narrow delivery

The original P11 S02 matrix has eight callable cells: four constructor cases
at a return annotation and four at a parameter position. **Those cells do not
require inferring an applied type from a function call result.** Each return
example needs its local definition checked under the declared result context;
each parameter example needs the complete formal instance supplied to its
actual constructor argument. Runtime execution may observe the resulting
ordinary value without making that result a new static producer proof.

Recommend initially synchronous, named, single-clause local `func`, fixed
simple positional parameters, no quantification. Resolve exact lexical
bindings, retain complete owner/ordered argument identities, check all admitted
normal exits, and restrict applied-signature callables to checked direct local
uses. Hold aliases, export/foreign escape, dynamic/computed calls, defaults,
rest/destructuring extensions, multi-clause dispatch, async/generators and
mutually recursive proof groups unless separately implemented and verified.
Ordinary existing functions keep their current behavior.

This is a checkpoint envelope, not a redefinition of L2 or the accepted wider
callable contract. The eight matrix cells remain open until actually replayed.

## Existing paths and smallest extension

| Path | Observed behavior | C3 insertion |
| --- | --- | --- |
| Rust `classifier/forms.rs:2952` `parse_func_clause_from_args` and `:3031` `validate_return_annotation_shape` | Returns accept keyword annotations; all list returns are rejected. | Preserve a structural application in the same `TypeAnnotation.application` representation added by C1. Validate the owner/kind/arity semantically; do not merely remove the list guard. Keep malformed, primitive-headed and monomorphic applications rejected. Leave held callable forms explicitly rejected. |
| Rust `classifier/forms.rs:3794` `parse_typed_params_with_capture` | A list in formals is currently object/array/default/rest syntax; simple formals consume keyword/name pairs. | Recognize only a keyword-headed type application followed by one atom name as an additional two-element simple-formal shape. Preserve the four existing subforms and their consumption rules. Use the existing C1 `parse_type_reference`, retain source span/annotation occurrence and argument order. |
| Rust `analysis/lexical_owners.rs:777`–`:943` | Function/header observation captures lexical owner references using `FunctionLocator`; `root_binding` supplies source ordinal/span. | Reuse actual declaration/annotation occurrence identity. Neither the header owner nor a `BindingRef` tag by itself proves which function body or applied result is safe. A bounded signature table must follow the resolved declaration and reject shadowed/reassigned/escaping candidates. |
| Evolving Rust `analysis/parametric_construction.rs` and `analysis/mod.rs:279` | C1 checker runs after collection in strict-source analysis; it currently visits top-level initializers and explicitly holds callable bodies. | Extend this construction checker after C2 into an expected-type expression checker with a formal environment. Use return context for each normal body exit and formal context at eligible direct-call arguments. Avoid changing emitter logic into a second inference engine. |
| JS `classifier.js:88`, `:666`, `:1140`; `surface-helpers.js:2088` | `assertReturnAnnotationShape`, callable owner capture, `buildSingleClauseFunc` and `parseTypedParams` mirror the old restrictions. | Mirror the exact structural parser extension. Keep raw applied metadata until construction/body checking has consumed it. Existing `captureOwnerTypeRequest` at `classifier.js:631` handles keyword owner names only; it needs the actual owner head rather than `.value` from a list. |
| Evolving JS `expander-core.js:3297` `checkParametricConstruction`, called at `:3684` | C1 checks raw post-pass1 Source before pass2 and rewrites applied bind annotations for existing emission. | Extend this one construction pass to collect eligible named signatures and check bodies/arguments before annotation erasure. Respect lexical roles and the bound-head gate; a name-only scan cannot confer function identity. If macro expansion creates relevant syntax, settle it through the real expansion/provenance path or reject that unsupported candidate explicitly; do not manufacture proof from printed names. |

JS `expandDirectLexicalCall` (`expander-core.js:1905`) preserves actual callee
and argument evaluation order, including completion lifting/spread. It is not
a type-proof hook: `isDirectLexicalCallHead` checks a bound unqualified atom,
not a verified local body. Keep its evaluation plan unchanged and attach/check
context before destructive lowering loses the source callable/argument link.

## Proof boundary

Definition checking and call checking are separate obligations. A complete
formal annotation supplies an expected instance to a constructor *argument*;
it does not validate an arbitrary existing/foreign actual. An applied return
annotation supplies context to each normal exit; it does not prove a declared
result merely by appearing in the header. For these eight cells the simplest
policy is to keep all function-call result inference unavailable. If later
L2 cases consume such results statically, admit them only after an explicit
local body proof tied to that exact definition and its checked input premises.

For applied-signature functions, do not assume formal evidence survives a
write, opaque mutator/callback, capture or escape. A deliberately conservative
body envelope can hold these cases rather than introduce a general effect
analysis here. An uncalled wrong body must still reject. Returning a fresh
constructor, forwarding a formal, and returning unchecked JS are distinct
proof derivations; forwarding additionally depends on the actual argument's
current evidence and the absence of invalidating effects.

The existing guards do not discharge this obligation. Rust
`emitter/forms.rs:5763` prepares formal guards and emits return checks; JS
`buildSingleClauseFunc` does likewise. JS `surface-helpers.js:1304`
`buildTypeCheckFor` can select `ownerMembershipGuard`, which checks nominal
membership. Neither a nominal guard nor the shared owner token proves ordered
generic arguments. Guide05 ID-02 (`:73`–`:103`) explicitly says ordinary
return checks happen when called and disappear under stripping. Preserve that
ordinary behavior; C3's static checks must survive stripping without silently
turning every old return annotation into a verified signature.

Existing Rust match-subject proof (`analysis/match_subject.rs:3172`
`prove_subject`) and JS surface-type context settle constructors, aliases and
nominal owners, not arbitrary local helper-return body proofs. Do not widen
those match proofs as a side effect of admitting callable annotation syntax.
P11 S04 `interface-contract.md` distinguishes wire signatures from provenance-
bound receipts and reserves imported proof delivery for M2. No imported/trusted
receipt implementation is necessary or implied by this checkpoint.

## Discriminating acceptance

Replay the eight original return/formal cells on native check, checked and
stripped output, strict Public and browser; record non-strict separately.
Require actual execution of each accepted program. Add uncalled bad return,
wrong payload/owner/argument order, unresolved zero case without formal context,
shadowed same-spelled callee, aliased/exported callable, foreign result, mutated
formal and an opaque call before a forwarded return. The held cases must give
deliberate diagnostics; a nominal runtime failure is not static acceptance.
Retain malformed list returns, primitive/monomorphic application negatives,
old named returns and ordinary destructuring/default/rest controls. Include
normal joins and an abrupt alternative using C2's actual result traversal;
never infer all exits from the printed final form alone.

No new operator decision is required for the narrow eight-cell checkpoint
above. Propagating applied proof through arbitrary local results, admitting
escaped functions, or adding dynamic generic payload validation would enlarge
the proof/effect boundary and should return to CDC/operator before expansion.
