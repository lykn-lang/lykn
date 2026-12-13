# S08 correction 03 — resolve bindings from the writer's emitted regions

Project03, Arc05, S08. Resume Autonomous Mode with Luna 6 High CC and separate
Sol 6.2 High CDC. Source is `.worktrees/contract-predicate-lowering`,
`codex/qualified-adt-core`, clean at `3d48ab52f9261772918b95a6f01b7aaa281c8eab`.
The preceding assignment is [correction 02](cc-prompt-iteration02.md). This
is refinement three of five. Return the candidate to the separate reviewer.

## Scope and intake

Replace the held resolver in `packages/lang/binding-projection.js` with an
internal resolver and allocator over accepted writer evidence. The ordinary
compiler keeps using its current entrances and emission. No package export,
native change, input rewrite, kernel serialization, Source activation, or new
dependency. PI-01–07 and BS-08 remain open. Opaque JavaScript, host/completion
identity, protected-root policy, and serialized spelling transport belong to
the later activation pass. Retain the known normal-route captures as baseline
controls.

Read source `AGENTS.md`, [slice plan](slice-plan.md), [ledger](ledger.md),
[writer-origin design](writer-origin-design.md), the [initial review](artifacts/cdc/initial/review.md)
including the case table and replay commands, and the [accepted origin review](artifacts/cdc/correction02/review.md)
in full. In the source checkout read `writer-origin-projection.js`,
`writer-origin-state.js`, and the existing binding-projection module and
focused tests. Read the named writer families and proof sections in the
[writer contract](../artifacts/s08-writer-contract.md). Inspect only the
identifier normalization and allocator helpers and the relevant callable,
catch, class, and allocation sections in native `runtime_names.rs`. These
are reference behaviors. Follow repository Lykn and Deno guidance. Record
text extents, inspection queries, and a source-cited readback before editing.
Use Lykn for authored research and evidence programs. No Python.

## Implementation

1. Use `projectWriterOrigins(input, { position })` as the single source of
   consumed writer nodes and ordinary origin paths. Index the origin records
   by ESTree path and visit the constructed tree in order. Keep an occurrence
   per emitted slot and original origin, including separate roles for shared
   input and copied output. Retain original path, emitted path, exact spelling,
   emitted spelling and role. Consume only actual lexical roles. Keep remote
   names, member keys and other data out of resolution. The writer can attach
   the whole colon atom to more than one member slot. Resolve only its actual
   receiver leaf with the exact receiver spelling and leave the static property
   as data. `this` and `super` are not ordinary bindings. Keep opaque
   bracket atoms as activation-dependent and follow actual executable
   children of structured computed `get`. Preserve ordinary raw
   `_` where the writer really binds it. Treat synthetic identifiers as
   writer-owned. The plan must distinguish and report places where the
   activation pass will need authority or transport. Omit ignored operands.
   Retire the old Lykn-head walker and its head-census assertion as the
   replacement proves their consumers. Report a concrete admitted role if its
   emitted ownership cannot be established from these inputs.
2. Collect lexical bindings before looking up uses. Keep three distinct
   relationships: runtime owner and lookup chain, syntax site and forbidden
   physical-name pairs, and bindings coupled to one emitted name. Runtime
   owner can differ from syntax site for a nested `var`; its initializer
   and pattern defaults run at the site. Use actual writer slots to distinguish
   declaration versus expression callable/class names, even when node type
   alone suggests a declaration. A named function in an expression slot
   owns self outside parameters, while a named declaration exposes the
   enclosing declaration. Classify export wrappers as declaration positions
   where they carry declarations. Separate parameter/default and body regions;
   retain an exact parameter/body-var relationship with separate identities
   where a default or computed parameter expression creates a separate
   environment. Plain destructuring or rest alone does not imply that split.
   Body lexical
   declarations do not enter defaults. Catch parameters/defaults and handler
   body are separate. Record the initialized simple catch/var site's write:
   couple same-exact slots as required and constrain different-exact slots
   even when no explicit use exposes the capture. Keep the separate
   destructured-catch early-error rule and its no-use control. A class declaration has
   an outer binding and internal self with a shared physical name; the
   heritage closure sees the internal self. Follow actual blocks of emitted
   conditions and generated IIFEs. Keep switch case tests and bodies in one
   region, with the discriminant outside it. Model lexical loop head lookup
   including same-exact TDZ and distinct-exact outer access.
   The actual roles of patterns, assignments, imports and live local export
   references come from writer slots. Labels use a separate active chain
   reset by each callable.
3. Resolve exact lexical names before choosing physical spellings. Resolve
   references to supplied external names as fixed outside the owned unit;
   unresolved references are foreign, with their actual emitted key fixed.
   Build constraints between runtime identities that would capture one
   another's occurrences or conflict at a syntactic declaration site. A
   different-exact local may not capture an external or foreign occurrence.
   Same-exact intentional shadowing and duplicate diagnostics retain their
   original behavior. Collapse coupled bindings into allocation groups,
   with the union of their declaration, lookup, conflict and fixed-key
   constraints. Test decoded actual emitted keys, including escaped names.
   Allocate deterministically in writer order, retaining a preferred key
   when the final choices of its relevant neighbors allow it. Fresh keys
   must skip relevant fixed and other selected/preferred keys that would
   capture a visible use. Use a legal candidate whose normal Lykn identifier
   projection is the chosen key. Show with the existing
   `preferred-after-rename` and fresh-suffix controls that the allocator
   neither over-reserves vacated spellings nor steals visible names. Label
   allocation must use active overlapping labels within the same callable.
   A same-exact duplicate label must stay invalid. A differently spelled
   unresolved label must stay unresolved even when a physical key matches.
4. Return a dormant plan of regions, occurrences, exact resolution and
   selected emitted names. Use binding IDs distinct from their keys, and
   retain the source and AST paths so a later rewrite can consume the
   decision. Use the accepted writer origin convention of `[]` for a bare
   input fragment and an index for each module form. Keep plan state local to
   each call. Preserve the package's
   published namespace inventory and ordinary compile output. Update the
   existing focused binding projection tests to the new plan's evidence
   model. Keep old authoring attempts and reviewed results in planning.

## Proof and handback

Replay the initial independent 23 raw fixtures against the ordinary writer
and compare the new plan with the hold table. For each hold, assert the
actual occurrence paths and binding IDs or allocation constraint in question.
In particular prove independent binding IDs with equal selected physical keys
for parameter/body-var, catch/var and class self/outer pairs. Replay the two
raw duplicate-identifier cases and distinguish their normalized collisions
from a same-exact duplicate negative. Assert separate callable label scopes,
unchanged remote/data roles and no ignored or generated ordinary bindings.
Verify that physical lookup reaches each reference's already resolved identity
or its fixed name after allocation, including every member of a coupled group.
Preserve the accepted 31-case ordinary projection equivalences, namespace
inventory and Source/fragment controls. Supply a Lykn replay and stable
expected observations for independent use. The unchanged ordinary route
should still reproduce the opening public result on the exact-read witness;
the private plan must show the outer exact identity and a different emitted
key for the colliding inner declaration.

Allowed source scope is the dormant projection and focused projection tests.
An origin producer adjustment is only in scope for a reproduced gap in
this resolver's required evidence, with ordinary writer output comparisons
and synchronized existing embedded mirrors. Report it to root before
expanding the source path list. Keep checkout/build ownership exclusive.
Use scratch-owned caches; run scoped lint/check, focused origin, binding,
S11 and public product tests, full `make check`, cold M6, cited paths and
the gzip gate. Record exact source/tree, commands, statuses, reproductions
and limits. Keep receipts in a scratch directory for root to preserve in
this slice's `artifacts/`. Commit only your named source paths and include
both contiguous repository co-author trailers. Hand back clean source and
terminal sessions. No release or planning mutations.
