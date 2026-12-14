# S09 delivery 01 — lexical requests and per-expansion closure

Continue the [initial assignment](cc-prompt.md) in
`.worktrees/contract-predicate-lowering`, branch `codex/adt-public-owner-unit`,
from accepted source
`592465fc676a7a74fc967a409b61535f9ed95b8c`, tree
`45625a026564d41c85d9ab0f603d6a4849ca639f`. Luna 6 High is CC and Sol 6.1 High is independent CDC.
Read the [slice](slice-plan.md), [ledger](ledger.md), the [S01 contract](../slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md),
the [public preparation design](../slice03-local-qualified-nominal-core/artifacts/b2b-owner-unit-preparation.md#public-producerfinalizer-boundary),
and [S08 native proof](../slice08-native-resolved-owner-case-unit/closing-report.md).
Read source `AGENTS.md`, the Lykn guide, and JavaScript/Deno/testing guidance.
Inspect `expander-core.js` actual source dispatch, sequence and grouped Bind
and function contours, and its whole and fragment finalizers. Inspect the
actual `classifier.js` bind, type, and callable emitters and
`surface-helpers.js` parsed parameter and pattern consumer paths.

## Implement

1. Give admitted public source `type` definitions and immutable scalar
   source `bind` aliases their exact lexical interpretation. Capture each
   RHS against its incoming scope. Use actual expansion and production
   provenance, including macro-produced and selected inline exports.
   In `expandChildrenSeq`, grouped pairs, macro sibling sequences, and
   comparable existing sibling routes, advance facts at the already
   established binding boundary. Preserve ordinary or imported parameters
   and binders as barriers, exact spelling, independent frames, and
   restoration. An absent owner may use actual collected forward module
   declarations after expansion. A prior explicit ordinary barrier and
   an alias introduced later cannot turn into a forward owner. Where legacy
   admits duplicate definitions, use an explicit ambiguity/miss for
   indistinguishable private forward facts rather than changing admission.
   Represent source aliases without cloning a growing map on read-only
   visits. The exact source names determine membership even when two
   spellings normalize to a single JavaScript identifier. Normalized
   case names belong to the declaration's own namespace metadata.
   S11 owns normalized collision diagnostics when qualified namespaces
   are admitted. Do not rescan emitted kernel for source declaration intent.
2. Produce private owner requests from parsed existing named type slots
   at scalar bind/group pairs, declared constructor fields, and actual
   parameter/return/yields slots in source `func`, `fn` and generator
   emitters. Keep parameter, default, rest, and nested shape roles on the
   existing parse/projection. Freeze the function annotation scope before
   adding parameters, including the ordinary barrier of a named recursive
   callable. Keep clause indices in source order when writers reorder
   clauses. Observe consumed slots, including yields where admitted.
   Preserve builtin precedence, checked/unchecked policy, and untouched
   diagnostic or generated guard behavior. S10 owns guard and boundary
   changes. Source `case` requests come from actual admitted flat
   constructor pattern occurrences in the existing pattern compiler,
   including nested patterns and the surviving guard/binding consumers.
   Join the captured alias to the original case through the same owned
   table. The case selected by today's flat lookup comes from its actual
   occurrence, so a later declaration does not retroactively replace a
   positional fallback. Prelude metadata has no local owner. Preserve
   ordinary member and data roles. S11 owns direct qualified value/call,
   qualified-pattern producers, and nominal validation. Current raw
   kernel and colon/property behavior stays on its normal paths.
3. Keep each request on one owning invocation. Seal facts once after
   actual expansion/collection and before compiler-private name
   finalization and binding/host transport. Complete both the whole
   Pass-2 and `expandExpr` paths, including empty/missing-request cases.
   A failed, repeated, or re-entrant call cannot leak a unit or its
   handles. Reject foreign/forged handles and request reuse by an unrelated
   unit. Close using the already captured scope and declaration facts
   without executing macros, re-expanding payload/guards, or relying on a
   module-global active unit. Use an internal testable prepared-unit
   boundary if needed. Check the declared package exports so no
   test-only option, type context, or private metadata becomes public.
   Public expansion returns the existing plain kernel result shape.

## Evidence

- Use actual Source through the normal expansion producers. An immutable
  direct/grouped alias followed by its typed bind must resolve the original
  owner. Pair that owner with a matched registered case and its original
  payload in one real source unit. Compare ordinary shadow/miss, exact
  different spelling, forward type acceptance vs later alias miss, a
  named recursive barrier at a function header, parameter shadow inside
  its body, and restoration in the outer sibling. Include at least one
  nested callable, grouped ordered pairs, and named field/returns/yields
  or explicitly retained unsupported slots. Verify unchanged public
  macro order and count on source and macro-emitted occurrences, including
  reuse of one macro syntax object in distinct frames.
- Exercise existing conditional and recursive flat nested pattern paths
  with an ordinary decoy object. Verify named field vs positional fallback
  and zero/prelude behavior. Same-unit cases resolve while same-shaped
  foreign handles fail. Test the whole and fragment boundaries with
  interleaved fresh, failed, and re-entrant expansions and caller Sets.
  Serialize and recompile representative ordinary whole/fragment kernel
  after unrelated calls, with actual execution and effects equal to the
  baseline. Preserve strict, lax and ordinary raw API behavior and include
  real public and browser compiler routes.
- For a concrete opening oracle, on the released compiler
  `(type Packet (Packed :number size)) (bind old Packet)` followed by
  `(bind before Packet :old typed (Packed 41))` emits the existing
  generic tagged-object guard; a `:old` annotation on an object literal
  fails the existing literal policy. Alias-owner fixtures are compile
  only while the compiler emits flat constructors. Compare exact JS and
  run separate current supported flat inputs. A later macro producing a
  fielded type can pass the keyword as an actual unquoted macro argument;
  the existing literal-keyword transport boundary stays separate.

Use source `packages/lang/{expander-core,surface-type-context,classifier,surface-helpers}.js`
and same-name embedded mirrors. Tests belong in the established public
surface/context test and cold M6 materialized test. Verify actual public,
fragment, browser compiler and copied-CLI materialized routes, targeted
checks, full `make check`, committed citations and mirror bytes. Derive
the M6 census and preserve original failures and all retry receipts.
Root fetches and reconciles GitHub `release/0.6.x` before source
commits. Keep named-path commits with both required trailers and return
the clean exact source/build lease for independent acceptance. Scope
excludes opening S10 or S11.

All authored research and evidence logic uses Lykn. No Python execution
or substitute Ruby, Fennel, handwritten JavaScript/Node or another
evidence scripting language is permitted. The repository's JavaScript
compiler tests remain normal product checks.
