# S02a — M6 population and comment correction

Lead authorizes routine correction only, with no new size experiment. Same
Luna 6 High CC / Sol 6.1 High CDC, callback worktree on `27b34b68` plus the
frozen candidate. Read the current M6 population guard and selected suite list,
new surface-type-context test, and expansion preparation JSDoc before edits.

The lead full gate failed only M6's exact population assertion:
`target/p21-lead/check-private.log` lines 730 and 856 show **109 passed with six
steps, zero failed**, while the guard expects 108. The new context test raises
that file to 31. Correct the exact expected count and explanatory derivation
at crates/lykn-cli/tests/macro_dependencies.rs around lines 1234–35, preserving
every previous row plus the new test and the explicit zero-failure requirement.
Do not weaken the assertion to a substring, range or minimum population.

Move the orphan expansion JSDoc from above createPrivateExpansionSetup to
expandWithMacroImportsPrepared in expander-core.js. No runtime change. These
are the only product edits authorized. Run explicit make refresh-embedded-compiler
and compare complete trees. Run focused M6, preserve the original failure,
actual counts and exact changed hashes, then freeze and signal readiness for
lead's full rerun. CDC independently checks the population. No other cleanup,
API, metric, cap, syntax or experiment.

All new helper/script/orchestration/validator/evidence/JSON/command logic must be
Lykn. No Python execution, Ruby, Fennel, handwritten JavaScript/Node tooling or
shell logic. Rust/JavaScript product tests and compiler comments are allowed;
native CLI/simple filesystem lifecycle only. No Git mutation, make clean,
uncoordinated bin replacement, other worktree/Book/slice or release action.
Preserve the five-cycle bound and concise failure history in cc-execution.md.
