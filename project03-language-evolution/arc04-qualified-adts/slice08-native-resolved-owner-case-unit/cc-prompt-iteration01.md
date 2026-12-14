# S08 delivery 01 — native typed declaration and case identities

This is the planned first tranche of NO-03 after NO-01/02. The operator
authorized proceeding into typed owner/case resolution in Autonomous Mode.
Luna 6 High implements. Separate Sol 6.1 High independently verifies.
Root owns release and planning Git. Begin only when root hands back the
source/build lease on `.worktrees/contract-predicate-lowering` in
`codex/adt-native-owner-unit` at
`ead939c33ea62130b8904e9223c8b297a69b937b`. Keep the release checkout
read-only.

## Required reading and intake

Read this prompt, [the plan](slice-plan.md), [the ledger](ledger.md),
[the concrete design](artifacts/native-owner-case-design.md), the
[previous independent verification](cdc-verification.md), and linked
contract/owner sections. Read source `AGENTS.md`, applicable Rust
type/ownership/API guidance, and focused test guidance. Re-open current
`analysis::{analyze, Analyze, type_registry}`, SurfaceForm Type/Export,
`classifier::forms` relevant forms, `codegen::names::to_js_identifier`,
`emitter::dts::emit_dts_module` and actual tests before editing. Confirm
exact source and branch, which invariants are new, and which runtime/API
and proof boundaries this assignment preserves.

## Implementation recipe

1. Add private analysis code for local declarations under
   `crates/lykn-lang/src/analysis/local_types.rs`. Use typed
   `DeclarationId`, case key, owner and case references. The owner holds
   a cloned strong anonymous allocation token and normalized declaration
   key. Implement anonymous equality with allocation identity rather than
   the marker's value. Cases carry their owning reference. Keep source
   order/index and constructor index as private AST locators; typed refs
   have no public or serialized constructor. No ambient state, file-derived
   IDs, named module options or module graph in this tranche. Declare only
   facts used by actual consumers or the owning unit's typed lookup.
2. Share one direct Type/inline Export(Type) projection for preparation
   and DTS. In the native analysis first pass, register each direct
   declaration into the local table once. Validate normalized declared
   owner keys for the unit and normalized case keys within an owner.
   Report later source name spans and a rename suggestion. Starting with
   disjoint cases, a second exact owner declaration `Packet` must fail
   instead of overwriting. Case and owner keys have distinct namespaces,
   so `(type Packet (Packet :number value))` is legal. A local table may
   represent equal short cases of distinct owners; the legacy flat
   registry continues to diagnose duplicate raw short constructor
   bindings. Keep partial-record failure atomic and rest of analysis
   diagnostic ordering. Retain raw field metadata and all existing prelude,
   duplicate short constructor, scope and warning policies for valid input.
3. Keep the table in `AnalyzedUnit` with the exact analyzed AST. Give
   private lookup methods unit-owned context: type/case handle validation
   yields a locator only after domain check, and only the unit or its
   preparation context resolves that locator to its own source forms.
   Build the current flat TypeDef/ConstructorDef projection through those
   references for the actual analysis pass. Prelude and unaffected public
   `TypeRegistry::register_type` keep current semantics and API. A table
   bookkeeping invariant may rely on a just-inserted local record, but
   wrong-domain and unknown input queries must return a checked miss.
4. Have `emit_dts_module` iterate source ordinals and emit a declared
   type through a private `AnalyzedUnit::declared_type_at` view.
   Use analyzed raw AST fields and case order. Before normal non-Type
   dispatch, handle bare and inline export in one branch. Preserve the
   bare private alias and export only explicitly named bare constructors.
   Inline declarations export the alias and every constructor. Preserve
   other DTS order, declaration/JS pairing, raw kernel, JS emit layout,
   and strip semantics. Do not migrate Maranget or generate namespaces.
5. Keep the owned-unit construction privacy documentation strong. A
   Rustc scratch test verified an external struct update of a genuine
   analyzed unit has only E0451 even with new private field types.
   Update the example to build a legitimate `original` and attempt
   `AnalyzedUnit { forms: Vec::new(), ..original }`. Check actual E0451,
   so failure cannot be attributed to an inaccessible field type, missing
   bundle field, unsupported API call or inference.

## Evidence and handback

- Show same-unit and foreign-unit typed owner and case outcomes for actual
  classified and analyzed declarations. Identical text across two
  independent units must not share anonymous identity. Verify same-unit
  clone and move, cross-unit rejection, case namespace distinction, and
  a failed then fresh successful analysis. Prelude gets no local handle.
- Use the older gate discriminators and direct classified tests for
  duplicate raw/normalized owner and case keys, including the actual CLI
  exact repeated-owner witness. Retain qualifier/namespace activation
  boundaries. Cover same short case on two typed table owners alongside
  the correct legacy flat rejection at the compiler entry.
- Reuse existing DTS/CLI tests and add targeted coverage only for this
  behavior: interleaved source order, bare aliases and named cases,
  inline fielded aliases and constructors, checked/stripped flat JS and
  serialized kernel, emitted declaration shape, distinct real execution,
  and zero-field macro-produced inline declarations. The known fielded
  macro transport boundary remains a recorded follow-up.
- Run focused analysis, DTS, relevant CLI integration and actual Rustdoc;
  run canonical `make check` and committed citations on the exact
  source candidate. Preserve actual failures and receipts. For cold JSR
  tests, use the standard cache setup and narrow network escalation when
  necessary. Verify the source candidate and return build lease before
  the independent gate.

Likely product source paths are `analysis/local_types.rs`,
`analysis/mod.rs` and `emitter/dts.rs`, plus focused existing native tests.
Assess the concrete implementation before adding more files or interfaces.
No Python execution, no handwritten JavaScript/other research helper
substitute, no release or external mutation. Use Lykn for any authored
evidence logic and existing native commands for direct invocation.
Commit only named source paths with the two contiguous repository
trailers. Report any genuine design gap with source and observation.
All of NO-03, NO-04 and NO-05 require later proofs.
