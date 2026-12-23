# Review retrospective

The first passing gate contained a nondeterministic failure. A compiler
run with a single producer could not expose a name lookup that accidentally
included the synthetic declarations of an unrelated installation. Test
the same spelling under multiple resolved IDs, including one that sorts
before the current module. Repeat in fresh processes.

A text check for the absence of an export keyword missed the way
TypeScript interpreted the declarations. Ask TypeScript to import each
private name. Require a genuine payload to work through a public API,
a structurally identical value to fail and a payload field assignment
to remain valid. Keep these separate from a runtime namespace check.

The strongest evidence came from changing one thing at a time. Retain
the same lesson with and without the graph, the same request with and
without a declared edge, and the same private data under the graph
producer and its legacy control. Match immutable import aliases by their
original declaration even when two owners have the same case names.

## Carry forward

* Keep `bind` for local aliases separate from named type forwarding.
  Review this restriction in LI-04. Document any planned wider syntax
  only after a deliberate ABI decision.
* The two compilers have a documented difference on direct `:any`
  subjects. Preserve the unguarded fallback for portable code. No
  automatic closed-world assumption follows from importing a type.
* While writing Lykn evidence, a forbidden binding name, a return
  inside an expression, object-key spelling and an assumed deletion
  call cost retries. Keep these observations for the Project07 guide
  and human code-shape review. They are not new language decisions.
* Plan browser cost separately from the size of emitted application
  code. M1 has no authority to relax the cap again.
