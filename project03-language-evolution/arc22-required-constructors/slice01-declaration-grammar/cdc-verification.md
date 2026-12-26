# S01 · CDC verification

Reviewer: the user-selected Sol 6.1 High CDC context. Implementer: Luna 6
High CC. Autonomous Mode, two contributors, with the lead retaining Git,
integrated checks and plan/ledger disposition. CDC authored no implementation
or product-test repairs. Reviewed 2026-12-26.

## Candidate and verdict

**Accept the local S01 implementation and correction 01.** No unresolved S01
production finding remains. This is not Arc22 acceptance or permission to
promote the partially refreshed tree.

Source home is `lang/.worktrees/p03-a22-constructors`, branch
`codex/p03-a22-constructors`, baseline
`ac262de08cb94b4ef7b2e6f73af3fcf9d012e21a`. The lead pinned final index tree
`efd43c046f6e881a9a2cc3d734eb7b67175bc3d0`; CDC independently reproduced its
staged binary-diff SHA-256
`e9d6d22293154fe3755f9561007130300dc9b7bb7bb50e6b216f804ba11e35b6`
and verified the unstaged diff was empty. The lead subsequently committed that
identical tree as `494b1cbad69bc38d9e59bb391f91d19d8aadf80d`; CDC read back
the commit's tree and clean source status. Lead checks and final closure remain
separate from the independent results recorded here.

The evidence packet is [declaration-grammar.tar.gz](artifacts/declaration-grammar.tar.gz).
Paths below name the original source-worktree scratch paths retained there;
CC scratch excludes compiled build directories. Reading receipts and CC
returns are attestation; the CDC commands and source review below supply
independent reproduction.

## Row walk

| Row | CDC disposition and evidence |
| --- | --- |
| DG-01 | Reproduced the exact baseline/branch and traced native `classify_type`, its binding captures and head-only pass2 handling. Reviewed Public classifier, binding walker, generic validation/lowering, frozen-write checks, producer admission and checked-import generation. The new shared clause projection retains original node objects; owners retain their ordered constructor sequence. Native constructs the existing `Constructor` records with original spans. No positional public input mode was introduced. |
| DG-02 | Independently reproduced the six focused JS tests, native classifier and CLI tests, plus actual checked/stripped and Public/browser runtime controls. Bare and parenthesised zero-field cases, fielded/mixed cases, Option/Result and nested families compile; runtime selected values and callback results are checked. |
| DG-03 | Independently reproduced the native offending-span test and read its start-column assertions. The custom harness exercises 17 malformed/semantic controls on each of four routes: 34 Public/browser rejections assert category fragments; 34 native checked/stripped rejections were read for the intended category and source location. Corrected full classifier/binding run preserves the exact `:void` diagnostic. Generic duplicate head/case/field and reserved-tag errors remain specific. |
| DG-04 | Reproduced real sibling owners with equal case names, constructor-value callback, matching and object-key values. Verified original binder occurrence order/kinds and removal of native duplicate bare captures. Checked exact owner/arity/exhaustiveness categories, direct `type` shadowing, exported declarations and unchanged explicit type references. Standalone quoted payload emission is byte-identical to the baseline; no runtime quote claim is made. |
| DG-05 | Reviewed actual production and test diffs, reproduced focused results on candidate 1, issued preserved correction 01 for the lead's broader test failure and weak assertions, reviewed its two-file test-only delta and reproduced all affected results on the final candidate. Remaining S02–S04 obligations are explicit below. |

## Independent commands and results

All commands ran from the named source worktree. Cargo used
`CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
CARGO_TARGET_DIR=target/a22-cc`. Build slots were serialized. Reusing this
task's Cargo cache is not acceptance of CC's result: CDC invoked the tests
independently and inspected the source/diff and complete relevant results.

- `cargo fmt --all -- --check`: exit 0 on both frozen candidates.
- `cargo test -p lykn-lang --lib -- 'classifier::' 'binding::tests::'`:
  final exit 0, **313 passed, 0 failed, 1209 filtered**;
  `target/a22-cdc/correction01-native.log`.
- `cargo test -p lykn-cli --bin lykn required_constructors_checked_and_stripped`:
  final exit 0, **1 passed, 0 failed, 300 filtered**;
  `target/a22-cdc/correction01-cli.log`.
- `deno test --config project.json --import-map target/a22-cdc/import-map.json
  -A test/forms/required-constructors.test.js`: final exit 0, **6 passed,
  0 failed**; `target/a22-cdc/correction01-public.log`. The import map points
  `lang/` at the current source compiler so the browser wrapper uses the same
  reviewed implementation. The lead separately verifies built packages.
- `git diff --cached --check`, unstaged `git diff --exit-code`: exit 0.
- Candidate 1 narrow Cargo replay: classifier 9/9, span diagnostic 1/1,
  binding projection 1/1, CLI 1/1; `target/a22-cdc/frozen-cargo.log`.
- `deno run --config project.json --import-map target/a22-cdc/import-map.json
  -A target/a22-cdc/native-controls.mjs`: exit 0; imports the Lykn-authored
  Public/browser harness, then compiles/runs the native checked/stripped
  positive program and rejects all 17 controls in each mode.
  `target/a22-cdc/frozen-native-controls.log` contains all outcomes.
- The same Deno invocation pattern for `reader-controls.mjs` passes all
  **16** reader-form comparisons across four routes;
  `target/a22-cdc/frozen-reader-controls.log`.
- `roles-controls.mjs` independently confirms the three JS diagnostics:
  `case 'First:A' expects 1 argument(s), got 2`,
  `mixed constructor types in match: expected 'Second', found 'First'`, and
  `non-exhaustive match: missing '(First:B)'` on both Public and browser;
  `target/a22-cdc/frozen-roles-controls-2.log`.
- `quote-baseline.mjs` compares exact baseline source archived from Git with
  current Public: byte-equal `const quoted = quote(type(Legacy, First, Second));`;
  `target/a22-cdc/frozen-quote-baseline.log`.
- `export-witness.lykn` compiled through `target/a22-cc/debug/lykn`, with and
  without `--strip-assertions`, and each emitted module ran with
  `deno run --no-config --cached-only --no-prompt`. Both print `type data`
  and `B 5`. Native/stripped and Public/browser emitted explicit references
  export `Ref` plus its established owner/case handles; inline declaration
  exports `Ready`. See `export-{native,stripped}.mjs`, `roles-{public,browser}.mjs`
  and `frozen-export-{native,stripped}.log` under `target/a22-cdc`.

Correction 01 changes only one stale Rust test fixture and focused JS
assertions. Production code, inputs and conditions for the earlier independent
runtime, reader and historical checks are unchanged; CDC retains that evidence
at its original candidate rather than presenting it as freshly rerun. The
changed fixture/assertions received the fresh final runs above.

## Findings, corrections and limits

**Correction 01, closed.** Lead expanded the native filters and found
312 passed / 1 failed: the `:void` test at `classifier/forms.rs:5094` retained
a positional fixture, so the clause diagnostic preempted its intended exact
`:void` error. The [preserved correction](cc-prompt-iteration01.md) required the
new source shape and retained diagnostic, plus category and role assertions.
CDC inspected the two-file delta; final independent 313/313, CLI 1/1 and JS
6/6 close this finding. No production repair or scope expansion was needed.

**Pre-existing Public gap, handed to lead.** Minimized standalone declarations
`(type Flag (Case :number field :number field))` and `(type Flag A A)` at
`ac262de0`, and their new-clause equivalents, all compile; emitted modules
fail at execution with duplicate-parameter / duplicate-identifier SyntaxError.
Old/new inputs, emitted `.mjs` and `.stderr` are
`target/a22-cdc/{old,new}-{duplicate-field,duplicate-case}.*`.
`frozen-historical-controls.log` records the comparison. This finding does
not apply indiscriminately to every route or owner use: qualified tag-field
construction correctly rejects with the same specific reserved-field message
before and after. Generic duplicate and reserved-field controls also reject.
The lead owns the separate follow-up; S01 does not add a legacy mode or repair
unrelated prior semantics.

**Reader consequence, lead decision.** `#a(Case)` and `(array Case)` produce
the same S-expression list, and `#a()` / `(array)` both denote a nonempty
constructor list containing `array`. All four routes agree. The lead explicitly
defined S01 over normal reader expansion, forbidding textual filtering or new
provenance. True non-list atom/keyword/string controls reject. Preserve this
as a later human/source-review question rather than silently reserve names.

**Failed attempts retained.** `target/a22-cc/initial-receipts.md` records the
initial missing-built-module TS2307 exits, baseline 0/3 failures, initial
duplicate-export fixture mistake, embedded-freshness exit 101 and refresh,
and correction's two mistaken export expectations before the final pass.
CDC exploratory logs preserve invalid assumptions about duplicate-field
rejection, diagnostic wording and a three-segment owner access. An initial
standalone-quote runtime probe raised `ReferenceError: quote is not defined`;
it was replaced by exact baseline emission comparison and a separate real
export/object witness. A combined exploratory function-param-shadow fixture
also failed expression-slot expansion and was not used as acceptance evidence;
the supported direct-binding shadow control passes. These are neither hidden
successes nor established new production regressions.

CDC also disclosed that one candidate-1 identity check used `git write-tree`
despite the lead's Git ownership. It returned the already pinned tree without
changing index/worktree; all subsequent identity checks used read-only diffs.

S02 still owns fresh module consumers, macro output and generated import
composition; the shared-reader dependency edits here do not prove those paths.
S03 owns broad fixture/tooling/first-party refresh and clean full-tree checks;
S04 owns skill/guide/Book teaching and human source-shape review. No full-tree
gate was claimed or weakened. Arc22 remains open after local S01 disposition.
