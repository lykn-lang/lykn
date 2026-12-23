---
project: project03-language-evolution
arc: arc16-local-parametric-callables
slice: slice01-rank-one-definitions
status: complete
version: "1.0"
planned-release: null
---

# C1 · prove a named function before any use

[Accepted privately](closing-report.md) after correction 03.

**Integrated review** · [Correction 01](cc-prompt-iteration01.md)
consolidates the initial scope and invalidation findings. Treat each
compiler draft and test revision as evidence under this assignment.
[Correction 02](cc-prompt-iteration02.md) isolates the subsequent CLI
test migration and legacy diagnostic preservation.
[Correction 03](cc-prompt-iteration03.md) addresses the independent
review's diagnostic findings. Distinguish the cause and the two
constraint origins even where an existing check already rejects.

Use the [assigned private pair](../arc-plan.md) and [prompt](cc-prompt.md).
The [matrix](../../../project11-adt-research/arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-matrix.md)
and [contract](../../../project11-adt-research/arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-contract.md)
supply the controls. Use the accepted decision for exact equality.

1. Replay the old L0b head rejection and ordinary controls. Admit only
   explicit, local, top-level, synchronous fixed positional named functions
   with complete signatures. Resolve lexical type binders and values.
   Keep ordinary, malformed, method, key, macro and multi-clause controls.
2. Check once with rigid variables, including all normal exits in admitted
   bodies. Reject a constant identity even uncalled or only called with a
   number. Allow same-instance self-recursion. Reject changed or mutually
   recursive instances. Keep unknown evidence distinct from explicit dynamic.
3. Instantiate at each direct use, constraining arguments and immediate
   expected result together. Demonstrate identity at two types, repeated
   parameter agreement and contextual empty Option. Assign identity to an
   exact function slot once. Reject untyped escape and incompatible reuse.
   Preserve the existing applied type, mutation and foreign boundaries.
4. Test on both compilers, including stripping. Keep one erased JS function.
   Explicitly diagnose unsupported shapes before erasure. No broad inference,
   runtime tags for type parameters, generative specialization or new ABI.
5. Pair compiler and guides 00/06 with Book §7.1
   `src/part2/chapter7/1-func.md` and §10.2
   `src/part2/chapter10/2-type.md`. The coordinator writes and Sol 6.1 High
   CDC reviews a truthful identity, failed definition, repair and a context
   for a zero-payload result. Check negative diagnostics, executable fences,
   rendered prose, navigation and nearby claims. See [criteria](ledger.md).

Review the smallest coherent increment when a construct needs a larger
compiler design. Keep unproved rows open. No silent fallback to dynamic
or expansion of the 108 KiB budget.

### Compatibility decision

Retain the L0b rejection for `(func (f A) :args () :returns :number :body 1)`.
No argument or expected result can determine A, and the accepted syntax
has no call-site type operand. Diagnose the unused type parameter at the
definition. A result-only parameter such as A in `(:Option :A)` is
observable and can be supplied by the immediate expected result.
