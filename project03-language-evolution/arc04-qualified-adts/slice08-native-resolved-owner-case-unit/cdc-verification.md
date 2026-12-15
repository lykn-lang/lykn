# Independent CDC review: S08 NO-01/02

## Final S08 native consumer and slice verification

Sol 6.1 High independently accepted `1435a806` on the exact
`39d01e68` tree after a fresh canonical `make check` and focused
gates. The canonical suite passed 2,053 Rust tests, 1,662 JS/Lykn tests
with 76 steps, and 482 documentation tests. The independent replay
passed 60 native routes, 200 artifact and receipt comparisons, eight
ordinary runtime executions, and the actual checked and stripped
TypeScript sidecar controls. The [exact review](artifacts/native-consumer-cdc-review.md)
has per-command and source provenance.

NO-01/02 retain their earlier independent acceptance below and their
fresh native parity controls. NO-03 joins the source-derived lexical
alias to the admitted case and original payload, with separate owner
and foreign-unit controls. NO-04 covers the assigned nested preparation
and applicable native consumers, including the now-correct module
binding declarations. NO-05's closing review accounts for the five
criteria, preserved records, and outstanding parent obligations.
[Closing report](closing-report.md) · [Retrospective](cdc-retrospective.md)

## Original NO-01/02 verification

**ACCEPT NO-01/02 only** at source
`d8e75d817d9e66eba6839c8ff6c5d12f23914140`, tree
`3a114db6ab466fd1859c4a67c47f26091ca4ecc2`, branch
`codex/adt-native-owner-unit`, worktree
`/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering`.
Baseline is released `8a9a4e74db06e3e1ae5e2ceea7a469e53fa0f43a`.
Source stayed clean; no source/Git/remote mutation or timestamp workaround.
The exclusive source/build lease was returned to root after the final checks.

## Source judgment

Read the entire committed five-path diff, all new tests and surrounding
analysis, lexical/macro, export classifier, emitter, DTS and dist consumers.
No blocking finding within the issued NO-01/02 contract.

- `crates/lykn-cli/src/compile.rs:120` privately prepares owned units in the
  existing read/import-map/expand/resolve/validate/classify/analyze order.
  `check_strict:109`, compile:208 and DTS:242 share it; strict/lax and
  programmatic options remain explicit. Existing `AnalysisFailure` Display
  has the same error-only ordering and rendering as the deleted copies.
- `crates/lykn-lang/src/analysis/mod.rs:185` recognizes bare Type or one direct
  Export(Type), retaining the same registry definitions/spans. It does not
  recurse into other wrappers, quotes or bodies. Exported constructors enter
  scope without a fictitious type-only runtime binding; bare warnings remain.
  Duplicate short constructors and blessed shadowing use the old registry.
- `cmd_check` remains unchanged at main.rs:620, preserving its raw reader,
  source count and zero-expression behavior. Check remains quiet on successful
  analysis; compile warnings remain visible. Help/guide now explain the
  delivered source check without claiming nested semantic completeness.
- Whole-unit emit/DTS pairing remains intact; dist keeps its own workspace
  adapter. No public JS compiler, interface/ABI option, dependency or qualified
  runtime feature changes.

## Independently executed checks

Final binary SHA256:
`b35586f221b15bb9a9d9c23af0f1d1afaabc3a55a801eafbef6084a323800628`.
It was hashed before and after the canonical run and remained unchanged.
Scratch caches and TMPDIR are owned by this review. Raw receipts are in
`baseline/` and `candidate/`.

| Check | Result and exact limits |
| --- | --- |
| Focused CLI | 12/12: new semantic preparation4, compile validation parity3, match clause validation5. Actual built CLI, JS/DTS sentinel preservation, checked/stripped and rejected JSON/stdout. |
| Focused analysis | 115/115 selected native analysis tests; unrelated targets have0 selected tests and remain explicitly filtered in the log. |
| Direct semantic negatives | Bare and exported incomplete matches both reject at2:1 with missing Item and wildcard suggestion; literal mismatch rejects at1:1. Exported stripped JSON rejects before payload. All selected rejected stdout files are0 bytes. |
| Complete fielded export | Checked/stripped file outputs execute0 and print42/42; actual JS exports flat Missing and Item; compile DTS has full ReviewPacket tagged union and typed Item(value:number). |
| Legacy duplicates | Both bare/export declaration orders reject Reused with the old duplicate-constructor category, replacing baseline success that emitted duplicate const declarations. |
| Prelude field extraction | Exported ReviewOption shadows Some/None metadata; real ESM now prints64. Frozen release prints undefined because old metadata selected value rather than payload. |
| Distinct macro export | Real zero-case ReviewNote macro expands once; check0 reports original raw count3, compiled ESM0 prints73, incomplete macro reports missing Present. Deliberate two-call baseline control proves the replay guard throws. |
| Boundaries | Quiet check, raw .lyk, strict const rejection, raw reader error, comments-only warning and empty count0 retained. Strict/reader diagnostics and bare/unused warnings compare byte-for-byte to baseline. Nested incomplete match remains the existing shallow-analysis control. |
| Real workspace dist | Actual candidate lykn dist0; baseline dist1 unknown constructors. Candidate staged ESM0 prints42; build and dist JS compare equal. Full build DTS inspected separately from the dist stub below. |
| Canonical make check | Final exit0: 1,956 Rust tests across51 reported successful targets,0 failed/ignored; 1,660 JS/Lykn tests with73 steps; 482 docs,0 failures. Original network-blocked attempt retained. |
| Citations | Explicit final committed-HEAD check exit0:64 documents,601 historical citations. Also ran inside canonical gate. |
| Git | Exact five paths, required contiguous trailers, diff-check0, clean final HEAD. |

The Rust denominator is independently calculated from the final canonical log
by `summarize-rust.lykn`, compiled by the actual Lykn binary and run with Deno
read permission limited to that log. Its source, compiled JS, invocation
receipt and JSON output are included. It sums all51 `test result: ok` records,
including Rustdoc targets; the raw full log remains the authority. No Python
or handwritten JavaScript evidence helper was used.

Canonical attempt01 exited2 at the real cold plugin_create tests because the
sandbox could not fetch the required jsr.io manifest (6 passed/2 failed there).
Its entire log/status is preserved as make-check-attempt01-network-blocked.
The same command and environment reran under authorized network escalation
and passed. No test or compiler gate was weakened.

## Explicit remaining boundaries

**Existing staged DTS limitation:** compile output and target/lykn/build
contain full flat tagged-union declarations. Actual target/lykn/dist/s08-packet
mod.d.ts contains only `export * from "./mod.js";`. Unchanged
`crates/lykn-cli/src/dist.rs:1521` generates this stub. This review confirms
the actual outputs; it does not claim precise staged declaration-consumer
delivery or close later declaration/API work.

**Existing fielded native macro limitation:** an unguarded macro returning
`(export (type ReviewNote Absent (Present :number amount)))` fails check at0:0
with `expected type keyword at position 0` on both release and candidate.
Original guarded attempts and the unguarded isolating source/receipts remain
included. The source set! failure was a separate initial fixture mistake,
corrected to supported kernel assignment in the macro body and preserved.
Successful zero-case macro evidence does not establish fielded macro transport.
Root explicitly retains this under open S08 macro case/field discovery.

Reviewed planning state `d1bf32608dafacb5990c88476f69471c459491e0` keeps S08 active,
NO-03/04/05 open and P-QADT open. Only NO-01/02 qualify from this review.
Typed OwnerRef/CaseRef storage, captured occurrence/scope queries, aliases,
shadowing, forward resolution, nested reconstruction, public parity,
qualified construction/nominal activation, exact later declarations and
whole-slice/arc closure remain with their recorded owners. No release merge,
push or publication followed this verdict.

During packaging, independently read root's draft acceptance metadata. It
marks only NO-01/02 done, keeps NO-03/04/05 open and S08 active, carries the
fielded macro witness into NO-03, and routes exactly 8a9a4e74..d8e75d81 plus
the actual declaration/stub boundary to Arc06 LI-04. Those scoped entries
match this verdict; the draft verification links await this report's import.

## Command locations

All Cargo/Make commands run in the named source worktree with:
`DENO_DIR=/private/tmp/lykn-s08-cdc-preparation.ngubox0Y/deno-cache`,
`XDG_CACHE_HOME=/private/tmp/lykn-s08-cdc-preparation.ngubox0Y/candidate/xdg`,
`NPM_CONFIG_CACHE=/private/tmp/lykn-s08-cdc-preparation.ngubox0Y/candidate/npm`,
`TMPDIR=/private/tmp/lykn-s08-cdc-preparation.ngubox0Y/candidate/tmp`.

Exact commands are `cargo test -p lykn-cli --test native_semantic_preparation
--test compile_validation_parity --test match_clause_validation -- --nocapture`,
`cargo test -p lykn-lang analysis::`, `make check`, and `make check-cited-paths`.
Direct fixture invocations use the same candidate binary and scratch env;
their receipt names identify arguments. Macro calls explicitly set npm cache;
nonmacro direct calls do not add that override. All runtime commands use
`deno run --no-config --no-remote --cached-only --no-npm --deny-net --no-prompt`
with copied DENO_DIR. Dist cwd is `dist-workspace`.

## Retained evidence

The [independent replay](artifacts/cdc-replay-d8e75d81.tar.gz) contains 232
archive entries. Verified SHA-256 is
`267cc650d732a208567c4c1ead76261db7293bd1939d6ef78de44c5490032137`.
Luna's [return](artifacts/cc-semantic-preparation-return.md) and
[recorded runs](artifacts/cc-semantic-preparation-replay.tar.gz) are
separate from this review. The CC archive SHA-256 is
`3ec58d0b8696e68e1fbc197a7b823df479789fc5ce727a168c0b00adebe4e2d6`.
