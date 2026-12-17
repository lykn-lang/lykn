# S11 Book migration census — Book main `a83053c5`

Scope: the pinned Book corpus only. This is supporting evidence for the S11
gate, not Book acceptance and not an authorization to edit the Book. The exact
Book checkout `/Users/oubiwann/lab/lykn/book` is clean at `main`,
`a83053c500fed491f9fe17c513179dd235c55ac9`.

## Reproduced denominator and method

`git ls-files` at that pin reports 475 tracked files, of which 383 are Markdown.
The authored census helper `fence-denominator.lykn` reads that tracked Markdown
list and counts the Lykn-tagged fence headers/modes. It was checked and compiled
with the assigned S11 `lykn` binary, then its compiled output was run with the
assigned Deno and scoped Book/scratch read and scratch write permissions. Its
output is `fence-denominator.txt`:

| Book Markdown population | Count |
| --- | ---: |
| Tracked Markdown files | 383 |
| CommonMark fenced blocks in tracked Markdown | 757 |
| Standalone CommonMark `lisp` fences | 473 |
| `lisp` headers recognized by the pinned `lykn test` extractor | 476 |

The 476 extractor count breaks down as 446 plain, 16 `skip`, 9
`compile-fail`, 3 `fragment`, 2 `continue`, 0 other modes. The 476 is the
relevant **CLI-selected population** for `lykn test --fence lisp`, not a claim
that all 476 are complete standalone programs or need migration. It includes
three Lisp-looking examples nested inside two four-backtick Markdown examples
in `src/part6/chapter29/6-markdown-testing.md`. In the Markdown rendering these
are literal contents of outer `markdown` fences. The pinned parser at
`crates/lykn-cli/src/doctest.rs` skips four-backtick opening lines but continues
scanning inside them; its `test_extract_blocks_quad_backtick_fence_ignored`
test at line 1507 explicitly documents this limitation. Thus distinguish the
actual Book population (757 fenced blocks, 473 actual lisp fences) from the
real CLI extractor population (476 selected lisp headers).

The 757 CommonMark count is reconstructed from tracked boundary lines: 754
tagged triple-backtick openings plus five unlabeled triple-backtick blocks and
two four-backtick outer `markdown` blocks. Four tagged openings and their four
closing lines are literal code *inside* the two outer fences and are excluded
from the CommonMark total. A prior raw count of 754 triple-backtick closing
markers in `src/` was a delimiter count, not a total Book block denominator;
it omitted eight tracked Markdown files outside `src/` and treated nested
literal fences as standalone blocks.

The Lykn helper checks the full 383-file tracked list. Exact raw Lisp header
and mode counts also agree with the pinned extractor's `parse_fence_line` and
annotation mapping. No Book fence gate was rerun; root already reproduced the
selected 24-fence baseline, and this assignment was instructed not to rerun it.

`lykn run` could not be used for the helper because it looked for a project
`project.json` in the scratch/current working directory, and running in the
release source root would write under its protected `target/`. Instead, the
same assigned Lykn CLI compiled the Lykn helper to scratch; the exact assigned
Deno executed that output with explicit `--allow-read=/Users/oubiwann/lab/lykn/book,/private/tmp/lykn-s11-execution`
and `--allow-write=/private/tmp/lykn-s11-execution/book-census`. This is a
setup limitation, not a corpus or compiler failure. No Python, handwritten JS,
Book edit, source edit, or Git write was used.

## Confirmed Book fence dispositions

Line numbers below identify opening fences in the pinned Book. “Full” means the
fence presents a complete Lykn unit for the claim, not that this census reran
the fence. “Excerpt” marks syntax/content teaching snippets whose visible unit
does not declare every dependency. “Required diagnostic” marks an expected
rejection/source listing; keep it separate from positive runnable examples.

| Book path and fence | Observed source context | Proposed S11 disposition |
| --- | --- | --- |
| `src/part2/chapter5/5-truthiness.md:36` | `if-let` uses `(Some user)` and prose says values use `Some`/`None`; no family declaration in this unit. | Add a complete local Option-like family to the example and qualify the case pattern; keep the ordinary truthiness arm as an ordinary control. |
| `src/part2/chapter9/5-exceptions.md:145` | One full local `(type Result ...)` plus `Ok`/`Err` construction in the same fence. | Retain as full local-owner example; qualify both constructor uses and revise “compiler ensures both” only to the bounded proof actually established by the subject. |
| `src/part2/chapter9/6-match-preview.md:5` | `Ok`/`Err` patterns against open `response`; no family declaration. A syntax preview, not a closed-family proof. | Keep explicitly as an excerpt or add a local family and qualified cases plus `_` fallback. Do not state that these arms alone prove exhaustiveness. |
| `src/part2/chapter10/1-why-adts.md:38,46` | Separate declaration-only Option fence and use-only `match` fence. The second does not include the declaration; it uses flat `(Some user)` and `None`. | Make the match a complete unit with a local family and qualified cases, or label it clearly as an excerpt with owner context. Revise the blanket “forget None is a compile error” claim to the bounded local-family proof and actual diagnostic. |
| `src/part2/chapter10/2-type.md:7,41` | Declaration-only local Option/Result and Shape examples. The adjacent JavaScript blocks at lines 18 and 27 are reference-only generated output. | Retain declarations; replace or re-verify generated output against accepted nominal representation. Keep these rows distinct from actual constructor consumers. |
| `src/part2/chapter10/2-type.md:92` | Full Measurement family; constructs `Count` and `Unspecified` in checked/strip explanation. | Qualify fielded construction and zero-case value (`Measurement:Count`, `Measurement:Unspecified`); keep checked/stripped claim paired to actual compiler evidence. |
| `src/part2/chapter10/3-match.md:8` | Full local Shape family and fresh `(Filled 7)` subject, flat `Filled`/`Empty` patterns; a positive complete example. | Migrate constructor and both patterns to Shape-qualified forms; add paired equal-tag foreign-owner/fallthrough case per Book map. Nested `Ok`/`Some` prose at lines 61+ is an excerpt and needs explicit owner spelling, not a claim of nested coverage. |
| `src/part2/chapter10/4-guards.md:11` | Full local Lunch family, Soup constructor and guarded/un-guarded Soup/Salad patterns. | Qualify all owned uses and preserve false-guard retry as executable behavior. |
| `src/part2/chapter10/4-guards.md:35` | Local Filling family and guarded-only match; prose presents an expected rejection, but the opening tag is plain `lisp` (the normal compile-check mode), not `lisp,compile-fail`. | Keep as a required diagnostic/control, qualify owner/case, and verify actual pinned behavior before choosing its fence mode. If the pinned route rejects, use an explicit expected-failure route and retain exact diagnostics; if it accepts, correct the prose rather than treating this fence as a rejection test. This census did not rerun it. |
| `src/part2/chapter10/4-guards.md:58` | Full local Fruit family and match with an unguarded Apple then guarded Apple plus Banana. | Qualify every constructor pattern; preserve the reachability control separately from false-guard retry. |
| `src/part2/chapter10/5-structural.md:14,48,62,88` | `obj` patterns over plain host/data objects; no local ADT declaration or owned case pattern. Lines 62 and 88 show raw structural reachability/failure cases. | Retain as structural examples and compatibility controls. Do not qualify object keys or reinterpret a plain `tag` field as nominal identity. The paired lesson should add a separate validated nominal reconstruction example. |
| `src/part2/chapter10/6-match-expression.md:7` | Full local Shape family; fresh construction and multiple expression-position matches use flat case names. | Qualify constructions and patterns; retain value-context behavior and any fallback needed for open positions. |
| `src/part2/chapter10/7-exhaustiveness.md:11,38,58,74,86,112` | Text fences 11/38/58/74 are required source/diagnostic evidence (fresh local Shape, guarded-only closed family, open `:any` parameter, guarded open-value fallback); line 86 is a full ordinary binding fallback over `:any`; text line 112 is a raw/open-value structural excerpt. | Preserve each source and expected diagnostic separately. Retain line 86 as an open-value fallback control; it has no ADT use to migrate. Nested `(Ok (Some value))` at line 103 is prose syntax, not an executable fence, and should show explicit owners without claiming recursive exhaustiveness. |
| `src/part2/chapter10/8-option-result.md:7,18,30,43` | Four separate examples use ownerless prelude `Some`/`None`/`Ok`/`Err`; producer and consumer examples have no local declaration in their own fence. Page claims an auto-imported `lykn/core` prelude. | Remove the false prelude claim. Each positive example that remains executable needs its own explicit local family and qualified constructors/patterns; keep actual Option/Result package work with Project11. Update prose about enhanced compiler diagnostics to match only a real provider, if one exists. |
| `src/part3/chapter13/5-nil-safe.md:5` | `some->` on ordinary nullable JS data. | Retain unchanged as raw nil/interop control. |
| `src/part3/chapter13/5-nil-safe.md:35` | Combined nil-safe and ADT excerpt; `(Some addr)` use in `if-let` has no local type in this fence. | Preserve the `some->` nullable example, add an explicit local family and qualified `if-let` pattern, or label the ADT portion as an excerpt. |
| `src/part3/chapter13/6-if-let.md:7,27,38` | Ownerless `Some`/`Ok` patterns; the third is a PascalCase-constructor syntax example. No local family declarations. | Add full local family context and qualify cases; update PascalCase-as-identity prose. Name-based fallback is not owner evidence under S01. |
| `src/part3/chapter13/6-if-let.md:46` | Simple lowercase binding with nil check. | Retain as ordinary nil-binding control. |
| `src/part3/chapter13/6-if-let.md:56` | `obj` structural property pattern. | Retain as structural control. |
| `src/part3/chapter13/8-putting-together.md:7` | Local Option declaration only; no consumer in the same unit. | Classify as declaration-only; optionally make it meaningful with a local qualified use, but do not count it as a migrated case consumer. The pipeline fence at 27 is unrelated. |
| `src/part3/chapter14/3-library-patterns.md:11,55,68,84,100` | S10 checked nested selection, callback/DOM snippets, and plain `obj` structural API-response match; no local ADT case. | Retain existing examples; specifically retain line 84 as structural matching. Add the map-required complete foreign-data validation/reconstruction example with a local Label/Envelope family and show serialization/copy loses nominal membership. |
| `src/part4/chapter18/6-obj-vs-type.md:25,33` | Type declaration and separate use-only match with `Success`/`Failure`; the latter has no owner definition in its own tested unit. | Make the case match self-contained with a local family and qualified patterns, or mark it an excerpt; pair with a structural plain-object example/fallback so the page’s local-versus-structural contrast survives. |
| `src/part3/chapter17/4-error-handling.md:47` | Full `safe-fetch` plus caller match, but no Result type declaration in the fence. | Add a local Result-like family in this unit and qualify `Ok`/`Err`; retain try/catch distinction. The dialogue/prose in `chapter17/0-opening.md` also describes Err wrapping and must not imply an automatic runtime. |
| `src/part5/chapter25/2-json.md:13` | Result-producing JSON parser inside one otherwise complete Lisp fence; no local Result type. | Add a local Result-like family and qualify constructors. Revise line 64’s claim that tagged values round-trip as ordinary `{tag, value}` JSON: S11’s nominal membership is not preserved by JSON, so reconstruction must validate and call the local constructor. |
| `src/part6/chapter27/5-fetch.md:31` | Result constructor use in `safe-fetch`; no local Result family. | Add explicit local family and qualify constructors; do not imply a prelude. |
| `src/part6/chapter29/6-markdown-testing.md:27,47,53` | Three `lisp`-looking code lines nested inside outer four-backtick `markdown` examples. Real pinned CLI extractor still sees all three. The latter two use `continue`, declare Color then match flat `Red`/`Green`/`Blue`. | Line 27 is an illustrative compile/output sample and a parser-extracted false positive for standalone Book fences. Lines 47/53 are parser-extracted continuation examples with a real local ADT declaration/use; qualify the three patterns while preserving continuation. Keep the scanner limitation explicit in the census. |
| `src/part8/chapter36/5-cli.md:3` | Full CLI-source listing uses `Ok`/`Err` in `main` and `parse-args`, but declares no Result family. | Add a local `Result`/`CliResult` family and qualify constructor/pattern occurrences in this same source unit. Update `chapter36/7-together.md`’s “Result (CLI args)” summary to describe this local design. |
| `src/part8/chapter38/3-api.md:5,35`; `src/part8/chapter38/5-wiring.md:5` | Book-only intended multi-module program: Chapter38 structure names `api.lykn` and `app.lykn`; first API fence exports two functions producing `Ok`/`Err`, following fence consumes `list-entries`, and Wiring consumes `shorten-url`. No Result family/import is shown. The pinned Book contains no physical `.lykn` files for this project. | Do not treat as a real tracked package/runtime consumer. Proposed S11-safe edit: return explicit structural records (e.g. `obj :ok true :value ...` / `obj :ok false :error ...`), use object patterns with `_` fallback in app, and document the open boundary. If retaining qualified nominal Result across files, route exact owner import/consumer ABI to S12/Arc06; S11 local identity does not establish it. Also repair the chapter’s omitted ordinary module imports as the paired lesson requires. |

## All-owner and cross-page correction

The exact-token filter above seeds Option/Result review; it is not an all-ADT
filter. A separate tracked-Book search for `(type` yields 25 textual hits,
including non-Source IR prose and declarations outside the Option/Result family.
Reviewing the Book’s project maps and actual case spellings adds these material
uses that the token filter did not catch:

| Book path and occurrence | Observed family/use | Proposed disposition |
| --- | --- | --- |
| `src/part1/chapter2/3-the-surface.md:108` | Full local `Shape` type plus `describe` function patterns for Circle, Rect and Point over an explicit `:any` input; explicit `_` fallback already exists. Prose below claims tags are the discriminator and says types expand to constructor functions. | Qualify every case pattern with `Shape`; retain the explicit fallback for open `:any`. Revise representation prose to preserve only documented source-level guarantees (do not promise plain tag equality as nominal identity). This is an actual owned declaration and consumer, missed by the Option/Result census. |
| `src/part2/chapter5/2-type-keywords.md:49` | Local declaration-only `(type Circle (Circle ...))` in the constructor-fields teaching fence; type and case share the spelling `Circle`. No consumer is shown. | Keep as declaration-only; audit owner/case spelling collision under the accepted Source contract. Do not infer a package consumer. If adding a use, spell it `Circle:Circle` and keep builtin `:number` unchanged. |
| `src/part4/chapter20/6-functional-alternative.md:23` | Full local Shape declaration, Circle/Rect patterns and direct Circle/Rect calls in the same fence. | Qualify patterns and constructor calls with `Shape`; retain the explicit fallback because `area` accepts arbitrary `:any`. Update the `data is transparent` claim if it asserts a plain-tag representation. |
| `src/part8/chapter36/2-the-ir.md:6` | Declaration-only Block family. The chapter’s project map later names separate `parser.lykn` and `renderer.lykn` modules (`chapter36/1-the-project.md:15-21`). | Keep this declaration distinct from its cross-file uses. The paired lesson must say which source unit owns Block and either keep nominal use local or use a structural module-boundary contract with fallback; do not imply same-file local ownership automatically crosses modules. |
| `src/part8/chapter36/3-parser.md:42,56,78` | Parser project code uses `(Empty)` at line 42, `(Heading ...)` at 56, `(CodeBlock ...)` at 78. The Block family is introduced on the prior IR page; `Empty` is a zero-field case currently written as a call. | Within the owning parser unit, qualify constructors with `Block` and write `Block:Empty` as a value. State how the parser's values cross to the separate renderer module. |
| `src/part8/chapter36/4-renderer.md:22,24,26,29,35,37` | Renderer project code flat-matches Heading, Paragraph, CodeBlock, ListBlock, Blockquote and Empty. It takes explicit `:any block` and already has `_` fallback. | This is a cross-module intended consumer in the project map, not a locally declared Block consumer in the fence. S11-safe option: structural object patterns on the documented fields/tag with the existing fallback, while keeping nominal Block construction and any closed-family proof inside its owning unit. Qualified nominal patterns across modules require the owner/import contract routed to S12/Arc06. |
| `src/part8/chapter37/2-data-model.md:6` | Declaration-only `ShortUrl` family with one fielded `Entry` case. Chapter37 project map names separate `storage.lykn` and `routes.lykn` (`chapter37/1-the-project.md:25-32`). | Keep the declaration as its own owner row; explicitly assign the owner’s module before updating dependent examples. |
| `src/part8/chapter37/3-storage.md:12,22-24,32-33,41-43` | Storage project code flat-matches Entry in `save-entry` and `increment-clicks`, and constructs Entry in `get-entry`, `list-entries`, and incremented values. These local storage uses can share one local owner if the family declaration is placed in the storage unit. | Include the complete `ShortUrl` family in the owning storage unit or label excerpts with owner context; qualify every local case use. Preserve explicit conversion to/from plain KV objects, and clarify whether stored/reconstructed values retain or regain nominal identity. |
| `src/part8/chapter37/5-routes.md:35,55` | Routes constructs Entry for `save-entry` and matches Entry from `get-entry`; route and storage are separate modules in the intended project. | These are intended cross-module owner uses, not a tracked compiled package consumer. Proposed S11-safe option: use a structural data record at the route/storage boundary with explicit fallback, keeping ShortUrl-owned construction/membership inside storage; otherwise route exact owner API/import contract to S12/Arc06. |

These Chapter36/37 programs are **Book-intended module examples**, not actual
tracked package source or downstream runtime consumers: the pinned Book tree
contains no `mdify` or `shortn` `.lykn` files. Chapter38 has the same distinction
for its `api.lykn`/`app.lykn` sketch. A local ADT family may be used wholly
inside its owning module under S11; a second module’s qualified nominal use is
not established by that local proof. Structural records and structural patterns
with explicit fallbacks are a proposed way to keep these multi-file lessons
within the current authority. The alternative—carrying exact owner identity
through exported/imported values—belongs to S12/Arc06 and must be treated as a
dependency, not presumed available.

## Remaining exact-token pages and dispositions

The tracked token query for `Option`, `Result`, `Some`, `None`, `Ok`, `Err`
found 122 lines in 32 Markdown files. The rows above cover confirmed source
uses and the parser-extracted Chapter29 snippets. Other paths are classified
here so spelling alone is not mistaken for an ADT consumer:

| Path(s) | Finding and proposed disposition |
| --- | --- |
| `src/part2/chapter10/0-opening.md`, `9-closing.md` | Dialogue/prose only. Retain the story, but ensure the Bridgekeeper joke does not imply a built-in prelude or unrestricted exhaustiveness. |
| `src/part2/chapter10/3-match.md`, `7-exhaustiveness.md` | Prose nested case syntax only; explain `Result:Ok` / `Option:Some` owner transitions and preserve the explicit caveat that nested patterns do not prove all payload combinations. |
| `src/part2/chapter10/5-structural.md` | “Some APIs” is ordinary prose; page’s executable `obj` cases are intentionally structural (see table above). |
| `src/part3/chapter15/1-object-destructuring.md` | Prose analogy (“same insight that makes `(Some v)` work”) rather than a runnable consumer. Update the analogy to say a constructor pattern must resolve through its local owner. |
| `src/part3/chapter17/0-opening.md` | Dialogue/prose says `(Err ...)` wraps rejected promises. Align it with the local-family example in Ch17/4; do not imply `Err` is an auto-imported prelude constructor. |
| `src/part2/chapter5/0-opening.md`, `src/part6/chapter31/6-closing.md`, `src/part7/chapter35/4-lessons.md` | `None`/`Some` are ordinary English words in narrative prose. No code migration. |
| `src/part2/chapter5/5-truthiness.md` | Actual `Some` pattern consumer; see the fence row above. |
| `src/part3/chapter13/8-putting-together.md` | Local declaration-only Option; see fence row above. |
| `src/part6/chapter27/5-fetch.md`, `src/part5/chapter25/2-json.md`, `src/part3/chapter17/4-error-handling.md` | Actual ownerless Result examples; see fence rows above. |
| `src/part6/chapter28/1-why-deno.md`, `src/part4/chapter19/6-array-like.md` | Search hits are ordinary `result`/“Some APIs” language, not ADT values or constructors. No migration. |
| `src/part7/chapter33/2-classifier.md` | `(type Option ...)` is IR/classifier documentation, not Lykn Source execution. Retain as a language-implementation sketch; avoid implying an ambient Option package. |
| `src/part7/chapter33/4-three-phases.md` | Prose says built-in Option/Result metadata is registered. No lisp ADT fence here; revise this compiler claim to match the explicit-local-family model and Project11’s future library boundary. |
| `src/part7/chapter35/3-heritage.md` | “Option/Result” describes Rust influence, not a Lykn runtime provider. Clarify that it is a design influence, not an implemented Lykn prelude. |
| `src/part8/chapter36/7-together.md` | Summary of the Chapter36 CLI project’s Result use. Match it to whichever local Result or structural-record disposition is chosen for the Chapter36 source fence. |
| `src/part8/chapter38/3-api.md`, `5-wiring.md` | Intended cross-module producer/consumer; see the explicit Book-only boundary and proposed structural-record disposition above. |
| `src/SUMMARY.md`, `src/preface/README.md` | Table-of-contents words and a literary “None was quite right”; no language use. |

## Bounded unknowns and gate implication

- The source-pinned Book does not contain the Chapter38 physical application
  files promised by its directory sketch. The ownerless cross-file behavior is
  therefore a teaching example, not an observed package runtime dependency.
  The structural-record proposal is a recommendation for paired Book authoring;
  no implementation or consumer proof was attempted.
- Chapter10 §§1, 2, 3, 4, 6 and 8 plus Chapters 5, 9, 13, 17, 25, 27, 29, 36
  and 38 contain the migration/use cases enumerated above. Some fences are
  incomplete compile-only excerpts; do not treat their passing parse as proof
  of nominal runtime membership. The full Book gate must later rerun the real
  extractor after edits and report skips, diagnostic cases, checked/stripped
  execution and outputs separately.
- `src/part8/chapter37` is included in the pinned 383-file Markdown denominator.
  Its `ShortUrl.Entry` family and uses are captured in the all-owner table.
  The Option/Result token query alone would have missed them. Other families in
  the Book still require the same owner-first census method: this addendum
  records the known Block/Shape/Circle cases, but it does not claim a complete
  semantic review of every ordinary `match` or every capitalized identifier in
  all 476 CLI-selected Lisp snippets.
- This census does not close the edition’s rendered HTML/EPUB/human-review gate,
  and it does not assert all 476 CLI-selected blocks have been semantically
  inspected. It proposes a precise migration map and preserves separate
  executable, diagnostic, structural, excerpt and parser-false-positive
  populations.
