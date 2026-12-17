# S11 paired Book census (fresh upstream + private D02–06 reconciliation)

## Pins and scope

- Live upstream Book: `/Users/oubiwann/lab/lykn/book`, clean `main` at `a3da36ad895aeb5d51cbb3e336c77e483fc47b3f`.
- Paired private Book: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/lykn-s11-local-qualified-book/lykn`, `codex/s11-local-qualified-book` at `ff5d438984111d050e67e5e2c6b513618538a6d6` (D06), clean at census start.
- Compiler pins supplied for the slice: release `d91e3ba6443bb05c9a5d5d31a18b7a6510bc5b57`, private compiler `ce458252`; the actual census helper was checked/compiled by `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/lykn-s11-local-qualified-adt/0.6.x/target/release/lykn` and executed with the assigned Deno 2.9.6.
- This report is supporting scope evidence, not Book acceptance or promotion approval. The Book gate remains held for implementation, paired review, full verification, and the separate edition acceptance.

## Fresh denominator and extractor semantics

`git ls-files` on live upstream yields **475 tracked files, 383 tracked Markdown files**. I replayed the tracked Lykn helper `artifacts/book-fence-census.lykn` against the live tree (helper source checked and compiled successfully). It reports **483 `lisp` headers**:

| Helper/parser classification | Count |
| --- | ---: |
| `lisp` selected headers | 483 |
| plain compile | 453 |
| `skip` | 16 |
| `compile-fail` | 9 |
| `fragment` | 3 |
| `continue` | 2 |
| other modes | 0 |

This is +7 selected headers from the older `a83053c5` census (476). The helper counts tagged headers among all tracked Markdown; it is not a count of independent complete programs. Static inspection of the pinned CLI `crates/lykn-cli/src/doctest.rs` confirms `parse_fence_line` rejects a line starting with four backticks, accepts the exact `lisp` tag or `lisp,<annotation>`, and the scanner continues scanning inside an ignored four-backtick outer block. Thus the three nested `lisp` lines at `src/part6/chapter29/6-markdown-testing.md:27,47,53` remain selected by the real CLI even though they are literal Markdown examples, not rendered standalone Book fences. The two latter snippets use `continue` accumulation within their heading section; preserve that behavior. The 483 count is the CLI-selected denominator, not a need-to-edit count.

Replay used the actual helper, not a replacement implementation: `lykn check <book-fence-census.lykn>`; `lykn compile <helper> -o <scratch JS>`; then assigned Deno with explicit read access to the live Book/scratch and write access only to scratch. Results are in `/private/tmp/lykn-s11-migration/book-census-run/denominator.txt`. No Python, Git refs, worktrees, or Book files were changed. No Book doctest gate was run in this census.

## D02–06 already present in the paired Book

The private branch includes these earlier paired deliveries; do not count them again as remaining work:

- D02 structural API/UI response records: `src/part8/chapter38/3-api.md:10,42,56` and `5-wiring.md:8`. Producers use `{ok,value}` / `{ok,error}` records; consumers match both shapes and retain an unknown-shape fallback. Imports are shown. Chapter 38 remains an illustrative multi-module HTTP/UI project, not a tracked full source project or published Result consumer. The isolated finite structural producer/consumer witness is independently recorded in `book-boundary-disposition.md`.
- D04 qualified local construction and zero-field values: `src/part2/chapter10/2-type.md:8,39,59,81,107`.
- D05 qualified matching and guard behavior: `src/part2/chapter10/3-match.md:14,39` and `4-guards.md:10,37,55`.
- D06 local named annotation guard teaching is integrated into §10.2's line 107 example. This is the paired lesson for S11's local owner behavior; it does not migrate other pages or make nominal ownership cross module boundaries.

The subsequent live-upstream Chapter 36 parser prose edit (current `3-parser.md`) still contains unqualified local `Empty`, `Heading`, and `CodeBlock` uses; it did not migrate the owner/case examples. The private branch is based at the specified D06 and does not include unrelated later upstream Book commits.

## Reader-facing migration sites still open

Opening fence line numbers below are from the paired private Book at `ff5d4389` unless noted. A “fence” can be an excerpt, diagnostic, or continuation fragment; update its stated role and keep its existing expected behavior. Do not turn source snippets into executable complete units by implication.

| Exact Book section/fence | Current owner/use and required disposition |
| --- | --- |
| `src/part1/chapter2/3-the-surface.md:107` (Ch 2 §3) | Local `Shape`, flat `Circle`/`Rect`/`Point` patterns over `:any`, existing `_` fallback. Qualify all cases, keep the open-input fallback, and replace tag-only identity / “type expands to constructors” claims with bounded local owner semantics. |
| `src/part2/chapter5/5-truthiness.md:36` (Ch 5 §5) | `if-let` uses `(Some user)` with no family in the unit; nearby prose uses `None` and `(Some 0)`. Make it a complete local Option-like family and qualify the pattern, or clearly label it an excerpt. Preserve the ordinary truthiness comparison. |
| `src/part2/chapter5/2-type-keywords.md:49` (Ch 5 §2) | Declaration-only `(type Circle (Circle ...))`; no source case consumer. Keep the typed field, explain/verify same owner/case spelling under source resolution, and do not count as a migrated consumer. |
| `src/part2/chapter9/5-exceptions.md:145` (Ch 9 §5) | Full local `Result`, but constructs flat `Ok`/`Err`. Qualify construction and bound any exhaustiveness statement to what this subject proves. |
| `src/part2/chapter9/6-match-preview.md:5` (Ch 9 §6) | Ownerless `Ok`/`Err` preview against open `response`; classify as excerpt or supply a local owner plus fallback. Two arms alone do not establish closed coverage. |
| `src/part2/chapter10/1-why-adts.md:37,45` (§10.1) | Separate declaration-only Option fence and use-only flat-case fence. Make the latter self-contained or explicitly an excerpt; narrow the blanket “forget `None` is a compile error” claim to a demonstrated local closed-family case and its actual diagnostic. |
| `src/part2/chapter10/6-match-expression.md:7,44` (§10.6) | Local `Shape`; constructors and fielded/zero-field patterns remain flat in statement, binding, tail, and nested value positions. Qualify each and preserve expression-position behavior. The single guarded-only example retains its expected missing-coverage diagnostic. |
| `src/part2/chapter10/7-exhaustiveness.md:11,38,58,74,86,112` (§10.7) | Lines 11/38/58/74 are source/diagnostic controls (local Shape, guarded-only closure, open `:any`, guarded open fallback); line 86 is ordinary binding fallback over `:any`, and 112 is structural/open matching. Qualify owned cases and preserve each separate diagnostic/control. Do not migrate the binding or structural controls as ADT consumers. Prose nested case at line 103 needs explicit owner transitions without claiming recursive exhaustiveness. |
| `src/part2/chapter10/8-option-result.md:7,18,30,43` (§10.8) | Four examples assume ambient `Option`/`Result` constructors. Remove the false `lykn/core` auto-prelude claim. Any kept executable producer/consumer needs an explicit local family and qualified calls/patterns; keep optional runtime library work with Project11. |
| `src/part2/chapter10/5-structural.md:14,48,62,88` (§10.5) | Existing `obj` cases are intentionally structural and remain preservation controls. Add the paired bridge from foreign plain data through validation into a local nominal family, including the “copy/serialization loses membership; constructor restores it” explanation. |
| `src/part3/chapter13/5-nil-safe.md:35` (Ch 13 §5) | Combined nil-safe/ADT excerpt uses `(Some addr)` with no local owner. Keep `some->` nullable behavior and declare a local owner or label the ADT part as an excerpt. Its line 5 nullable-only example remains unchanged. |
| `src/part3/chapter13/6-if-let.md:7,27,38` (§13.6) | Ownerless `Some`/`Ok` patterns and PascalCase syntax example. Add complete local owner context and qualify cases; revise PascalCase/tag identity prose. Lines 46 (ordinary nil binding) and 56 (`obj` structure) are preservation controls. |
| `src/part3/chapter13/8-putting-together.md:7` (§13.8) | Local Option declaration only. Preserve it as declaration-only or add a qualified local consumer; do not count it as a use migration. |
| `src/part3/chapter14/3-library-patterns.md:11,55,68,84,100` (Ch 14 §3) | Existing selected-value and callback examples plus intentional plain `obj` API-response matching. Keep existing structural cases structural. Required paired lesson addition: complete validation/reconstruction from foreign plain data into local `Label`/`Envelope`, show that JSON/enumerable copy loses membership, and constructor restores it. |
| `src/part3/chapter15/1-object-destructuring.md:67` (prose) | Says `(Some v)` works as constructor and match pattern without owner context. Update analogy to say constructor resolution uses its local owner. |
| `src/part3/chapter17/0-opening.md:17,19` (prose) and `4-error-handling.md:47` (Ch 17 §4) | Dialogue claims rejected promises are automatically wrapped in `Err`; code uses ownerless `Ok`/`Err`. Align prose with an explicit local Result family in the runnable example; do not imply an ambient runtime. |
| `src/part4/chapter18/6-obj-vs-type.md:25,33` (Ch 18 §6) | Local `HttpResult` declaration and separate ownerless flat-case match. Make consumer self-contained with qualified cases or label as excerpt, and preserve the structural-vs-nominal contrast with a plain object/fallback. |
| `src/part4/chapter20/6-functional-alternative.md:22` (Ch 20 §6) | One complete local `Shape` producer/consumer; flat `Circle`/`Rect` calls and patterns. Qualify all uses, retain `_` for arbitrary `:any`, and avoid claiming plain tag identity. |
| `src/part5/chapter25/2-json.md:13` (Ch 25 §2) | Result-producing parser lacks local Result family and uses flat cases. Add local family/qualifiers. Revise prose at line 64: JSON round-trip does not preserve nominal membership; validate and reconstruct with the constructor. |
| `src/part6/chapter27/5-fetch.md:31` (Ch 27 §5) | `safe-fetch` has ownerless Result constructors. Add explicit local family and qualified uses; do not imply a prelude. |
| `src/part6/chapter29/6-markdown-testing.md:27,47,53` (Ch 29 §6) | CLI-selected nested blocks inside two four-backtick Markdown examples. Line 27 is an illustration/parser false positive. Lines 47/53 are `continue` snippets declaring and consuming `Color`; qualify the `Red`/`Green`/`Blue` cases while preserving the extractor's continuation template and documenting the nested-fence limitation. Retain the unrelated bind/output extractor example. |
| `src/part8/chapter36/2-the-ir.md:5` and `3-parser.md:7,31,54,70` (Ch 36 §§2–3) | `Block` declaration is separate from parser examples. Parser emits flat `Empty` at 31 and flat `Heading`/`CodeBlock` at 54/70 (actual code at 42/56/78). Make §2–4 one clearly owned `document.lykn` unit (including renderer below); qualify local values and use `Block:Empty` as a value. State module/file assumptions explicitly. |
| `src/part8/chapter36/1-the-project.md:23` (Ch 36 §1) | Project map splits parser and renderer into separate files while the local S11 owner cannot cross that module boundary. Update the project map/lesson framing to make the shared `document.lykn` owner unit explicit, and keep CLI separate. |
| `src/part8/chapter36/4-renderer.md:7` (Ch 36 §4) | Renderer has flat `Heading`, `Paragraph`, `CodeBlock`, `ListBlock`, `Blockquote`, `Empty` patterns at 22,24,26,29,35,37. It has an explicit `_` fallback on `:any`; keep that open-input control, migrate all local cases, and make its shared owner with parser clear. |
| `src/part8/chapter36/5-cli.md:3` and `7-together.md:16` (§§5,7) | CLI source uses ownerless `Ok`/`Err` construction and patterns; declare a separate CLI-local Result family and qualify it. Align the §7 project summary. Keep the CLI unit distinct from `Block` and do not export ADT values. |
| `src/part8/chapter36/6-testing.md:13` (Ch 36 §6) | JavaScript tests import separate `parser.js` and `renderer.js` and assert the public `.tag` field. Pair this contract with the shared-owner/source-unit decision; tests should observe the documented ordinary rendering/API behavior without claiming `.tag` alone proves nominal identity. |
| `src/part8/chapter37/2-data-model.md:5` (Ch 37 §2) | Declaration-only `ShortUrl.Entry`; project map puts storage and routes in separate modules. Keep owner assignment explicit. |
| `src/part8/chapter37/3-storage.md:5` (Ch 37 §3) | Storage consumers construct/match `Entry` at source lines 12, 24, 32, 42–43. Put the complete local family in `storage.lykn`, qualify cases, and preserve explicit conversion to plain KV records. Verify the real Deno KV boundary and field names; reconstructed values become nominal only when passed through the owner constructor. |
| `src/part8/chapter37/5-routes.md:7,25,45` (Ch 37 §5) | Routes construct/match `Entry` at lines 35,55 across the intended storage boundary. S11 local ownership does not prove imported nominal identity. Keep `ShortUrl` private to storage and make route/KV seams structural records with explicit producer/consumer checks, or route a precise import ABI to S12/Arc06. Preserve HTTP/persistence field spellings. |

## Prose and classification corrections beyond fence migrations

- `src/part7/chapter33/4-three-phases.md` says built-in Option/Result metadata is registered; update to explicit local families and the separate future optional library boundary.
- `src/part7/chapter33/6-parallel-compiler.md` needs the qualified-owner explanation scoped to native local-family analysis; preserve its explicit no-JS/browser diagnostics parity claim.
- `src/part7/chapter35/3-heritage.md` presents Option/Result as influence; clarify that this is design influence, not an implemented Lykn prelude.
- `src/part2/chapter10/0-opening.md`, `9-closing.md`, and `src/part3/chapter17/0-opening.md` need wording consistent with explicit local Result ownership; keep narrative prose that does not imply built-ins.
- `src/part7/chapter33/2-classifier.md`'s `(type Option ...)` is classifier/IR documentation, not a Source ADT consumer. Preserve it as implementation text, but avoid implying an ambient package.
- Other hits for `None`, `Some`, `result`, or `match` in the old token search are ordinary prose, host APIs, or structural patterns. In particular, retain `src/part2/chapter10/5-structural.md` and Ch 14 §3 plain-object examples as structural controls; do not qualify their object keys or infer owners from tag strings.

## Unrelated breakage and bounded claims

- `tools/book-audit/fences.lykn` is a tracked standalone contributor-tool draft, marked unverified. Its actual baseline `lykn check` and native compile fail on receiver syntax at lines 54, 59, 66, and 84. This is not reader-facing S11 migration scope; leave it for a separate repair with a real baseline.
- The selected `lisp` fence count does not establish that 483 examples are complete, runnable programs or migration candidates. Preserve `skip`, expected-diagnostic, structural, excerpt and parser-false-positive populations separately.
- The 0.6.0 full Book gate is expected to expose stale examples and compiler/tooling defects. Route those findings to the language project as required; do not edit around unrelated breakage while migrating these owner sites.
- The census does not claim the Book's full HTML/EPUB, human review, or final release acceptance. No Book-wide gate was run.

## Reproduction evidence paths

- Helper: `/Users/oubiwann/lab/lykn/lang/.worktrees/planning/project03-language-evolution/arc04-qualified-adts/slice11-local-qualified-nominal-activation/artifacts/book-fence-census.lykn`
- Output: `/private/tmp/lykn-s11-migration/book-census-run/denominator.txt`
- CLI extraction behavior: `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/crates/lykn-cli/src/doctest.rs`, `parse_fence_line` and `extract_blocks_with_fences`.
- Earlier owner-boundary decisions and witness evidence: `.../slice11-local-qualified-nominal-activation/artifacts/book-boundary-disposition.md`.
