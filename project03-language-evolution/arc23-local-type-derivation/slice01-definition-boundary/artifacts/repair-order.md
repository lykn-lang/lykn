# Why the two named readers need different checks

At 249ab927, [the applied reader](../../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/named-reader.md)
declares the complete result and calls `>>=` in its body. The broad
reader declares `:object`. Their surrounding programs differ too.
The observations do **not** isolate an annotation-only effect.

## S02a · Can the checker examine this body?

In `crates/lykn-lang/src/analysis/parametric_construction.rs`,
`collect_callable_signatures` admits a single fixed clause with an
applied type only after checking uniqueness, shadowing and escape.
The application of Result in the declared return does not itself grant
permission to treat an escaping function as a direct local callable.

Two conservative paths deserve separate controls. At this revision
`callable_name_is_shadowed` treats unrecognised forms as possible
shadowing. In `callable_name_escapes` the generic-neighbour branch
is conditional. The caller enables that branch for an applied function
return, while the retry reader returns an applied Result. Inspect how
the lexical import is represented before changing either predicate.
The ten-source comparison cannot tell which predicate fires first.

1. Start with the existing direct numeric producer and its generic
   neighbour from APNG. Hold the producer fixed. Independently vary the
   neighbour and the lexical FP import, then combine them.
2. Add a genuine non-call reference and a colliding local binding as
   negative controls. A generic neighbour may refer to the reader. Check
   that reference in its lexical role before deciding it is harmless.
3. Repeat with a single retry program, changing only the declaration
   between the applied and broad cases. Record eligibility and the
   earliest diagnostic. A later body failure is new evidence about the
   next stage. It cannot by itself close LD-02.

## S02b · Who proves the operation?

The `:object` control reaches native emission after a successful check,
as does the compact closure. Inspect the non-applied signature path,
`check_callable_bodies`, `check_initializer`, `infer_fp_call` and
`record_fp_call`. Test whether parameter facts and captured stages
reach the operation in the correct lexical environment. In Public, trace
the parameter environment into `packages/lang/expander-core.js` where
the lookup argument is checked. Keep a wrong argument and a genuinely
unproved stage as independent controls.

Require one checked selection for every admitted intrinsic by its
resolved identity, before checked or stripped emission. Preserve the
defensive guard in `crates/lykn-lang/src/emitter/forms.rs` at
`emit_fp_call`. A broad return annotation must not manufacture proof
for the operands. Keep the exact reader, successful fence, compact and
annotated closures, error trace and the earlier error's identity as
separate oracles. A printed tag cannot witness reference identity.

These are proposed discriminating tests for the next assignment.
No new trials or compiler changes belong to this document.
