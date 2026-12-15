# Async body hoists

Delivery 06 starts from the [published formal projection checkpoint](release-formal-projection.md)
`5edc13c3` in `.worktrees/contract-predicate-lowering` on
`codex/adt-typed-boundaries-08`. Two Luna 6 High contexts own the disjoint
native and public compiler seams. Sol 6.1 High reviews the integrated
candidate independently.

The original async callable initializes the parameters in order. A
default closure therefore captures the parameter environment. Before
entering the body block, the compiler saves the initialized parameter
value for each separate body var sharing that binding's exact name.
The block establishes those vars and uninitialized body-only vars
before type checks, preconditions and body statements. Var initializers
keep their original execution sites as assignments. A direct body
function is initialized when entering the block, including when it
shares a name with a parameter or body var. A bare var has no
initializer to execute. The original async function performs all
awaits, returns and thenable adoption.

The released held route and the explicit Lykn lexical-body mechanism
agree on parameter copy, default closure, declaration precedence and
body mutation behavior. The selected-value guard discriminator is
deliberately different. The held route fulfills after entering the
body with a string where a typed nested parent expects an object.
The repaired route rejects its returned promise before body effects.
The existing scalar leaf check continues to see an overriding body
function in the same-name edge. That observation applies to both
compiler baselines and is distinct from the selected parent guard.
The design is consistent with the body-binding initialization order in
[ECMAScript FunctionDeclarationInstantiation](https://tc39.es/ecma262/2026/multipage/ordinary-and-exotic-objects-behaviours.html#sec-functiondeclarationinstantiation).

## Candidate history

The first integrated pin `2e702085` passed the canonical suite.
Sol independently found an async callable where the public rewrite
turned a kernel var in a value expression into a valid assignment.
The original native and public paths both rejected the emitted form
with `SyntaxError`; the first candidate's public route printed `3`.
The first candidate was held despite its green canonical suite.

Correction `14ead3cda3248eda28a55c5006c225785b9f99c3` (tree
`1b1c0c19eb8e43a6859a1dd75d5087cef4102ca1`) uses the existing
writer declaration-position query at the var's recorded declaration
path through a private compiler helper. Native, public and browser controls now exercise the
expression-slot rejection. The same check retains loop-header vars
on their original path. A sibling lexical shadow and a var inside a
catch with a different binding remain eligible. Catch-name overlaps,
destructured var declarations and duplicate direct function sites
retain the original path. Generator and iterator-crossing projection
remain open under TB-02.

## Independent verification

Sol accepted `14ead3cd` on its clean committed tree. The full
`make check` passed, including 1,309 native library tests,
1,741 JS/Lykn tests and 89 steps, and 485 documentation tests.
The documentation runner retained 15 explicitly skipped blocks.
Cold embedded materialization passed all 20 file comparisons and
the five retained populations. Five canonical and embedded
compiler mirrors matched byte-for-byte. The browser gzip gate
passed at 69,661 bytes against the 81,920-byte hard limit.

Independent execution rejected the expression var in native,
public and browser output with `SyntaxError` and empty stdout.
Native and public also agreed on the independent distinct-catch,
exact-spelling and typed-var probes. The latter returned
`[7,19,7]`, covering the copy before its guard, the body
mutation and the default closure holding its original value.

The [replay packet](async-body-hoist-delivery-replay.tar.gz) contains
1,139 files with SHA-256
`5b1093e118c859cd86ade0a431040cbd287153e46790f93dbf4e953c7bde3433`.
Extraction reproduced every packaged file byte-for-byte. The exact
review is at `sol-corrected-pin/review.md`, with the initial finding
and raw witness under `sol-first-pin/`. Replay the accepted pin using
`make check` and `make bundle-size-check`. An absolute
`LYKN_MACRO_DEPENDENCIES_EVIDENCE_DIR` records the cold embedded
receipts.
