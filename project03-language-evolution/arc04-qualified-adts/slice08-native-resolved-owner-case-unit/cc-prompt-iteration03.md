# S08 delivery 03 — native lexical owner capture for declared fields

The operator authorized the typed checkpoint fast-forward/push and this
next S08 increment in the established Autonomous Mode. The published
release is `345cdfcd30edd6e26a16e7713780d64ab6df9433`. Luna 6 High has
source/build work in `.worktrees/contract-predicate-lowering` on
`codex/adt-native-owner-unit`, starting clean at that same pin. Sol 6.1
High independently verifies. Root owns planning and release Git.

## Intake

Read the [slice plan](slice-plan.md), [ledger](ledger.md), and
[exact lexical field design and frozen baseline](artifacts/native-lexical-field-owner-design.md).
Read the accepted contract sections it builds on, prior typed checkpoint
acceptance, source `AGENTS.md`, applicable Rust/test guidelines, and the
repository's Lykn surface guides. Reopen actual
`analysis::{analyze,local_types}`, `SurfaceForm`,
`resolver::enclosing_declaration_sites`, `binding_names_in_pattern`,
and native `emitter::dts`. Confirm the child scopes and dormant runtime
status in the design. Report material drift early.

## Implement

1. Add a private lexical owner helper under native analysis. Expose the
   existing local declaration's `OwnerRef` for preparation and resolve
   a captured reference back to the name of its own analyzed declaration.
   Keep unit-domain validation and original spelling. Build the
   complete exact-raw-name catalog during the existing first type
   collection pass. In the existing second pass, keep a visible
   exact-name map of ordinary bindings or captured owners.
2. Follow the design's source order and ordinary barriers. A direct
   scalar Source Bind or grouped scalar pair can capture the owner of a
   plain atom initializer. Direct inline exported binds follow the same
   rule. Capture before introducing the pair. Unresolved and
   non-plain initializers become ordinary. Distinguish an ordinary
   visible name from an absent one so only the latter can consult
   forward owners. Use existing pattern and raw declaration projections
   for shadows; ordinary default/named imports, kernel declarations and
   supported wrappers never create alias owners. Case names in flat
   compatibility output do not add owner names. Preserve resolver
   dispatch behavior if factoring its enclosing-scope helper to accept
   an exact-name predicate.
3. At each actual top-level analyzed type declaration, capture its named
   constructor fields using the incoming frontier and then introduce
   the type owner. Persist only successful `OwnerRef` facts keyed by
   private structural field locators in the unit. Built-in type keywords
   keep existing meaning; share recognition with the current DTS mapping
   rather than duplicate a keyword list. It is acceptable to factor out
   a small crate-private builtin keyword enum with one parser and render
   it in DTS. Keep raw spelling on missed fields. Do not add errors,
   public entry points, named graph options, or type inference.
4. Consume those facts in actual `emit_dts_module` for both a declared
   tagged-union field and its exported constructor parameter. Reuse the
   existing emit logic with a private field-type callback or equivalent
   simple projection; keep the public low-level DTS helpers and their
   output intact. Preserve checked/stripped JS, kernel JSON,
   raw and ordinary-object behavior, warnings and existing declaration
   order. This tranche does not activate runtime namespaces or qualified
   case calls/patterns. No nested scope or macro transport refactor.

## Evidence

- Use actual native analysis and file compile routes to show direct/lowercase
  aliases, a grouped alias to a forward-declared owner, and the paired
  union field/constructor signature. Prove a field before a later binding
  retains the captured owner and a field after it sees the ordinary
  shadow. A later ordinary alias and ordinary/raw/import barriers keep
  the original spelling. Cover member, index and computed inputs, raw
  exact-name matching, a builtin control, and a direct inline export
  alias. Verify actual post-expansion direct alias input from an observed
  macro.
- Check both the captured OwnerRef identity through an actual successful
  unit and DTS outputs. Reuse the baseline files and existing native
  fixtures where practical. Preserve or compare JS/kernel JSON from the
  same candidate inputs against the baseline. Execute an unaffected
  ordinary value/member control and use artifact assertions for names
  whose nominal runtime is still future work. Preserve source order,
  normal file-output routes and qualified pattern boundary.
- Run focused native analysis/DTS/CLI with formatting, exact canonical
  `make check` and committed-head citations. Existing cold JSR tests
  may need narrow network authorization and owned scratch caches. Retain
  observed failures, candidate pin, commands and output. Root will
  coordinate independent exact-tree replay after lease handback.

Likely paths are `analysis/mod.rs`, `analysis/local_types.rs`, a small
private lexical owner module, builtin keyword recognition, `emitter/dts.rs`,
and focused existing native tests. Keep the scope centered on these
owners and do not change source guidance or external refs. Use Lykn for any
authored evidence tooling. No Python execution or substitute scripting
helper. Commit only named paths with the mandatory contiguous trailers.
Return scratch evidence and the source/build lease at the clean committed
pin. NO-03, NO-04 and NO-05 retain their remaining proof scopes.
