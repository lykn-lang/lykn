# L3.1 implementation assignment

Read the [slice plan](slice-plan.md), [arc plan](../arc-plan.md), the
[census findings](../artifacts/migration-census-close.md) and
[priorities](../artifacts/migration-priority-review.md). Read each repo's
AGENTS.md, compiler skills/lykn/SKILL.md, related docs/guides, and the
applicable Rust or JavaScript/Deno and testing skill guidance. Read the
baseline checking and matching code owned by your lane before editing.
Record each read extent and the source-backed contract in your handoff.

No Python execution. Author research and replay tooling only in Lykn.
Shell is for direct commands and file lifecycle. Use real tests,
compilers and output. Edit each lane's own files and coordinate shared
fixtures or generated copies through integration. No promotion or push.

## Native lane

Own Rust source and native regression tests. The L2 construction checker
in analysis/parametric_construction.rs collects callable signatures and
walks expressions with expected types. Generic qualified pattern heads
currently fall into its value-escape logic on a tail. Handle real match
syntax as control flow, walk the subject once, and keep patterns out of
value inference. Use lexical resolution and existing match ownership and
coverage in match_subject, lexical_owners and match_check. Reuse the L2
instance and Arc10 occurrence/invalidation seams where possible. Arm-local
substitution must remain scoped. Thread the existing explicit return
expectation to its operand even in a statement-bearing form. Do not
introduce general inference from arbitrary callable results or applied
return support outside the current composition instruction.

## Public and Book lane

Own packages/lang JavaScript sources, matching Public/browser regression
tests and paired Book sources. Trace authenticated pattern requests and
resolved owner identities in expander-core.js and its existing coverage
path. The Public L2 callable walker currently short-circuits primitive
returns. Visit explicit-return operands and implicit tails through the
same eligible match proof, while preserving emitted shape and runtime
order. Keep embedded/generated compiler copies for integration. Use real
Book fences in §§10.3/10.8. Preserve the concrete runnable example and
use a complete applied example with matched numeric and string consumers.
Demonstrate missing case and incompatible use as deliberate negatives.

## Shared verification contract

Use authenticated lexical case and stable match/arm/binding identity.
Separate owner proof, ordered applied arguments and current payload.
Allow concrete payload inference only when the existing construction and
local call evidence supports it, including mutation and alias/escape
invalidation. Do not use the formal annotation as proof on its own.
Require full declared family for proved subjects, retain fallback and
defensive runtime behavior, and do not infer concrete types from open
host objects. Match patterns are syntax, not erased constructor values.

Replay the census explicit return and tail examples and add equivalents
in statement, binding and argument positions. Complete examples give
the original runtime result. Omit one sibling for a compile-time
missing-case diagnostic. Feed a proved numeric field to a string sink
for a compile-time incompatibility. Keep a writable replacement and
frozen control, shadowed form head, quote, expanded match, unrelated
owner, arity, zero-field, alias and same-instance join. Probe each
supported assertion mode and actual route. Escalate a proof requiring
wider syntax, a new trust assumption or an unresolved browser cap.
