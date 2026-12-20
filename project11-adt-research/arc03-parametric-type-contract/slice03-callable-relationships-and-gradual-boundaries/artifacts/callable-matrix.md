# Callable relationship matrix

**Proposed outcomes, not current compiler results.** Signatures use the
accepted S02 Option A and typed bind. For every generic call, instantiate
fresh variables from that function declaration. A successful call cannot
repair an invalid definition.

## Definitions and ordinary calls

| Witness | Proposed relationship | Falsifying case | Repair |
| --- | --- | --- | --- |
| `identity<A>(A) -> A` | Check the body with rigid abstract A. Calls instantiate A independently. | Uncalled `always-forty-two<A>(A) -> A` returns `42`. | Reject at the body return. Return the argument or write a truthful concrete function. |
| Repeated calls | `(identity 42)` is `number`; `(identity "tea")` is independently `string`. | Reusing the first call's solution makes the second fail or turns A into a union. | Allocate a fresh instantiation per call. |
| Named generic value in a monomorphic callback slot | `(bind (:function (:number) :number) copy-number identity)` instantiates identity once for that context. | Reusing that binding as string-to-string silently re-generalizes it. | Reject the second use; make a direct generic call or bind a second monomorphic instance. |
| Generic value without expected type | A generic declaration is not first-class polymorphic data. It cannot be stored in an unannotated binding and generalized by inference. | `(bind saved identity)` is later used at unrelated types. | Require direct call-site instantiation or a complete monomorphic function-type context. |
| Recursion | A generic named function's recursive call uses the same abstract parameter identities as the declaration. | A recursive call changes `A` to `List<A>` to make progress. | Reject polymorphic recursion in S03. Use an ordinary monomorphic helper or design explicit syntax in a later reviewed slice. |
| Mutual recursion | Do not infer a mutually recursive polymorphic group from separate declarations. | Function A refers to later generic B, and B calls A at a different instantiation. | Keep this unsupported/deferred; add an explicit group and shared checking rule only after a concrete consumer justifies it. |

## Helper argument-to-result tracing

| Helper | Input evidence | Callback relation | Output | Falsifying case and repair |
| --- | --- | --- | --- | --- |
| `map-result<A,B,E>` | `Result<A,E>` fixes owner, A and E. | `A -> B`, called once only for Ok. | `Result<B,E>`; Err and its E are preserved unchanged. | `string -> B` callback where A is number: reject at callback input; annotate/adapt it to consume number. |
| `map-error<A,E,F>` | `Result<A,E>` fixes owner, A and E. | `E -> F`, called once only for Err. | `Result<A,F>`; Ok and its A are preserved unchanged. | Applying the error converter to Ok falsifies the case relation; call it only in Err. Wrong F result: return F or supply an explicit conversion. |
| `and-then-result<A,B,E>` | `Result<A,E>` fixes A/E. | `A -> Result<B,E>`; same nominal Result owner and exactly the same E. | `Result<B,E>`. Err skips the callback and preserves its payload. | Callback returns `Result<B,F>` for unrelated F: reject. Map its error explicitly to E (or convert the existing error to F) before sequencing. |
| `fold-result<A,E,R>` | `Result<A,E>` chooses one branch. | `A -> R` and `E -> R`. Only the selected handler runs, once. | R. | One handler returns number and the other string: reject at the later normal result. Repair one handler or declare/derive one valid common R. |

All callback parameters and results are monomorphic for that call. A callback
cannot be asked to serve many independent A values by one `:function` slot.
Errors are nominal or otherwise exact under the established type relation;
`and-then` adds no implicit union or conversion. For a pipeline whose steps
have `FileError`, `ParseError`, `DecodeError`, and `ValidationError`, map each
to an explicit `ConfigError` variant immediately before sequencing. Preserve
the original cause and path. A thrown exception remains an exception.

## Inference, joins, variance

| Situation | Proposed outcome | Counterexample | Repair |
| --- | --- | --- | --- |
| Input and callback determine all variables | Unify all evidence with exact binder identity and nested owner application. | An input fixes A=number, callback requires string. | Reject at callback input; show both constraints and their source spans. |
| Return context fills an absent output parameter | A complete expected type can solve a parameter not determined by inputs, then checks the output. | `Result:Ok 42` supplies T but no E. | Add a complete typed bind/return expectation or a normal Err branch. No implicit `:any`. |
| No context | Leave unresolved type parameters unresolved and report them in declaration order. | A bare `Result:Ok 42` has no evidence for E. | Name `Result.E` and show a fully applied typed-bind correction. |
| Normal branch join | Pool constraints from all normally returning branches before reporting holes; diagnose contradictions deterministically at the later branch. | Two normal `Result` branches use incompatible T or E. | Convert explicitly or make the branches agree. |
| Nonreturning branch | A branch that always throws contributes no output type. | `if ok (Result:Ok 42) (throw err)` is incorrectly treated as carrying an Err type. | Keep `E` unresolved until another normal branch or expected result supplies it. |
| Callback variance | Propose contravariant inputs and covariant outputs only for explicit safe subtyping; where no subtype relation exists, require exact types. Containers remain invariant. | A callback only accepts string in an A=number slot, or a `Box<number>` is widened to `Box<any>`. | Reject the callback mismatch; reject container widening. Explicit dynamic use loses the static relationship instead of acting as a subtype. |
| Fold join | Both callbacks constrain the same R; throws do not contribute a result. | OnOk returns string, OnErr returns a number. | Convert one branch explicitly or choose a common declared type that both satisfy. |

Argument constraints and expected-result constraints must agree. A concrete
return expectation cannot erase a contradictory argument constraint. Error
messages should report the type parameter (for example, `map-result.B`), the
expected and actual type, and the argument/branch that introduced each.

## Dynamic and mutable boundaries

| Boundary | Proposed rule | Falsifying case | Repair |
| --- | --- | --- | --- |
| Explicit `:any` | Only authored `:any` opts a position into dynamic behavior. It is not a top/bottom type or an inference fallback. | Unknown input silently makes `identity` infer A=`any`; existing `Option<number>` widens to `Option<any>`. | Keep unknown distinct; reject invariant widening. Spell dynamic type at the boundary and accept loss of relationship there. |
| Foreign object or helper | Matching a public `tag`, case spelling, or shape establishes no Lykn owner, A/E, or callable relation. | Copied JS `Ok` data is treated as typed Result. | Validate the exact boundary value or use a trusted versioned Lykn interface (S04). |
| Constructor payload | Owner/case identity and current payload validity are separate. A constructor can establish both initially; a later write changes only payload evidence. | A number payload is mutated to string, but a match still reads it as number. | Invalidate/revalidate payload fact; do not infer the argument from the tag. |
| Unknown call or escape | Arguments, writable storage and escaping captures follow Arc10 invalidation rules. A callback signature alone is no purity/effect guarantee. | Callback captures another alias to the input Result, mutates its payload, and the caller returns the pre-existing Result as still `Result<number,E>`. | Invalidate the affected alias. Copy/reconstruct or validate on re-entry; only a real reviewed effect summary could preserve the fact. |
| Runtime assertions | Static generic checks run in checked and stripped compiles. Runtime checks may enforce concrete boundaries only where implemented. | A fact depends only on an assertion removed by stripping. | Do not claim stripped-runtime validation. Use an ordinary source check and fresh construction, or retain checks. |
| Export declarations | Future declarations must preserve owner identity and generic input/output relationships. Current `Function`/`unknown` output is not a generic promise. | Exported `identity` declaration degrades to `Function`, or `Result<T,E>` helper return becomes unknown. | Preserve quantified function signature and nominal application in trusted declarations; otherwise consumers treat import as unknown and validate it. |

The real release preflight demonstrates several counterexamples already:
an uncalled primitive-return mismatch compiles; a wrong callback type can
compile and fail only when invoked; a callback can mutate a captured
container alias; stripped code removes a dynamic binding guard; a foreign
module can mutate a payload; and a structurally matching unbranded value
does not become the local owner. See the S01 current-type report, Arc10
mutation/escape close, and the S03 [release-control receipt](release-controls.md).
These are current observations, not outcomes of the proposed generic model.

## Chapter 10 handoff

The private chapter progression already carries the needed reader examples:
current local Option/Result first, parameterized types and typed binds next,
then missing/null/invalid configuration distinctions, explicit per-step
error mapping, a REST result, and finally callable composition. Keep the
walkthrough's configuration loader, REST lookup, cache/web UI, and typed
helper relationships in place. Mark future callable/type syntax as a design
preview; isolate current runnable blocks from skipped future examples.
Preserve the generic setting through both HTML and EPUB review. S03's
proposal supplies the relationships; the paired Book revision still needs
human reading and renders before CA-04 closes.
