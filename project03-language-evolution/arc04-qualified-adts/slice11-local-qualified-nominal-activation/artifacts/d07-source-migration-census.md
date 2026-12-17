# Delivery 07 census — source and paired Book

Date: 2026-12-17. Evidence only. No source, Book, planning, Git ref, staging,
commit, or promotion changes were made. No Python or mock/replacement behavior
was used.

## Pins and method

| Surface | Live upstream | Private D06 pair | Census result |
|---|---|---|---|
| Compiler | `release/0.6.x` `d91e3ba6443bb05c9a5d5d31a18b7a6510bc5b57` | `codex/s11-local-qualified-adt` `ce45825269290288f3f117d3f568bdff4b4f7753` | Live archive: 334 tracked `.lykn`/`.lyk` paths, 334 reader records, no direct parse errors and no nested literal parse errors. |
| Book | `main` `a3da36ad895aeb5d51cbb3e336c77e483fc47b3f` | `codex/s11-local-qualified-book` `ff5d438984111d050e67e5e2c6b513618538a6d6` | Both have 475 tracked files / 383 Markdown files. Live main: 483 CLI-selected `lisp` headers (453 plain, 16 skip, 9 compile-fail, 3 fragment, 2 continue). Private pair: 484 (454 plain; same other modes). |

The private D06 pair is not the live tip. Compiler live main is ahead from
shared base `d8a4e4e47dd9835f705518fa73c0531e706eea2f`; Book live main differs
from the private Book pair. The source tree was exported with `git archive`
and the existing Lykn census helper parsed the actual release tree. It was
compiled with the real 0.6.0 native CLI and run by Deno 2.9.6 using the pinned
`packages/lang` reader from the archive. Deno cache and executable:
`/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno` and
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`.

Scratch reproduction artifacts are under `/private/tmp/lykn-s11-migration/`:
`source-files.txt`, `source-census.ndjson`, `book-main-markdown-files.txt`,
`book-main-census.txt`, `book-markdown-files.txt`, and `book-census.txt`.
The exact helpers are the committed Lykn files in the S11 planning artifacts:
`parsed-source-census.lykn` and `book-fence-census.lykn`. The helper scans
tracked paths; it does not decide whether a token is an actual consumer.

Since prior source pin `124945c1`, the source tree has 334 rather than 333
Lykn paths. The delta is two modified examples (`examples/surface/account-transitions.lykn`,
`examples/surface/fish-messages.lykn`) and new
`examples/surface/grouped-mutation.lykn`; none declares or consumes an ADT.
Current live declarations remain 18 direct forms
in 12 files; nested source literals contribute 17 forms in 7 files. This is a
candidate denominator, not a count of required edits.

## Contract readback and loaded scope

Read source `AGENTS.md`, `skills/lykn/SKILL.md` (workflow, document selection,
source forms/types/patterns, CLI/testing sections), relevant source guides
`00-lykn-surface-forms.md`, `01-core-idioms.md`, `05-type-discipline.md`, and
`09-anti-patterns.md`; S11 active prompt, plan, ledger, S01 accepted contract
sections “Source forms, binding resolution, and diagnostics” and “Runtime
representation, match guards, and mutation,” D06 verification, prior parsed
source census, Book migration census, Book boundary disposition and delivery
map. Also checked the D07 prompt. The accepted boundary is: declarations do
not create flat case bindings; owner resolution uses lexical identity and
qualified construction, matching and guards are nominal. The D04–D06
implementation uses a temporary qualified-use activation bridge while the
corpus is migrated; that is a checkpoint, not an S01 semantic rule. Ordinary
structural object patterns and existing raw/lax/kernel routes remain separate.
Migrate source consumers and correct documentation, but keep public ABI
composition, imported owner identity and optional prelude work with
S12/Arc06/Project11.

## Compiler source: exact managed Lykn populations

### Production examples

These five tracked examples contain actual local families and consumers and
are managed migration sites. Qualify owned constructors, values and patterns;
retain structural controls. `data-types.lykn` and `threading.lykn` additionally
use the unprovided implicit `Some`/`None`/`Ok`/`Err` runtime; for runnable
local examples, declare an explicit local family or route to a real available
provider. Do not claim Project11 prelude support.

| Path | Actual local use and disposition |
|---|---|
| `examples/surface/data-types.lykn:20-90` | `Outcome` and `Tree` are declared locally; `Success`/`Failure`, `Leaf`/`Node` calls and patterns are unqualified and migrate to their owners. Separate `Some`/`None` and `Ok`/`Err` examples currently assume a runtime provider and need explicit local-family context or a real provider. |
| `examples/surface/geometry-and-units.lykn:17-61` | `Temperature` and `Shape`; constructor, pattern, argument and return examples use unqualified cases. Preserve named scalar boundaries; do not claim this proves selected-object guard geometry. |
| `examples/surface/guessing-game.lykn:18-35` | Local `GuessStatus`; `TooHigh`, `TooLow`, `Correct` cases are unqualified in construction/pattern use. |
| `examples/surface/showcase.lykn:7-23` | Local `Shape`; qualify `Circle` construction and pattern. Inspect raw-object comparison as a distinct structural control. |
| `examples/surface/threading.lykn:82-124` | Local `UserResult`; `Found` calls and `if-let` patterns migrate. Separate later `Some`/`None` `when-let` samples, which assume unavailable runtime constructors. |

### Test inputs and fixtures with real migration impact

| Path | Disposition |
|---|---|
| `test/fixtures/builtin-type-boundaries.lykn:20,79` | Local `Envelope.Box`; qualify construction while preserving builtin `:symbol` precedence and the scalar named-boundary check. This is not selected-object geometry. |
| `test/fixtures/semantic-roles/adt-exported-fields.lykn:1-22` | Inline-exported `T:E` remains an intentional compatibility control with flat pattern source. Preserve it; the current qualified inline pattern route is intentionally rejected. Any nominal counterpart is a separate S12-paired test because changing inline export behavior crosses the public ABI seam. |
| `test/fixtures/semantic-roles/adt-unexported-fields.lykn:1-22` | Private local `T:E` is a migration target. Use a real nominal instance with configurable getter payload slots for the owned-order assertion, and keep separate plain-tag/wrong-owner structural controls. |
| `test/fixtures/semantic-roles/adt-pattern-correctness.lykn:1-123` | Local `Option`, `InnerValue`, `ZeroForms`; migrate their real constructors and owner patterns, including zero values and `if-let`/`when-let`. Keep `(obj ...)` subjects/patterns structural. Keep their nested fields' declared owner explicit. Getter controls using object specimens need a separate nominal case where the assertion is about an owned constructor. |
| `test/fixtures/semantic-roles/adt-pattern-macro-hygiene.lykn:6-29` | Qualify local `Option` construction/patterns in macro invocations/consumers while retaining the actual expansion and hygienic binding test. Do not blanket-edit generated expansion expectations without checking the expanded source/consumer boundary. |
| `test/fixtures/tail-try-contract/runtime.lykn:141-145` | Local `TailOption`; migrate constructor and conditional patterns while preserving the abrupt-tail/try/finally regression purpose. |
| `test/surface/type_test.lykn:7-105` | Embedded compile snippets assert existing declarations/lowering, plus direct `Color`, `Option`, `Shape` execution. Update positive owner uses; retain an explicit flat/legacy compatibility assertion only where the contract requires it. Do not confuse compile-output snapshots with independent source consumers. |
| `test/surface/match_test.lykn:35-70` | Embedded local `Option` source and generated-output assertions. Migrate positive source strings and keep structural object-pattern tests. |
| `test/surface/conditional-binding_test.lykn` | Embedded `Option` source exercises `if-let`/`when-let`; qualify positive owner patterns and keep ordinary nil-binding control. |
| `test/forms/dd-37-batch7-small-forms_test.lykn`, `dd-37-batch8-large-forms_test.lykn`, `dd-37-helper-extraction_test.lykn`, `dd-50_test.lykn` | Embedded literal source contains local `Option`/`Color` declarations and use. Update source literals and macro expansion assertions with their consumer boundary; keep unrelated form-count/expansion purposes. |

Parsed helper identifies all seven string-literal files above. The direct
source declaration paths are exactly the five production examples plus the
seven fixture/test inputs shown above (18 direct forms/12 files). Embedded
forms partly overlap direct files; do not add their counts to direct owner
counts as though each were separate runtime users.

### Public/native compiler test and implementation seed populations

These are not Lykn application migration sites merely because they contain
`(type ...)` snippets. Migrate only the assertion inputs whose semantic
purpose is now qualified local construction/matching; retain explicit tests
for the legacy/raw route, diagnostics, exporter compatibility, and generated
names. Keep canonical JS and embedded JS mirrors synchronized.

- Native CLI examples/tests: `crates/lykn-cli/src/compile.rs`, `doctest.rs`;
  `crates/lykn-cli/tests/match_clause_validation.rs`,
  `native_semantic_preparation.rs`, `discard_declarations.rs`,
  `void_annotation_admission.rs`.
- Native language analysis/emission snippets: `crates/lykn-lang/src/analysis/{lexical_owners,local_types,match_check,match_subject}.rs`,
  `src/binding.rs`, `src/emitter/dts.rs`; tests
  `crates/lykn-lang/tests/{discard_bindings,emission_results,generated_name_hygiene}.rs`.
- Public JS tests: `test/expander/{binding-walker-parity,lexical-regions}.test.js`,
  `test/forms/{discard-bindings,remaining-discard-bindings,public-generated-names,reserved-binding-output,void-annotation-admission}.test.js`,
  `test/forms/surface-type-context.test.js`,
  `test/forms/language-surface-runway.test.js`, and
  `test/forms/qualified-adt-pattern.test.js` / `qualified-adt-guards.test.js`
  on the private D06 branch. In `surface-type-context`, migrate ordinary
  private-owner pattern/effect-order assertions from same-tag plain objects to
  actual nominal instances with configurable getter slots; keep inline-export
  and macro-inline-export tests as compatibility/ABI controls until S12 pairs
  a supported nominal counterpart. Preserve separate structural,
  foreign-owner and wrong-tag controls.
- Compiler implementation contains analysis/emitter source snippets, not
  consumers: native `analysis/*`, `classifier/*`, `emitter/*`; Public
  `packages/lang/{classifier.js,expander-core.js,surface-helpers.js,surface-type-context.js}`
  and the embedded mirrors under `crates/lykn-lang/embedded/packages/lang/`.
  Preserve their tests' mechanism and route contracts; do not migrate all
  matching strings by spelling.
- `lib/htmx/runtime.lykn:629` has ordinary string/control matching and is a
  broad-search false positive; leave it unchanged.

## Deliberate compatibility, bridge, and export boundaries

The temporary activation bridge exists to stage qualified behavior while the
owned local corpus is migrated. It is not permission to keep unqualified uses
in owned examples indefinitely, nor to change all existing patterns globally.
The following are distinct controls and must survive source migration:

1. Strict Public Source unregistered PascalCase positional structural fallback:
   `test/forms/language-surface-runway.test.js:240-268` matches a plain
   `{tag:"Legacy", payload:13}` and asserts output `13`. Keep it as an
   explicit unregistered/structural compatibility case, separate from a new
   declared-owner qualified nominal test. Native's known different failure on
   unregistered positional fields remains a route difference to report.
2. Plain same-tag and raw/kernel/lax cases remain structural compatibility
   controls. Preserve the explicit kernel and `--no-strict` / raw form tests;
   do not relabel their cases as owned nominal types. Keep explicit `obj`
   pattern tests in `adt-pattern-correctness.lykn` structural.
3. Inline-exported cases are a public ABI boundary. Preserve
   `test/fixtures/semantic-roles/adt-exported-fields.lykn` as an inline-export
   compatibility control: the current qualified inline pattern route is
   intentionally rejected. Same-unit/public/macro export inputs in
   `test/forms/surface-type-context.test.js` must likewise remain distinct
   from a cross-module consumer. Any nominal inline-export counterpart must
   be paired with S12. The one-case native two-module
   consumer reproduction is scratch evidence at
   `/private/tmp/lykn-s11-execution/root/witnesses/exported-local-producer.lykn`
   and `exported-legacy-consumer.lykn`, with JS/DTS output under
   `root/replay/exported-*`. It prints producer `7`, consumer `9 Rejected`,
   and exposes flat named JS exports plus structural DTS. Preserve that exact
   legacy oracle until S12 supplies matching JS/TS ABI and consumer checks.
   Public/browser multi-case inline export has a distinct existing failure
   (`expression slot must expand to a single form`); do not claim it works.
4. Source-guide public declarations in `docs/guides/10-project-structure.md:484-487`
   show exported `User` and `ApiResult`. Their generated public declarations
   and actual consumer contract are S12-owned; keep as public examples only
   after editing source uses that do not alter export shape, and do not
   activate new case ABI here.
5. Existing compiler tests that assert old flat emission are not all disposable:
   classify each as a compatibility oracle, a new qualified behavior test, or
   an obsolete owned source snippet. Root separately reproduced the concrete
   D06 S12 seam where a bound owner plus `(exports Accepted Rejected)` can
   yield dangling exports; do not globally activate/remove the bridge from
   spelling alone.

This census does not establish an all-downstream published consumer search.
The two-module native reproduction establishes one real public consumer
pattern and is sufficient to block casual ABI assumptions; no broader
absence claim is made.

## Source user documentation and guide allowlist

The following contain actual constructor/case-pattern examples or surface
claims and require owner-aware edits. Declarations without use are marked
separately; not every `(type ...)` occurrence should change.

| Path and exact locations | Census decision |
|---|---|
| `README.md:418-421` | Quick reference uses ownerless Option declaration/use patterns (`Some`, `None`, `if-let`, `when-let`); update to qualified source spellings and stop implying cases are flat bindings. |
| `skills/lykn/SKILL.md:339-370` | Full local `Option` plus flat constructor/pattern/conditional examples; migrate all affected examples to qualified syntax. |
| `skills/lykn/SKILL.md:894-904` | Feature summary shows ownerless Result calls/patterns; correct to qualified local examples or clearly scoped syntax summary. |
| `docs/guides/00-lykn-surface-forms.md:595-729` | Local Option/Shape teaching examples and match/guard/conditional examples use bare cases; migrate owned uses. The table at 682 also teaches legacy short pattern syntax and should be revised. |
| `docs/guides/01-core-idioms.md:1064-1099` | Local Result match and calls use bare Ok/Err; qualify examples and table rows. |
| `docs/guides/02-api-design.md:133-144,342-355,753-763,867-880` | Local SearchResult/Shape/Option uses; qualify local calls/patterns and keep the fallback/structural discussion accurate. Repeated Shape sample at 867 is another actual use. |
| `docs/guides/03-error-handling.md:713-722,830-867` | Local Option and AppError examples use bare constructor/pattern names; qualify them. |
| `docs/guides/04-values-references.md:625` | Point declaration only in matched area; no case consumer, so retain declaration and do not count as a migration site. |
| `docs/guides/05-type-discipline.md:114-171,558-572,630-638` | Local Shape examples, Option constructor/match, and repeated Shape patterns need qualified forms. Other declaration-only families in this guide are not consumers. |
| `docs/guides/10-project-structure.md:484-487` | Exported `User`/`ApiResult` declarations; no local consumer in this example. Public ABI/DTS claim must be coordinated with S12; do not invent case exports. |
| `docs/guides/11-documentation.md:243-250` | Local Option constructor example; qualify uses and keep the declaration context. |

The exact line ranges above are seed locations from the live archive. Before
editing, inspect each whole fenced example and surrounding prose, since some
are excerpts or compatibility summaries rather than complete programs.

## Paired Book census and remaining known owners

The private `ff5d438` Book contains paired S11 edits, but several are partial:
Chapter 2 §3's prose changed while its Shape patterns remain flat; Chapter 10
§§2–4 are materially migrated; Chapter 36 parser source changed while its
Block constructors/patterns remain flat; Chapter 38 structural result pages
changed. Live Book main `a3da36a` is a different baseline. The private pair's
484 extractor headers are +8 relative to earlier main-pin `a83053c5`; live
main at `a3da36a` has 483, +7. The helper's `lisp` count is the CLI-selected
population, not a count of complete standalone programs or migration sites;
Chapter 29's three inner Lisp-looking lines within four-backtick Markdown
fences remain extractor false positives/continuations that need their own
classification.

Remaining known Book migration/example and claim rows at the private pair:

- Chapter 2 §3 still has unqualified `Circle`, `Rect`, `Point` constructor
  patterns despite the source-level prose update; qualify owned uses and
  revise the claim that `tag` comparison alone establishes nominal identity.
- Chapter 10 §1 (local Option example and broader compile-error claim) and §8
  (ownerless Some/None/Ok/Err, unsupported auto-imported prelude claim).
- Chapter 10 §5 structural object families are deliberate controls; keep them
  structural and pair with the nominal demonstration rather than qualifying
  object keys.
- Chapter 10 §6 local Shape consumers and §7 Shape/Signal diagnostics, bounded
  exhaustiveness, open `:any` fallback; migrate owned cases and retain controls.
- Chapter 5 §2 declaration-only Circle; Chapter 5 §5 ownerless `Some`
  preview/use; Chapters 9 §§5–6 local/forward Result examples or excerpt.
- Chapter 13 §§5–6 and §8 (nil-safe, if-let, local Option examples); retain
  ordinary nil binding and structural object pattern.
- Chapter 14 §3 selected-value example plus structural API-response examples;
  add/retain validated reconstruction without claiming serialization keeps
  owner identity.
- Chapter 17 opening/§4 and Chapter 25 §2 ownerless Result claims/construction;
  use explicit local families and explain ordinary JSON data loses nominal
  identity.
- Chapter 18 §6 HttpResult, Chapter 20 §6 local Shape; qualify owned cases
  while retaining the explicit structural comparison/fallback.
- Chapter 27 §5 Result provider use; Chapter 29 §6 Color continuation patterns
  need qualification while preserving the `continue` template and unrelated
  extractor sample.
- Chapter 33 §§2/4 and §6 compiler claims: distinguish IR snippets from
  executable surface forms and correct unsupported prelude/identity claims.
- Chapter 36 §§2–7 Block/Result family: parser page changed in the pair but
  still uses flat `Empty`, `Heading`, `CodeBlock`, etc.; renderer's
  cross-module use, declaration ownership, zero-value syntax and
  module diagram/closed-family scope still need review. Keep declared nominal
  values within the owner unit or use the planned explicit structural module
  boundary; no imported nominal identity is established.
- Chapter 37 §§2–5 ShortUrl.Entry uses across storage/routes: keep ShortUrl
  local to storage and route/KV crossing structural per the accepted boundary
  disposition; validate and reconstruct at storage boundary. No physical
  source project is tracked by the Book.
- Chapter 38 §3/§5 has been converted on the private pair to explicit
  structural result records/fallbacks; retain its finite real producer /
  consumer evidence and complete imports. It is not a published Result ABI.
- `src/part8/chapter36/2-the-ir.md` and `chapter37/2-data-model.md` are
  declaration/owner-context rows, not standalone consumers; keep their
  relationship to actual unit scope explicit.

Book fence headers and exact paths are further enumerated in the existing
`artifacts/book-migration-census.md` and `artifacts/book-boundary-disposition.md`;
those earlier tables require refresh to `ff5d438` before any Book authoring.
The all-family list above is not a claim that every one of 484 selected blocks
has been semantically reviewed.

## Scope decision and open gates

### Independently reported runtime baseline

Root ran the original five production examples on an upstream-composed D06
tree at `20919d2bd1f633def42c598abe87698305632574` (live release changes
`d91e3ba6` plus unchanged D06 delta). The optimized CLI SHA-256 was
`bf44a8759e6509ba2a9b77634115528739782da3bc778c7c6c69072093590149`; command
was `./target/release/lykn run --cached-only examples/surface/<name>.lykn`.
This is root-reported output; individual logs were not archived. Geometry and
guessing-game succeeded with outputs
`{"fahrenheit":32,"celsius":0,"square":12,"circle":6.283185307179586,"triangle":12}`
and `["too high","too low","too low","correct"]`. `data-types.lykn`
fails at missing `Some`; `showcase.lykn` fails because the flat zero case
`Point` is treated as a function; `threading.lykn` fails before reaching ADT
examples on unrelated `(str:trim ...)` expansion with `ReferenceError: str is
not defined`. Therefore the full threading example cannot be used as a
migration success oracle; isolate its affected ADT section using the real
compiler if that unrelated failure persists.

Root also reports that the actual DD-37 browser bundle check on Deno 2.9.6
measured 84,362 gzip bytes against 81,920; this is above the budget by 2,442
bytes and remains a separate bundle gate. It is not a source-census result.

**Feasible source-only next step:** migrate the five local production examples,
the enumerated compiler fixture/test source inputs, and README/SKILL/guides by
qualifying true local ADT calls/patterns, making local Option/Result families
explicit where these examples promise runnable code, and retaining deliberate
structural/raw controls. This is a source corpus change; D07 itself did not
perform it. It does not require a new representation or emitter change.

**Separate from this migration:** (1) removal or global alteration of the
D06 temporary activation bridge, which must wait until owned local sites have
been converted and compatibility controls are explicit; (2) the precise
public JS/DTS ABI and changed inline-export consumer acceptance, owned by S12;
(3) imported/re-exported owner identity/package graph, owned by S12/Arc06;
(4) optional prelude `Option`/`Result`, owned by Project11. The current S12
reproduction (including D06's dangling-export case with a bound owner) is an
integration hold, not a prose problem. LQ-05 migration and LQ-06 scope remain
open. No compiler/Book change or ledger closure is authorized by this census.

## Verification limits

No Book fence tests, source suite, native/public runtime witness by this
reviewer, generated output oracle, HTML/EPUB render or published-package
consumer audit was run for this census. Root's example and DD-37 results above
are separately attributed. These require their assigned migration/verification
gate. Counts and parse outcomes above establish corpus coverage and candidate
sites only; they do not establish runtime semantics.
