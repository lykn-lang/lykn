# S10 delivery 02, formal-parameter lowering proof

The operator authorized TB-02 work after the two accepted S10 changes
were published. The [release record](artifacts/release-s10-promotion.md)
pins `62120687d14f979787f9561bfc7dddc22a8f4897` on `release/0.6.x`.
Use the clean `codex/adt-typed-boundaries-06` checkout at
`.worktrees/contract-predicate-lowering` and write experimental inputs
and receipts under ignored `target/s10-formal-cc/`. Luna 6 High owns
this proof, with Sol 6.1 High independently checking the result.

## Required reading and source queries

1. Read this assignment, [slice plan](slice-plan.md),
   [ledger](ledger.md), [design intake](artifacts/nested-projection-design.md),
   and source `AGENTS.md` in full. Use the
   [baseline replay](artifacts/nested-projection-baseline.tar.gz) witness
   inputs for ordinary and generator phase, and partial iterator close.
2. In the Lykn skill read the parameter/default, generator, and kernel
   boundaries. Read the named core behavior and validation guides in the
   installed testing skill. Use relevant Rust and JavaScript/Deno skill
   sections when drawing code-level conclusions for those implementations.
3. Inspect definition and call sites of native `prepare_param`,
   `project_object_fields`, `emit_func_single`, `emit_fn_expr`,
   `emit_genfunc_single`, and `emit_genfn_expr` in
   `crates/lykn-lang/src/emitter/forms.rs`. On public Source inspect
   `prepareTypedParam` and `projectObjectFields` in `surface-helpers.js`,
   and their single-clause and anonymous/generator consumers in
   `classifier.js`. Trace the actual emitted parameter/lexical binding
   paths in both backends. Record intake ranges, query results and
   source-cited interpretation separately.

## Proof and decision

1. Replay the callable baseline on matched native and built public Source.
   Add paired Lykn witnesses for a named ordinary `func` and anonymous
   `fn` with a typed nested object selector. Use an outer binding with
   the same name as the selector and opposing values. Record getters once
   per source occurrence, nested defaults followed by later formal
   defaults that see the initialized leaf, and the guard before pre/body.
   Include a forward default read exhibiting TDZ and a getter throwing
   the original sentinel before later parameter work or a guard.
2. Test this lowering sketch in kernel Lykn, compiled on both existing
   routes. Give the original callable a generated raw signature, with a
   placeholder default at the original arity barrier and a real rest
   slot where applicable. Stage mutable parameter bindings in one lexical
   region, in original order, reusing ordered one-property binding for
   affected object paths. Use native JS binding-default semantics in the
   staged region, including function name inference, and keep unaffected
   array patterns as native patterns. Compare a separate user-body
   lexical region against the native baseline. Determine whether any
   required behavior needs a separate function environment. Check the
   simplest discriminators for `length`, `this`, `arguments`, and a
   default closure that refers to an outer name also declared in the
   body. Check a body `var` declaration if both routes admit it and
   preserve its exact parameter-scope or body-scope effect.
3. Cover generator construction and first resume separately. Prove the
   call-time getter/default trace with no resume, and the unchanged
   resumption-time guards and body trace. Check a throw during parameter
   initialization at call and a guard throw at first resume. Record
   generator callable kind and result prototype where a proposed shape
   could change either. An ordinary body prologue is a negative control
   for this callable family. Also retain an array iterator trace with
   normal partial close and abrupt nested selection on the actual source
   shape. Leave direct array positional `alias` admission separate.
4. Map each observed case to its candidate lowering and state which
   cases can share code, which require another mechanism, and the
   immediate independently executable implementation boundary. Compare
   actual outputs and ordered effects, keeping phase and error identity
   visible. Preserve original failed/unrun conditions and diagnose
   unsupported syntax separately from semantic changes.

This is a proof assignment. Keep tracked source and planning unchanged
and return exact files, commands, stdout/stderr, statuses, the minimum
supported implementation proposal, and the clean build lease. Capture
both checked and native stripped timing where relevant. No declarations,
nominal activation or `:void` policy decisions are part of this turn.

Author all evidence helpers, orchestration, validators, JSON handling and
command construction in Lykn. Kernel Lykn is permitted for exact emitted
shape experiments. Shell may directly invoke tools and handle basic file
lifecycle. There is no Python execution exception. Ruby, Fennel,
handwritten JavaScript/Node and other scripting substitutes are excluded.
