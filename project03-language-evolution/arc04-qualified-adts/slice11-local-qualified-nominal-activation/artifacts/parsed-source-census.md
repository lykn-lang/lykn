# Refined source migration census

At source `124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb`, the actual public
Lykn reader consumed every path from `git ls-files -- '*.lykn' '*.lyk'`.
There were 333 input paths and 333 records, with zero direct reader
errors. The [Lykn census helper](parsed-source-census.lykn) also parses
direct string literals containing `(type` with the same reader.
There were zero nested string reader errors in that population.

| Population | Observed disposition |
| --- | --- |
| Direct Lykn declarations | 18 forms in 12 listed source files. These agree with the committed line census. |
| Embedded declaration strings in tracked Lykn source | 17 forms in 7 files. Six of those files are additional to the direct declaration paths. |
| Some/None/Ok/Err atoms in the direct pass | Five files, all in the migration inventory. Two examples use the missing implicit runtime. The remaining direct-file matches are explicitly declared families or compiler fixtures. |
| Embedded Rust and JS declarations | The committed lexical query identified 15 Rust and 11 JS files. Their lowering and test purposes are grouped below. |

The seven declaration string inputs are `test/forms/dd-37-batch7-small-forms_test.lykn`,
`dd-37-batch8-large-forms_test.lykn`, `dd-37-helper-extraction_test.lykn`,
`dd-50_test.lykn`, and `test/surface/{conditional-binding,match,type}_test.lykn`.
Qualify actual owners in the local positive compilation and runtime tests.
Preserve the compiler mechanism being tested and review any changed output.

## Compiler corpus disposition

- `crates/lykn-cli/src/{compile,doctest}.rs` contains source strings,
  grouped-fence checks and compiler output. Preserve the doctest
  mechanism while migrating executable examples and use assertions.
- `crates/lykn-cli/tests/{native_semantic_preparation,match_clause_validation}.rs`
  cover shared native checking and emission, closed coverage,
  inline/macro exports and cross-owner short-name collisions.
  The flat inline JS and DTS contract is an exact preservation test
  during private preparation. Reconcile migrated public output with S12.
- `crates/lykn-cli/tests/{discard_declarations,void_annotation_admission}.rs`,
  `crates/lykn-lang/tests/{discard_bindings,generated_name_hygiene}.rs` and
  `test/forms/{discard-bindings,remaining-discard-bindings,public-generated-names,reserved-binding-output,void-annotation-admission}.test.js`
  protect discard, reserved/generated names, and return-only void.
  Retain declaration and expected-failure intent. Migrate actual
  constructor uses affected by activation.
- `crates/lykn-lang/src/analysis/{lexical_owners,local_types,match_check,match_subject}.rs`,
  `crates/lykn-lang/src/{binding,emitter/dts}.rs`,
  `crates/lykn-lang/tests/emission_results.rs` and
  `packages/lang/binding.js` with its embedded mirror cover scopes,
  private owner facts, registry lowering and declarations. Retain
  fact isolation and naming controls, including owners spelled
  `let`, `number`, `lower-case` and `lowerCase`. Namespace emission
  makes reserved owner spellings an actual binding boundary.
- `test/expander/{binding-walker-parity,lexical-regions}.test.js` tests
  binding diagnostics in constructor declarations. Retain diagnostic
  purpose, including legal property keys and actual emitted names.
- `test/forms/{surface-type-context,language-surface-runway}.test.js`
  include expansion isolation, scope, declaration field projection,
  same-tag plain objects and default strict public compatibility.
  Preserve separate controls for a nominal instance with configurable
  payload accessors, a foreign owner, a plain tag, and the undeclared
  `Legacy` positional fallback. The cold prelude `Some` test expects
  its registered named-field projection and the absence of a runtime
  prelude binding. It is distinct from the unregistered fallback and
  a declared local owner.

The census uses actual parsed source and selected literal source,
supplemented by committed test-source inspection. Macro-emitted
declarations and patterns require real expansion and execution checks.
Development attempts using a multi-result cond clause and a free
`when` were rejected. The final counts use the corrected Lykn helper.
