# S08 initial assignment — native semantic preparation and inline type registration

Luna 6 High CC. The operator approved closing the reproduced native
analysis gaps in Autonomous Mode. Use only
`.worktrees/contract-predicate-lowering` on `codex/adt-native-owner-unit`,
starting at clean `8a9a4e74db06e3e1ae5e2ceea7a469e53fa0f43a`. Root owns
planning Git and acceptance. Sol 6.1 High independently reviews and
replays the candidate after handback. This assignment covers NO-01/02.

## Readback

Read source `AGENTS.md`, the relevant Rust API/type/error guidance and
testing guidance, this slice plan and ledger, and
[the baseline](artifacts/baseline.md). Read the S01 contract's source and
identity sections and the historical owner's Native resolved-unit boundary.
Inspect `crates/lykn-cli/src/compile.rs`, `cmd_check` in `main.rs`,
`analysis::analyze` and `Analyze for SurfaceForm`,
`classifier::forms::classify_export`, and the paired dist and DTS
consumers. Confirm baseline, intended behavior, affected routes and test
oracles before modifying source. Flag material drift or an unsupported
contract.

## Implementation

1. Extract one private pre-emission preparation in `compile.rs` with
   inputs source text, optional source file path and existing
   `ClassifierOptions`, yielding `Result<analysis::AnalyzedUnit, CompileError>`.
   Use the current compile ordering and existing representations exactly:
   read, effective import map, expand once, resolve lexical tags, existing
   validation group, classify, analyze. Preserve selected options for strict
   Source, lax `.lyk`, and existing programmatic override paths. Preserve
   the current diagnostics and error precedence. Use
   `AnalysisFailure`'s existing error-only Display instead of repeating
   diagnostic rendering if it is byte-equivalent to current formatting.
2. Use this path in `check_strict`, normal compile, and compile-with-DTS.
   Check consumes the analysis result before emission and keeps its current
   warning/output policy. Preserve `cmd_check`'s reader error/count and
   empty-source reporting. The separate raw read for that count can remain.
   Normal compile continues printing unit warnings and consuming the unit
   for JS/JSON and DTS with existing module resolver and strip options.
   Dist already calls `analysis::analyze` and consumes the same unit for
   emit/DTS. Keep its separate workspace path/config adapter and diagnostic
   wrapper. No library API or CLI option changes.
3. In `analysis::Analyze::collect`, select a bare top-level `Type` or a
   direct, single inline `Export` wrapper whose inner form is a `Type`.
   Use the same existing `TypeDef`/constructor registration and span
   handling for both. Bare scope introductions remain as before. For an
   inline export only add actual constructor bindings, already marked as
   exported by `exported_runtime_names`, so no unused namespace warning
   appears for a type-only name. Leave legacy duplicate constructor and
   prelude shadowing behavior in `TypeRegistry`. Do not recurse through
   other export/async forms, quotes, nested body or raw lists. Preserve
   existing pass ordering and shallow match, function and bind checks.
4. Align CLI help and the check entry in `docs/guides/15-lykn-cli.md` with
   the delivered existing semantic error checks. Document that check makes
   no output files and that compilation reports analysis warnings. Keep the
   existing examples. No wider documentation or nominal syntax changes.

## Evidence

- Use actual Cargo-built CLI routes. A typed literal mismatch and bare
  incomplete top-level match fail for check, checked and stripped
  compile, file compile with DTS, and kernel JSON. Preserve existing JS/DTS
  sentinels on rejection. Assert diagnostic category, key line/suggestion
  for one case, and no emitted payload from check or rejected stdout.
- Complete inline-exported flat ADT matches check and compile, and the built
  ESM executes the correct branch. Inspect the actual exported JS and DTS
  constructor/type shape. Incomplete inline-exported matches get the same
  missing-case diagnostic as bare declarations. Verify duplicate raw short
  case rejection between bare and exported declarations, an existing
  prelude shadow, and one workspace dist package exercising the named
  exported type. Use existing CLI integration fixtures/helpers where
  practical. Prefer a compact, genuinely discriminating matrix to redundant
  test files. Include meaningful checked/stripped, raw `.lyk`, and macro
  produced direct export type controls. A macro fixture must actually
  expand into the declaration before analysis.
- Run the focused CLI regression and analysis tests, existing compile
  validation parity tests, and canonical `make check` on exact candidate.
  Preserve any failures and why they changed. Do not weaken Make lint,
  compiler gates or existing fixtures to pass. Run cited paths and the
  targeted real dist witness. Preserve matched output and evidence in
  scratch and provide a plain Markdown return with exact source pin,
  commands, outcomes, files, actual compatibility changes and limits.

The planned source paths are `crates/lykn-cli/src/{compile,main}.rs`,
`crates/lykn-lang/src/analysis/mod.rs`, existing CLI test files, and the
check help guide above. Keep modifications proportionate. Typed owners
and cases, captured occurrence queries, nested reconstruction, public
parity, and qualified construction remain open. No source merge, push
or publication. For authored tooling, use Lykn. No Python execution or
Ruby, Fennel, handwritten JavaScript or other helper-language substitute is
authorized. Native shell and existing CLI commands are for direct
invocation and simple filesystem lifecycle. Source commits include the two
repository trailers. Report a genuine design gap with exact evidence.
