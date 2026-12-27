# S03 · CDC verification

**Accept local S03** at `97cf6271a36ffea30482fdaf080bd8a2ef2de11a`,
with reader-related correction commit `d7b8da60`. Final tree is
`ddbaa45152e6869ac6ddb7bb4ea2a49ac42ee563`; baseline is accepted S02b
`4f0a55e1`. CDC matched the frozen binary diff SHA-256
`11150a9a71f1e081196427e809e9a8db1b08b2bd76871a3a3b26d3d29cd7f59e`,
read back the exact commit/tree and confirmed clean source at disposition.
Source home is `lang/.worktrees/p03-a22-constructors`, branch
`codex/p03-a22-constructors`. The later test-only **follow-up02 is also accepted**
at `ecebfc3f8a95f9b4ab8b92df98ddc463a0ea203a`, tree
`f65148e0c171c385cbf023265fd571c00382edcd`. Its separate evidence below
does not rewrite the initial acceptance or its runs.

Sol 6.1 High CDC directed and independently reviewed Luna 6 High CC in the
authorised Autonomous Mode arrangement. CC authored implementation/fixtures;
CDC authored separate Lykn witnesses and replayed the frozen work. Lead owns
Git, ledgers, archive and higher-scale checks. Reviewed 2026-12-26. This is
local acceptance, not promotion, publication or arc closure. S04 was authorised
to start after this disposition while these reports were completed.

Evidence is retained in [tooling-evidence.tar.gz](artifacts/tooling-evidence.tar.gz).
Original paths below are relative to the source worktree, principally
`target/a22-s03-{cc,cdc}`. Binaries/caches are excluded from the archive.
CC/lead results are identified separately from CDC execution.

## Row walk and delivered scope

| Row | Independent disposition |
| --- | --- |
| TC-01 | Reviewed the70-file diff and broader tracked occurrence census, including Rust/JS fixtures, interpolated/escaped source, Lykn test strings, eight ordinary examples and private library Role. Fifteen changed direct example/library/fixture programs retain the same parsed forms after normalising only the required declaration clause; quoted payloads are excluded from that normalisation. A token-level review of the remaining fixture changes finds clause insertions, formatting punctuation and the explicitly reviewed diagnostic/oracle changes below. Remaining positional-looking forms have contextual reasons; they are not a compatibility grammar. |
| TC-02 | Independently formatted a commented singleton/fielded/generic/nested example twice, preserving all six prefixes and exact second-pass text. The formatted program checks and executes on native checked/stripped, Public and browser. Separate binding and diagnostic witnesses pass. Correction01 restores ordinary non-list messages and full classifier spans without relaxing origin-bearing list refusal. Existing diagnostic assertions are retained. |
| TC-03 | Replayed the fresh configured combined language suite:2013 tests/121steps passed. Replayed1955 native unit tests and93 tests across nine affected integration targets, plus four Rust doctests; all passed without filtering/ignoring. CC's complete all-feature workspace run has70 successful result groups. Lead independently exercised the real named-options/filesystem consumers and eight ordinary examples. Skill/guides/Book and their complete rendered/documentation gates remain S04. |
| TC-04 | Compared against the actual S02b baseline, inspected the semantic repair separately from source-literal changes, preserved intentional grammar failures/quote/shadowed/reference roles and manually reviewed changed expected text. Full language counts and existing assertions were preserved; no ignored tests, bypass flag, new dependency or shipped converter was added. S03 exposes later S02b diagnostic/API-doctest/harness limits and repairs them explicitly, rather than rewriting the earlier evidence. |

The final scope is70 files,1117 insertions and910 deletions. Most changes are
declaration literals and readable layout. Constructor names/order, field names,
type-first annotations, calls, matches and export references remain intact.
Examples and `lib/named-options/mod.lykn` use readable alternative grouping;
short declarations stay on one line. The source/embedded compiler JavaScript
implementation is unchanged in this slice.

Three reader-related files were committed separately by the lead:

- `classifier/forms.rs`: one private `is_reader_list(&SExpr)` predicate, nine
  origin-only guards, two direct diagnostic/span regression tests and related
  declaration fixture updates.
- `codegen/mod.rs`: the runnable Rust API doctest now constructs an ordinary
  list with `origin: None`, as required by the public variant added in S02b.
- `reader-intent.test.js`: configured `lang/` and `browser/` imports consistently
  use the same built macro registry/module issuer.

The remaining source/test refresh is in `97cf6271`. The combined frozen tree
was validated before and after the lead's commit split; no source bytes changed
as part of that split.

## Correction01 and preservation review

The [issued correction](cc-prompt-iteration01.md) addresses a later-discovered
S02b regression. Four existing classifier tests failed on ordinary atom inputs:
fn/lambda formals, func clauses and match clauses. The new syntax-list guards
were also intercepting genuine non-lists, replacing prior diagnostics and
sometimes their span. CDC found the same mechanism at nine native roles:
cond, func/genfunc clause, genfn, match, if-let, when-let, fn and lambda.

The private predicate is exactly an origin-bearing `SExpr::List` test. Ordinary
atoms, keywords and strings now fall through to the previous branches; malformed
ordinary lists retain their earlier validation. Original four assertions remain
unchanged. The new tests compare exact wording/full spans for27 ordinary inputs
and selected spans/messages for48 origin-list cases plus a direct genfunc case.
No public API, new syntax scanner or backend message unification was introduced.

CDC compared actual exact-S02 `2400fa8b` Public/browser/native outputs. Before
repair,72/81 native observations differed in wording or location; nine genfunc
controls were already rejected identically at their earlier multiple-clause
boundary. Public/browser54/54 were unchanged. Final **135/135** observations
are byte-identical, including native locations, across atoms/keywords/strings,
nine roles and native check/checked/stripped. Logs are
`nonlist-controls-before-3.log` and `final-nonlist-controls.log`.

The reference baseline CLI is the preserved pre-S02b binary with SHA-256
`3630695f1f82f2be7f2d81d255b2799fd2e60fce49b54d8444c24ef7fc555724`.
Archived exact S02 Public source is used as well; the CDC import map scopes
its browser wrapper to its own baseline language package. No current compiler
was substituted for the baseline route.

One expectation changes intentionally with the language decision:
`(type (Box T))` has no required clause and now explicitly asserts a
`:constructors` diagnostic on both JS routes, rather than the prior generic-owner
category. Deeper field/application/owner/recursion/cycle negatives receive valid
new clauses and retain their relevant category assertions. This is distinct
from preserving ordinary non-list diagnostics.

The contextual review also restored temporary helper edits to:

- positional quoted native/JS payloads and shadowed `type` calls;
- invalid `(exports (type Owner extra))` / uppercase `Extra` references;
- the deliberate missing-clause `(type Flag Ready)` negative.

Those are data, reference or negative roles, not declarations to modernise.
Final added-line review finds no declaration-clause insertion under those quote
or export-reference roles. The ordinary-fence doctest accumulation/separation
oracle was updated to the complete new declaration. Final report readback found
the corresponding opt-in lisp-fence negative still used an obsolete substring;
that missed restoration is follow-up02 below. No snapshot was blindly accepted.

## Independent frozen execution

The task CLI and `bin/lykn` hash is
`deb7cf135b43faa8f1a077383b5737771acf4923ebc0f4850cd14a6020d613ef`.
CC refreshed the CLI and built packages after its final edits. CDC ran the
normal configured combined suite without a source override:

- `bin/lykn test`: exit0, **2013 passed,121steps,0 failed**;
  `target/a22-s03-cdc/final-language.log`. This includes handwritten JavaScript
  and the compiled Lykn corpus, rather than only raw Deno test files.
- Executed the frozen task-built native test binaries with four test threads:
  `lykn_lang-7898107012da8e1f` **1526**, `lykn-8fa26d56b7d60d08` **306**,
  `lykn_cli-f7b843366cb8bf2e` **123**. All1955 passed, no failed/ignored/filtered
  tests; `final-native-{lib,cli,cli-lib}.log`.
- Replayed the actual integration executables for discard declarations **4**,
  match clauses **5**, native preparation **21**, public exports/files **7**,
  void annotations **5**, discard bindings **23**, emission **9**, generated
  name hygiene **4**, macro expansion **15**: all93 passed, no ignored/filtered
  tests. Corresponding `final-*.log` files identify each executable/run.
- `cargo test -p lykn-lang --all-features --doc`: exit0, **2 runnable and2
  compile-fail doctests passed**, including the corrected public List example;
  `final-rustdoc.log`. The existing task cache was used with incremental off,
  dev/test debug0 and `CARGO_TARGET_DIR=target/a22-cc`; no new cold target.
- Native subprocess tests used authorised escalation, existing Deno cache,
  isolated XDG cache and `/private/tmp/a22-s03-cdc-run`. This avoids treating
  sandbox denial or an in-checkout temp ancestor as a product failure.
- `cargo fmt --all -- --check`, committed-range `git diff --check` and clean
  working-tree check: exits0; `final-{fmt,diff-check,clean}.log`.

Separate Lykn-authored witnesses also passed on the frozen candidate:

| Witness | Evidence |
| --- | --- |
| Formatter and real nested values | Comments, bare singleton, one fielded case, generics and the exact human-reviewed Response/Result/Option layout; all six prefixes retained, second format byte-identical, native check and four runtimes print `9 field Off Only [{"array":[1,2]}]`. `final-format-controls.log`. |
| Binding roles | Singleton, fielded and nested generic declarations expose only intended constructors/fields; quote/export-reference/object type keys introduce no declaration binders. Four checks in `final-binding-controls.log`. |
| Deeper diagnostics | Six category inputs across Public/browser/native check/checked/stripped:30 intended refusals with field/head/application/owner/recursion/cycle diagnostics and authored locations. `final-diagnostic-controls.log`. |
| Baseline ordinary errors |135 exact old/current comparisons, as described above; `final-nonlist-controls.log`. |
| Direct-source AST comparison |15 examples/library/fixtures differ only by the required declaration grouping after normalisation. Quote payloads are never normalised. `final-source-forms-2.log` and reviewed path list. This is a structural complement to the runtime/test evidence, not standalone acceptance. |
| Reader preservation after repair | Replayed S02b's separate200-observation core and195-observation import matrices against S03. Both pass with diagnostic assertions, real values, fresh/retained macro containers and both native assertion modes. `final-reader-{role,import}-controls.log`; original helper sources remain in S02b's reader evidence archive. |

The fixture token review is `fixture-word-review.patch` /
`fixture-other-words.txt`. Outside the three specifically reviewed reader files,
semantic word changes are required clause insertions, Rust formatting punctuation,
the complete doctest separation oracle and the explicit missing-clause diagnostic
test. Parentheses were reviewed through direct-source AST comparisons, sampled
embedded nested/escaped/interpolated forms, unchanged assertions and full gates;
token equality alone does not prove grouping.

## Failed attempts and limits

All pre-freeze attempts remain in CC evidence: `rust-first.log`,
`rust-second.log`, `rust-unit-3.log`, `rust-full-4.log`, `classifier-4.log`,
`deno-full-{1,2}.log`, `rust-all-5.log` and the earlier combined run. They are
not relabelled as frozen runs. Initial failures include stale positional
fixtures, the missing public API doctest field, non-list diagnostic regressions,
subprocess PermissionDenied, temp directories inheriting the source project,
stale/missing CLI artifacts and test-induced root config/lock edits. Root
config/lock were restored; final submission changes neither.

Raw Deno full1 produced1188 passes/71 failures; full2 produced1258/1. The last
case was the explicitly reviewed missing-clause diagnostic. Full1 also exposed
mixed source/built imports in the reader test: separate macro registries and
WeakMaps made otherwise matching products foreign. Source-override focused S02b
runs had unified the instances. The configured import fix and normal combined
2013-test replay now establish the fresh-package claim.

The temporary Lykn adaptation helper operated on reviewed first-party paths,
but whole-literal matches also occurred inside quoted/reference/negative
contexts. CDC caught those changes, including recurrence after helper replay;
they were restored and the helper was not rerun afterward. Its source, compiled
scratch and failed logs remain as evidence. No converter or tooling dependency
ships. CDC's own early witness mistakes remain too: missing type-argument
evidence in its first nested program, an invalid spread spelling in its review
helper, a local variable shadowing `template`, and an initially incomplete
direct-fixture path glob. Final explicit typed inputs and15-file comparison
resolve those research issues.

Lead independently reports real fresh named-options/filesystem consumers,
sync/async JSON preservation, intended invalid async-string refusal and eight
ordinary examples byte-identical to the earlier release, including stderr.
Those are lead execution. S04 retains skill/guides/README/Book, fresh guide-only
authorship, human source assessment and final integrated/rendered gates. S03's
later S02b findings are recorded in that slice's verification addendum and this
correction; no earlier evidence or accepted source history was rewritten.

## Follow-up02 · opt-in section-boundary oracle

After the initial acceptance, final report readback found that
`test_generate_test_file_opt_in_continue_resets_at_section` still tested absence
of `Color Red Green Blue)\n(bind x 1)` while its Markdown input used the new
clause. The old substring is absent even if sections incorrectly accumulate.
CDC had requested this repair earlier but missed confirming the last assertion
before disposition. All green runs above apply to the initial committed tree;
they do not prove that particular negative oracle remained effective.

Lead authorised [follow-up02](cc-prompt-iteration02.md): replace that one oracle
with the complete current declaration followed by an actual newline and the
binding. An isolated input mutation removes only the Section B heading; the
same corrected assertion must fail, with generated text retained to demonstrate
newline escaping. Restore the heading/instrumentation and rerun doctest unit
tests. S04 authoring continues; lead retains a separate follow-up commit and
release-CLI refresh.

CDC independently accepts the exact one-line commit `ecebfc3f` after source
readback and replay. The copied mutated test executable, SHA-256
`83efce2c06265761af842483afa49c8d14c6689ed581884d2650b2d04fdd7731`,
ran the exact affected unit with `--exact --nocapture`: **0 passed,1 failed,
305 filtered, exit101**, failing at the corrected assertion. CDC decoded the
captured generated text and asserted that the complete declaration/binding
contains an actual newline and does not contain a literal backslash-n join.
The generated control text is `followup02-mutant-generated.js`, observed
output rather than a handwritten research helper.

The restored current test executable ran `doctest::tests::`: **59 passed,
0 failed,0 ignored,247 filtered**, exit0. Logs are
`target/a22-s03-cdc/followup02-{mutant-replay,final-replay}.log` and
`followup02-controls-2.log`; the Lykn-only witness is retained. CC's original
before/mutated sources and mutation/corrected/final logs are preserved, including
an initial exact-filter run that selected0 tests and was not counted as proof.
Its preserved before/after patch hashes to
`e23f6566395fa62b99220e1d497dbd44804ff4fbdec5a0a864b231f0e8cc3e68`.
CDC's first helper read only stdout while the generated print was on stderr;
that failed attempt remains separately recorded before the corrected replay.

The initial full tests above retain their `97cf6271` cutoff. The follow-up
changes only a string in a unit-test assertion; generator/runtime code,
libraries, fixture inputs, dependencies and the other test bodies are unchanged.
The affected doctest tests and discriminating mutation were freshly executed;
the other independently reproduced behavior evidence remains applicable by
that delta assessment. Lead refreshed the release CLI for S04 and owns its
subsequent full integrated gate. CDC released the old debug build cache after
these replays.
