---
slice: slice02-python-free-book-build
status: close-duty-pending
version: "1.4"
---

# S02 — Python-free normal book build

Final2026-12-12: **accepted9/9 at98827ddad346d66ee78e2d6f20dcf4e57cd719d4**,
one formal correction. Independent Make15/fmt/clippy and real normal HTML/EPUB0
plus actual output/ZIP inspection complete; initial9636/DNS/0byte and all failed
attempts remain recorded. No Python or source08/reader chapter change. Close,
CDC verification and retrospective are complete; next is S01 preserved correction.

Current2026-12-12: initial native candidate9636d8262c755ee0c277ea498a00594565c37fba
is preserved with all13 scoped paths/trailers and unchanged chapter18. Independent
Make fmt/clippy/14-tests and absolute-chapter negative pass; four rows done/five
open in cdc-verification.md. Normal build actually invoked native preprocessor
then failed existing CC-badge DNS, leaving0byte EPUB/no HTML. Correction01 repairs
buffered output flush-error propagation and qualifies actual tested toolchain.
Root will run the exact normal build with authorized environment escalation
after corrected immutable source review; no badge/source/grant/builder workaround.

## Outcome, authority and baseline

Replace both original Python programs with a book-local Rust preprocessor and
native Rust regression tests, wired through Make and normal mdBook HTML/EPUB.
This is the real prerequisite introduced after S01's chapter draft; stable S01
number/history stays intact. S02 is accepted before S01 resumes correction and
rendered teaching acceptance.

Operator direction: “we need to port those Python scripts to either Bash, Make
targets, or testing features in our Rust binary”. Exact subsequent architecture
answer: “Book-local Rust tool and Make targets”. This explicitly authorizes
this narrow product port, including Make/book.toml/static workflow wiring and
output ignore; it is not permission to execute Python, add a language-core
feature, change all-other-helper Lykn policy, trigger publication, or expand
the book reader's plugin implementation. Models remain CC Luna6/high and CDC/
reviewer Sol6.1/high, OpenAI, no fallback. Whole Arc05 Autonomous endpoint stays.

Source home `/Users/oubiwann/lab/lykn/.worktrees/book-cli-plugins`, dedicated
`codex/book-cli-plugins`, clean `18f0880bda4ef992fce3032aacc048aa1dfb2b5e`.
Only existing CLIpage+228 is preserved there; do not edit that chapter in S02.
Original scripts are still the f55da bytes, SHA256 preprocessor
d89b7656dde17049ba4fc512281b17d8a7188389fb428d3062db20fff9ace520 and test
7877fe5df31b3147639c050eef1094eb55b5435b274e843ac66a44d087a40be2.
They are read-only migration specifications until retired, never executable
parity oracles. Git history preserves them after removal; no copies/wrappers.
Accepted local language08 and binarya88fce remain frozen and unchanged.

## Binding design and implementation recipe

1. Add anchored `/target` to book .gitignore before generation. New private
   Cargo package `tools/epub-image-paths/`, package/binary name
   `mdbook-epub-image-paths`, edition2024, `publish=false`. Conventional
   `src/lib.rs`, thin `src/main.rs`, `tests/protocol.rs`, Cargo-generated tracked
   lock. No new license/ownership declaration; root license remains untouched.
   Direct dependencies only serde_json1.0.150 (arbitrary_precision and
   preserve_order), regex1.13.2 and clap4.6.1/derive, all inspected available
   sources. Exact private-application requirements are acceptable for this
   migration; lock generation is native Cargo, never handwritten. No async,
   unsafe, build.rs, mdbook typed-model crate, new JS/Python or test framework.
2. Keep behavior in library: a fallible CoverPolicy constructor compiles the
   three existing image regexes once; borrowed `&str` chapter/content inputs,
   owned String result. `preprocess(payload: serde_json::Value) -> Result<Value,
   Error>` validates payload and mutates only selected Chapter.content strings.
   Named Error variants for JSON/shape/regex/I/O with Display+Error; propagate
   expected input/I/O errors, no panic/unwrap on external data. Public testable
   items get brief contract/error docs. This is an application library, not a
   new public language API. serde_json Value is intentional: a typed mdBook
   model would discard unknown fields and not preserve legacy sections shape.
3. Preserve the three exact matching scopes from original source:
   Markdown inline image; reference definition (including titles/trailing
   whitespace); lowercase HTML img src (single/double quote). Only captured path
   changes; all other matched/unmatched text stays byte-identical. Do not
   generalize Markdown parsing, rewrite all images to root paths, alter code
   fences or repair broader regex behavior. Copying the regex strings as data
   is permitted; no Python code is copied/executed.
4. Keep local-reference exclusions exactly: empty, http://, https://, //,
   mailto:, tel:, #, data:, file:, leading /. Use explicit POSIX lexical path
   behavior, not filesystem canonicalization or host-Windows semantics. Join
   chapter parent and ref, collapse empty/. and reducible .. components, retain
   leading .., then original backslash-to-slash normalization for deciding
   whether the result is exactly images/cover-large.png. Only that target gets
   the basename cover.png. Build replacement from original ref's POSIX parts
   (collapse empty/. as PurePosixPath did, retain ..) with only last basename
   changed, so ../images/cover-large.png becomes ../images/cover.png. Non-target
   ref is returned unchanged, not normalized. Do not URL-decode or strip query/
   fragment syntax. Review representative normalization witnesses below.
5. Validate outer array length exactly2 and book object. Context is retained
   only as ignored input, not output; original protocol returns book only.
   Select root items when that key exists, otherwise sections, otherwise no
   sections; if both exist, items wins as in original. Selected section list
   must be array. Skip nonobject entries, entries without Chapter, and null
   Chapter unchanged. Chapter must otherwise be object. Missing/null/empty
   path/content skip rewriting but still traverse sub_items. Non-null malformed
   path/content/sub_items types return named shape error (honest failure instead
   of the original Python traceback). Traverse arrays of nested sub_items;
   absent/null sub_items is empty. Preserve all unknown values, metadata,
   separators, order and non-chapter objects. No schema-based reserialization
   that loses fields/numeric values. No output JSON on parse/shape failure.
6. Thin main implements exactly no-args preprocess, or supports RENDERER:
   case-sensitive epub => exit0, other renderer =>1. Diagnostics to stderr only,
   stdout empty on supports/usage failures. Use clap derive/try_parse and typed
   optional Supports subcommand, with generated help/version flags/subcommands
   disabled to preserve this machine protocol. Enforce exact original argv
   arity as well: one argv0 for preprocess, three args including argv0 for
   Supports. Passing args_os into clap is transport; do not hand-parse flags.
   Arity check rejects bare -- or separator-added forms which clap might
   otherwise silently accept. Unknown/extra/missing argv =>1 with a named
   diagnostic, not clap's default2 or successful help. No-args reads JSON,
   transforms and serializes fully to a buffer before writing stdout. Return
   ExitCode; parsing/shape/serialization failure produces no JSON stdout.
   I/O failure propagates and can have partial bytes after write starts; do not
   claim transactional stdout. Broken pipe is failure here (the rendering
   consumer failed), preserving pipeline truth rather than claiming success.
7. Update same preprocessor key/renderers in book.toml to
   `cargo run --quiet --locked --manifest-path tools/epub-image-paths/Cargo.toml --target-dir target/book-tools --`.
   Bare `mdbook build -d book` must work from root without a manually installed
   helper or prebuild. Cargo builds the locked local executable as needed;
   Cargo diagnostics go to stderr. Do not disable preprocessor or build only
   HTML. Existing Make `test-build` runs native fmt check, clippy all-targets
   with -D warnings, and cargo test --locked using same manifest/target dir.
   Add Make variables/phony declarations as useful, keep other targets intact.
8. Replace setup-python in .github/workflows/publish.yml with only necessary
   Rust component readiness (rustfmt/clippy) and existing native Make/build
   commands. Preserve triggers, permissions, artifacts and publication/deploy
   steps exactly. Static edits only: no push/workflow_dispatch/CI trigger.
   Add a small maintainer note in tools/epub-image-paths/README.md or existing
   root README explaining native dependencies, Make/direct mdBook commands,
   protocol, policy and tests; do not add implementation details to reader flow.
9. First validate native tests/new route, then retire both original .py files
   and obsolete active Python/setup-python references. No permanent dual route
   or copied oracle. Run final complete native gates and normal HTML/EPUB build
   after removal; inspect actual output and changed file scope. No PDF/Calibre
   redesign, general toolchain update, font rewrite or language-core change.

## Discriminating original oracles and added protocol coverage

Preserve all eight original named behavior cases with explicit independent
expected values, not comparisons to another call of the same implementation:

| Original case | Setup/action and exact oracle |
|---|---|
| Ebook small cover | Read actual book src/README.md; output has `[cover-large]: images/cover.png`, no images/cover-large.png, original source still has large target. |
| Nested image relative path | chapter part1/chapter2/README.md + `![Chapter](../../images/ch2.png)` remains identical. |
| Inline and HTML cover | Root `![Cover](images/cover-large.png)` => images/cover.png; `<img src="images/cover-large.png">` likewise. Both forms exercise same policy. |
| External and fragment | HTTPS cover URL and `[section]: #cover` remain identical. Add other excluded schemes/absolute refs as a focused table. |
| Nested cover | preface/README.md + `[cover]: ../images/cover-large.png` => `[cover]: ../images/cover.png`; never images/cover.png root rewrite. |
| Supports renderer | Real executable supports epub exits0 and html exits1; stdout empty and stderr diagnostic for both. Other/case-mismatched renderer remains unsupported. |
| Both JSON shapes | Real executable stdin fixture for items and sections; output root book only, root cover becomes small, nested chapter image stays relative. Include unknown metadata/nonchapter entries and ensure structural equality except intended content. Check items precedence when both keys present. |
| Attribution is a link | Read actual src/redirects/mdbook.html; no http-equiv and link remains https://github.com/rust-lang/mdbook/. This checks actual source, not a manufactured replacement. |

Additional focused cases: titles/single/double quotes preserved; non-cover local
images unchanged; root `./images//cover-large.png` normalizes replacement to
images/cover.png, nested `../images/./cover-large.png` to ../images/cover.png;
misleading ../ elsewhere that resolves to another path is unchanged. Preserve
original backslash corner only if encountered in scope: root images\\cover-large.png
normalizes target check but original POSIX basename means result cover.png.
Do not add a new general cross-platform path API.

Process protocol tests through actual CARGO_BIN_EXE binary cover invalid JSON,
outer wrong type/length, nonobject book, malformed selected arrays/chapter
fields, missing/extra/unknown args and bare --. All return1, stderr contains
epub-image-paths context, stdout empty for parsing/shape/usage failures. Valid
input returns exactly one parseable book JSON value and no context wrapper.
Use std::process tests and Rust fixtures; no subprocess Python or jq assertions.

## Gates, artifacts and ownership

CC exclusively owns book source/index request and generated output during
assignment; root performs exact scoped Git-metadata transport; CDC exclusively
owns planning. All checks serialize against stable book inputs. Baseline no
target/book output exists; add /target ignore first and preserve unknown-owner
outputs if encountered. Build only named targets. Existing fonts/renderers must
be checked early; missing inputs are blockers, not permission to disable output.
Observed host mdbook0.5.3, rustc/cargo1.100.1, mdbook-mermaid/epub installed.

Required final gates: `make test-build` (fmt/clippy/native tests), normal
`mdbook build -d book`, actual EPUB archive and HTML root-cover/path inspection,
CLI-page content/navigation presence, git diff --check and final active-route
Python removal scan. State warnings/actual denominators. Existing whole-book
Lykn429/0/19 at unchanged chapter18 may be retained as S01 evidence here;
S01's later corrected final candidate still needs its full required gate.
No native source full make-check or remote-platform CI is required for this
book-local crate; do not silently change language baseline08.

Artifacts default this slice's artifacts/. `artifacts/execution.md` holds
pre-edit reading extents/readback, actual commands/results, eight-case mapping,
new process coverage and proposed row walk/scope diff. Additional raw build log
only if needed for warnings/failure/reproduction. No per-command export quota.
All other new helper/evidence logic remains Lykn only. No Python execution,
edited/copied Python, old-run parity, Node/Ruby/awk logic or builder bypass.

## CDC author readiness and applied guides

CDC inspected original full190/86-line programs, Make/book.toml/workflow, actual
source asset/attribution paths and existing language test --docs boundary.
Official mdBook preprocessor protocol re-opened; installed mdbook0.5.3 verified.
Rust skill/full11 loaded first before Rust implementation inspection; initial
long output truncation recovered in contiguous chunks before this assignment.
Focused actual guides: PS01–03/21/25/29; EH01/04/08; CLI05/06/10/27/55;
Cargo05–07; core01 intro/ID02/04/05. CLI09 common-pitfalls is referenced by
wayfinder but absent on installed disk; actual CLI02 provides complete applicable
clap rule and no unavailable rule ID is treated as read. No replacement skill
or local shim invented. Source dependency manifests confirm inspected versions.

Author timing qualification: final CLI06/CLI10/core-ID05 section tails and a
Rust-skill workflow tail were recovered after issue, before independent source
review, rather than all being fully delivered before the readiness claim.
These complete the already applied optional/typed subcommand and named-constant
guidance; no new contract or behavior decision resulted. Preserve this timing
gap, not retrospective full pre-issue coverage. Full Rust11 and the program/
protocol/design inputs were loaded before assignment as recorded above.

Applied: PS02+AP66 => isolated book tool/testable library and no language-core
catch-all; EH01/AP09/AP54 => typed fallible external inputs; CLI05/27/55 =>
clap-derived fixed protocol, JSON-only stdout and ExitCode with exact old exits;
PS25/Cargo05–07 => generated locked private app; PS29 => real fmt/clippy/test.
No concurrency/resource supervisor applies to a finite synchronous stdin
transform. Atomic buffer-before-write gives no JSON on validation failure,
not rollback after OS writes. CLI56 clean broken-pipe recommendation is
contextually overridden for this mdBook machine protocol so broken rendering
is failure. Original exact help/exit behavior governs over generic human-CLI
help defaults. File/symbol recipe and negative cases resolve these interactions.

## Assignment history and exit

Current assignment cc-prompt-iteration01.md accepted/complete. Initial cc-prompt.md remains
preserved and returned; no CC port predates its assignment. Five correction
passes maximum for this separate slice; S01's0/5 history retained separately.

| Date | Prompt | Predecessor | Reason | Status |
|---|---|---|---|---|
| 2026-12-12 | cc-prompt.md | none | Explicit book-local Rust/Make replacement prerequisite | Returned at9636; native14 independently pass, normal render DNS blocked, flush finding |
| 2026-12-12 | cc-prompt-iteration01.md | cc-prompt.md | R01 fallible flush + focused red/green test; actual toolchain README qualification | Accepted988 after native15/actual normal formats; formal correction1/5 |

Exit: all nine rows independently accepted, explicit source commit paths/
trailers and honest evidence, canonical close+CDC retrospective, no Python
route, normal formats render. Then resume S01 via preserved numbered correction;
do not declare Arc05 closed or freeze future plugin design at S02 close.

## Version history

- v1.0 —2026-12-12: explicit book-local Rust/Make port, complete contract and
  initial assignment under unchanged selected models; no Python execution.
- v1.1 —2026-12-12: native immutable-source wc confirms original preprocessor
  190lines, correcting the readiness record's188 transcription. Full program
  was loaded through its end before design; hash/spec/assignment unchanged.
- v1.2 —2026-12-12: retain author section-tail recovery chronology accurately;
  no contract/code/assignment change or retroactive pre-issue coverage claim.
- v1.3 —2026-12-12: preserve native9636 and independent four/five review;
  issue correction01 for output completion error, retain normal build DNS
  failure and exact permitted escalation route. No scope/gate weakening.
- v1.4 —2026-12-12: accepted988 native15 and actual normal build/format boundary,
 9rows complete with retrospective; S01/final arc independent gate remain open.
