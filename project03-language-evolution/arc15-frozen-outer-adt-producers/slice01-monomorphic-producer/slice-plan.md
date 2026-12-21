---
project: project03-language-evolution
arc: arc15-frozen-outer-adt-producers
slice: slice01-monomorphic-producer
status: complete
version: "1.1"
planned-release: null
---

# F1.1 · prove one isolated monomorphic producer profile

[Verified privately](closing-report.md) on compiler `e286159c` and
Book `68939ec`.

Compile a defining module that constructs a qualified `Reading:Recorded`
and its `Reading:Missing` singleton, first in the current profile and then
as a selected `outer-case-frozen` v2 producer. Cross-check both modes with
the same measurement input. This slice closes a local producer proof
before the export/d.ts and parametric slices broaden the candidate.

Use [release controls](../artifacts/preflight.md). Before code, align native
and Public around a single profile enum and an explicit declaration
selection in the producer build. Route the actual check, compiler output
and browser fixture through the same resolved selection. Use separate scratch
targets and force one cache read in each profile after building the other.
Reject missing, unknown or contradictory profile input on the opt-in path.
Keep real default targets byte-identical when the trial succeeds or aborts.

| Witness | Required observation |
| --- | --- |
| Source ownership | Same source and unchanged case spelling across both outputs. Add an unrelated qualified use, names that shadow owner/member or host bindings, and an unselected flat producer. A qualification alone cannot upgrade a defining declaration. |
| First escape | A real fielded factory returns a frozen case with all declared fields. Verify argument evaluation once and in order, and that a failing checked constructor throws before it returns a case. For changed writes use actual values and descriptor differences. Test addition, field deletion, redefinition, and a different prototype with real Reflect/Object operations. |
| Caller behavior | Compare `Reflect:set`, strict JS assignment, and a real sloppy JS assignment to the same outer field. Check remaining value and return/error. Reject a same-type replacement through a known direct Lykn write or local alias in checked and stripped compilation. Ordinary or unknown external objects retain their observed semantics. |
| Shallow boundary | The case and a second alias refer to the same measurement object. Mutate that object through the alias and observe the new grams without changing the case's field reference. Reconstruct via `Reading:Recorded` to replace the field with a different measurement reference. |
| Identity and checks | Fielded factories give new instances, singleton reads agree, local brands resolve to the actual owner, independently loaded modules keep distinct tokens. Checked assertion errors and stripped behavior follow the existing field validation policy. Freezing survives stripping. |
| Toolchain and size | Native checked/stripped, staged strict Public and the actual browser artifact all execute. Exercise the existing safe host capture on a module with a lexical shadow and on the cold embedded route. Compare default artifact hashes and run the official browser size gate at the first working checkpoint. |

Book §10.2 introduces the two producer builds immediately after the
fielded-case example. §14.4 uses the same `Reading` to test three operations
in order: changing its own field, editing the object its field refers to,
and constructing a replacement. A normal release build executes the
writable witness. Verify the frozen lesson against an actual v2 compiler
candidate and label the trial profile explicitly. Use the prior private
[shallow-freeze lesson](../../../project11-adt-research/arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/book-receipt.md)
as teaching material and compare against the promoted Book before reusing it.

Use the [arc ledger](../ledger.md) for gate state. Public v2 owner/case
exports, readonly declaration consumers and local applied producers have
their own slices after this proof.
