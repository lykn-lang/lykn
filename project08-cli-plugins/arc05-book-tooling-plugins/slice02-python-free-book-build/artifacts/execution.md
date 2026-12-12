# CC execution record — Arc05/S02

Date: 2026-12-12  
Assignment: `cc-prompt.md`, initial S02 issue, planning baseline `6bf483a22ff7802908be8d2b1c93554edb8c1389`  
Book source: `/Users/oubiwann/lab/lykn/.worktrees/book-cli-plugins`, branch `codex/book-cli-plugins`, clean baseline `18f0880bda4ef992fce3032aacc048aa1dfb2b5e`  
Frozen Lykn input: `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, clean `release/0.6.x` at `08a20a1aa6da782d01c17244377a4d8a60f3e698`, binary SHA-256 `a88fce5ae40c064a2789195ee2895232c8f6540ec992ec92f83bc83b2738dd0d`, version `0.6.0`.

Requested CC configuration is OpenAI `gpt-6-luna/high`, no fallback. This context has no backend attestation; none is inferred. This record is CC evidence, not independent acceptance. S01 is a separate child with its unchanged `0/5` correction count and preserved initial prompt, findings and chapter source.

## Pre-edit intake and chronology

The intake and contract readback in this section were completed before inspecting any Rust implementation source or editing source files. The full S02 prompt, slice plan and ledger were read at issue. Bounded full reads recover the whole source files; references below record actual extents rather than only headings.

| Required material | Extent loaded before source authoring |
|---|---|
| Issued S02 `cc-prompt.md`, sibling `slice-plan.md`, `ledger.md` | Full. The resolved nine-step recipe and original eight behavior oracles govern implementation. |
| Parent Arc05 plan | All sections: authority/current preflight, slice breakdown, edition coordination, Python history/current resolution, verification/closure and version history. |
| Project08 plan | Current authorization/status and port authority; requirements; design agenda; arc roadmap; book requirements; relationships/workflow context and latest v1.21 version-history authority. |
| Book `AGENTS.md`; planning `AGENTS.md`; Project08 `AGENTS.md` | Full. Current S02 instruction supersedes older planning prose; book remains content home and CDC owns planning. |
| Rust guidelines | Installed `rust-guidelines/SKILL.md` full; `guides/11-anti-patterns.md` full, 1–2188, before any Rust implementation inspection. Then exact required sections: `12-project-structure.md` PS01–03, PS21, PS25, PS29; `03-error-handling.md` EH01/04/08; `01-core-idioms.md` introduction and ID02/04/05; CLI guide README wayfinder; CLI02 argument parsing IDs05/06/10; CLI04 output ID27; CLI03 errors ID55; Cargo README and Cargo01 IDs CG-B-05/06/07. |
| Original preprocessor and its regression file | Both files read fully, as migration specifications only: 190 and 86 lines respectively. Neither was executed, copied or modified. Their live SHA-256 values match the recorded values: `d89b7656dde17049ba4fc512281b17d8a7188389fb428d3062db20fff9ace520` and `7877fe5df31b3147639c050eef1094eb55b5435b274e843ac66a44d087a40be2`. |
| Existing build configuration and source assets | Full `Makefile` (109 lines), `book.toml` (74), `.github/workflows/publish.yml` (123), `.gitignore` (7), `src/README.md` (6), `src/redirects/mdbook.html` (3), and root `README.md` (22). |
| Workflow/review context | S01 initial prompt, CC execution record and CDC18 verification full; preserved facts/findings only. Collaboration framework, Autonomous mode, prompt-authoring07/readiness, PM README/02 canonical/03 iteration and work-verification01/02/03/05/testing03 were read earlier in this same continuing Arc05 context; PM04 slice-close and PM05 arc-close were read full for this S02 intake. No prior review is represented as S02 acceptance. |
| Live baselines and prerequisites | Book/planning/frozen-language branch, head and status; `lykn --version`; rustc/cargo/mdbook and renderer versions; hashes above; exact cached crate manifest paths; configured EPUB font files and host font resolution were inspected. |

No intake truncation remains unresolved. Rust-source reading begins only after this pre-edit record. The `fc-match` calls returned Noto Serif and Noto Sans but emitted Fontconfig warnings because common cache directories are not writable in this environment; all eight book-configured EPUB font files are present. No renderer/build gate has yet been run.

## Pre-edit contract readback

The Operator's exact architecture answer, “Book-local Rust tool and Make targets,” authorizes a narrowly bounded Rust application, native regression tests, and Make/book.toml/static publishing-workflow/ignore wiring. The two old Python programs are read-only behavior specifications; Python execution, parity runs, Python copies or edits, language-core/API changes, publication effects, remote workflow execution, and broad relaxation of the Lykn helper-language rule remain excluded. Only this product port and its tests are Rust/Make; other new helper, evidence and validation logic remains Lykn. Root owns Git metadata transport; CDC owns plans, ledgers and acceptance; CC may write this execution artifact and allowlisted book files only.

The tool is a private edition-2024 Cargo application (`publish = false`) with a testable library and thin binary. Its policy is deliberately cover-only: preserve the three original Markdown inline-image, reference-definition and lowercase HTML `img src` matching scopes, alter only a cover link resolving to `images/cover-large.png` relative to that chapter, and retain the original POSIX component behavior. Excluded schemes, root paths, unrelated images, chapter-relative links, query/fragment-bearing references and non-target bytes stay unchanged. There is no generic Markdown rewrite or filesystem canonicalization.

The protocol accepts exactly mdBook's two-element `[context, book]` input and emits the `book` value alone. It selects `items` whenever that key exists, otherwise legacy `sections`; recursively processes nested `sub_items`; retains unknown keys, numeric values, section order and non-chapter entries; skips absent/null paths or content but rejects malformed selected shapes. It fully buffers transformed JSON before starting stdout, so parse/shape failures emit no partial JSON; OS write failures propagate, without claiming rollback after output begins. The clap-derived parser retains the original no-argument transform and exactly two-argument `supports <renderer>` form, supports only lowercase `epub`, reports diagnostics on stderr, and returns status 1 with empty stdout for unexpected or malformed invocations. Exact arity also rejects a bare separator form; generated help/version flags must not change this machine protocol. Broken output is a failure because mdBook is the consumer.

Native tests must independently encode every one of the eight named original behavior cases, with structural JSON expectations and protocol/subprocess negatives. Actual source cover and attribution fixtures must be read from the book; expectations cannot be generated by calling the implementation under test. Path witnesses include root and nested cover substitution, untouched nested images, titles/quotes, nonlocal exclusions and misleading non-cover paths.

The normal mdBook EPUB preprocessor and `make test-build` will use the same locked local tool under ignored `target/book-tools`; `make test-build` runs fmt check, Clippy all targets with warnings denied, and `cargo test --locked`. Bare normal `mdbook build -d book` must invoke it without manual prebuild, and final HTML/EPUB builds occur after the legacy files/hooks are retired. Static workflow changes remove Python setup while preserving triggers, permissions and publishing/deploy steps; no workflow is triggered. The two Python files are deleted only after the native route is validated. Independent CDC reproduction and close remain required; CC evidence and this record do not accept or close the slice.

## Baseline and scope checkpoint

Initial book state was clean on `codex/book-cli-plugins` at `18f0880bda4ef992fce3032aacc048aa1dfb2b5e`; no `target/` output existed. Planning was clean on `planning` at `6bf483a22ff7802908be8d2b1c93554edb8c1389`. Frozen Lykn was clean08 and is read-only; no rebuild is authorized or needed.

Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, `mdbook v0.5.3`, `mdbook-epub 0.5.2`, `mdbook-mermaid 0.17.1`. Exact requested crate source manifests are cached locally: serde_json 1.0.150, regex 1.13.2, clap 4.6.1 and clap_derive 4.6.1. Configured EPUB font files exist in `theme/fonts/`; system font matching emitted only the cache-write warnings noted above. These are pre-edit observations, not build outcomes.

## CC implementation and checks to handoff

This is the execution state at the first S02 handback to CDC. It is a proposed
doer report; no row is independently accepted and no slice close is claimed.

The native application is in `tools/epub-image-paths/`: private edition-2024
manifest with the three approved direct dependencies, generated `Cargo.lock`,
pure transformation/protocol library, thin clap-derived binary, 14 native
integration tests and maintainer README. The active book preprocessor command
in `book.toml` uses locked Cargo with `target/book-tools`; Make `test-build`
uses that same manifest/output directory for formatter, Clippy and tests. The
workflow's Python setup step is replaced by rustfmt/Clippy component readiness.
The two exact old Python files have been removed after the native suite passed.
No other source helper language or builder path was introduced.

### Preserved attempts and results

| Command/attempt | Exit and population | Notes |
|---|---|---|
| Initial `cargo fmt --manifest-path tools/epub-image-paths/Cargo.toml --check` | **1** | Formatter reported only ordinary formatting differences. Then native `cargo fmt` formatted the crate; the initial failure is retained here. |
| Initial `cargo test --offline --locked --manifest-path tools/epub-image-paths/Cargo.toml --target-dir target/book-tools` | **101**, 13/14 integration tests passed | One path witness accidentally supplied two literal backslashes instead of the intended one; compiler also reported one unused `mut`. Both source issues were corrected. |
| Retest `cargo fmt --manifest-path … --check && cargo test --offline --locked --manifest-path … --target-dir target/book-tools` | **0**, 14/14 integration tests; unit/doc tests 0/0 | Confirms the corrected path witness and current native process suite before retirement. |
| First `make test-build` | **2** at Clippy | `clippy::collapsible_if` became an error under required `-D warnings`; replaced nested condition with the edition-2024 let-chain. |
| Corrected `make test-build` before legacy retirement | **0**, 14/14 integration tests; unit/doc tests 0/0 | Formatter and all-target Clippy passed with warnings denied, then tests passed. |
| Final `make test-build` after removing both Python files | **0**, 14/14 integration tests; unit/doc tests 0/0 | Required native gates after retirement pass. Cargo uses the tracked lock and `target/book-tools`. |
| Normal `mdbook build -d book` after retirement | **101**, render failed | The actual native preprocessor ran. `mdbook-epub` then could not download the existing Creative Commons badge at `https://i.creativecommons.org/l/by-sa/4.0/88x31.png` (DNS lookup failed) and failed to open the absent `book/epub/9153b4c90b399e71.png`. No workaround, source-badge edit, alternate renderer configuration, or HTML-only build was attempted. |

After the failed normal build, `book/epub/Lykn.epub` exists as a zero-byte
partial output; no `book/html` files were produced. Both are generated outputs
from the owned build attempt, not source. Consequently the actual rendered
HTML/EPUB cover paths, EPUB archive assets/fonts, chapter navigation, and CLI
chapter rendering remain unverified. Font files and mdBook plugins were
present before the build; `fc-match` had emitted Fontconfig cache-write
warnings as recorded above. The network/DNS blocker is sent to CDC/root with
the exact command and terminal output; normal render acceptance remains open.

### Eight original oracle mapping and added coverage

| Original behavior | Native test / independent expected source |
|---|---|
| EPUB cover uses the existing small image | `ebook_small_cover_uses_the_actual_book_source`; reads actual `src/README.md`, checks rewritten output and unchanged source. |
| Nested chapter image remains chapter-relative | `nested_image_paths_still_resolve`; exact string oracle. |
| Inline Markdown and HTML cover rewrite | `cover_substitution_covers_inline_and_html_images`; exact literals. |
| External links and fragment remain unchanged | `external_images_and_fragments_stay_unchanged`; exact source retained across HTTP(S), `//`, mailto, tel, data, file, absolute path and fragment references. |
| Nested cover keeps relative parent path | `nested_cover_keeps_its_relative_path`; exact `../images/cover.png`. |
| Supports distinguishes EPUB from HTML | `only_epub_renderer_is_supported_by_the_process`; executes real `CARGO_BIN_EXE`, verifies exit, stdout and stderr. |
| Current/legacy JSON and nested chapters | `preprocessor_preserves_current_and_legacy_shapes_and_returns_only_book`; actual process, `items` precedence, legacy `sections`, structural JSON equality, unknown fields/large numbers/nonchapter values and book-only output. |
| mdBook attribution is a link | `attribution_remains_a_link_in_the_actual_redirect_source`; reads actual `src/redirects/mdbook.html`. |

Additional tests cover title and quote preservation, unrelated paths, POSIX
normalization and misleading parent traversal, backslash target semantics,
missing/null-content recursion, malformed JSON/selected shapes, exact usage
arity including separator/help/version forms, stderr/stdout isolation, and
read/write error propagation. Expected outputs are explicit or independently
constructed fixtures, never produced by running the retired Python code or by
using the transform itself to generate the oracle.

### Proposed row walk

| Row | CC proposed status | Evidence and remaining independent work |
|---|---|---|
| S02-01 | Attested | Private local crate, approved dependencies, generated lock and book-only scope authored; frozen language not edited or rebuilt. CDC reviews manifest/tree/diff. |
| S02-02 | Attested | Explicit cover-only policy and path cases pass in the 14-test suite. CDC reviews original-scope parity, including POSIX root/path edge semantics. |
| S02-03 | Attested | Process fixtures cover current/legacy/both-key precedence, nesting, unknown fields and large numbers. CDC reviews structural expectations and malformed-shape rules. |
| S02-04 | Attested | Actual binary tests verify supports exits/streams, strict usage and malformed input/shape exit 1 with empty stdout; stream errors propagate. CDC independently exercises protocol. |
| S02-05 | Attested | All eight named original cases map explicitly above, including actual book cover and attribution source reads. No Python was invoked. |
| S02-06 | Attested for native gates and preprocessor invocation; whole normal build blocked | Final post-removal `make test-build` passes. Normal mdBook invokes the native preprocessor but does not complete because of external badge DNS. CDC/root must decide/obtain exact environment disposition for the existing external asset and reproduce the normal build. |
| S02-07 | Blocked | Normal build created no HTML and only a zero-byte EPUB after renderer failure; no archive/link/navigation inspection could be completed. |
| S02-08 | Attested for source edits, route removal scan pending | Both exact Python programs were deleted and the workflow setup step is replaced. CDC must verify no active Python route remains, confirm static workflow preserves triggers/effects, and review deletions. |
| S02-09 | Open | This is the initial CC execution record; CDC must independently reproduce, create canonical row dispositions/close/retrospective if warranted, then separately issue S01 correction. |

### Current source paths and generated outputs

Known book source modifications relative to S02 baseline:

- `.gitignore`
- `.github/workflows/publish.yml`
- `Makefile`
- `README.md`
- `book.toml`
- `tools/epub-image-paths/Cargo.toml`
- `tools/epub-image-paths/Cargo.lock` (generated by Cargo)
- `tools/epub-image-paths/README.md`
- `tools/epub-image-paths/src/lib.rs`
- `tools/epub-image-paths/src/main.rs`
- `tools/epub-image-paths/tests/protocol.rs`
- deleted `scripts/mdbook-epub-image-paths.py`
- deleted `scripts/test_epub_preprocessor.py`

Planning artifact: this `artifacts/execution.md`. Build output belongs to this
lease: ignored `target/book-tools/` and partial `book/epub/Lykn.epub` (zero
bytes); no HTML output. I have not committed. Proposed commit message:
`Replace EPUB Python builder with native Rust tool`. Root owns exact scoped
`git commit --only` transport and trailers. At CDC's direction, CC now returns
the exclusive book source/build lease for independent review. S02 remains
open, particularly normal render and rendered-output acceptance; no S01
correction, Arc composition or closure is claimed.

## S02 correction01 — pre-edit intake/readback

Date: 2026-12-12. Correction prompt `cc-prompt-iteration01.md`; planning
baseline `7c49bd8d7160cf40dd0cc8595413e4268f4571e0`; clean book source baseline
`9636d8262c755ee0c277ea498a00594565c37fba` on `codex/book-cli-plugins`.
This entry was recorded before R01 source edits. The initial S02 record above,
including every failed attempt and the initial `9636` return state, is retained
unchanged.

Required correction reads completed before editing:

| Material | Extent |
|---|---|
| `cc-prompt-iteration01.md`, current S02 `slice-plan.md`, `ledger.md`, CDC `cdc-verification.md` | Full. Current review and row walk identify R01 buffered flush propagation and P01 toolchain qualification; no other correction is assigned. |
| Existing S02 `artifacts/execution.md` | Full, 142 lines. Initial source/build result, exact failed attempts, 14-test suite, and zero-byte EPUB/no-HTML failure retained. |
| Current `tools/epub-image-paths/src/lib.rs`, `src/main.rs`, `tests/protocol.rs`, tool README at `9636` | Full: 429, 66, 318, and 35 lines respectively, read in bounded outputs. Source is clean at the assigned baseline. |
| Initial `cc-prompt.md` | Reused the complete prompt read in the same continuing Arc05 context; relevant authority/policy, implementation steps 2/6, and proof/return contract apply unchanged. |
| Rust guidance | Reused the full Rust11 and exact EH01/08, CLI27/55, PS02/25/29 reads from the same active S02 context. The correction only adds explicit `Write::flush` error propagation and a focused regression control. |

Current generated-output state was observed before this correction: ignored
`target/book-tools` build output remains, and the previously reported
`book/epub/Lykn.epub` is zero bytes. No source change is present at intake.

### Correction01 contract readback

The only implementation change is to make `run_preprocessor` report a buffered
writer's deferred failure before it returns success: after the entire validated
book has been serialized to a buffer and `write_all` succeeds, call
`writer.flush()?`. Existing parse/shape/serialization failures must still occur
before any output write, and the existing truthful limitation remains: a
partial OS write cannot be rolled back. Add a focused writer test whose
`write` accepts all bytes and whose `flush` errors, using valid protocol JSON.
First run that assertion before the implementation change and retain its
failing result; then add the flush and rerun the exact assertion to green. Keep
the existing failing-writer/read-error controls. Qualify the tool README with
the actually validated Rust/Cargo `1.100.1` and Cargo/rustfmt/Clippy
prerequisites; state no invented minimum. Do not re-run mdBook here: unchanged
restricted DNS failure is already recorded, and root owns the exact normal
build attempt after review. Allowed book paths are only `src/lib.rs`,
`tests/protocol.rs`, and tool `README.md`, plus this execution artifact.

### Correction01 red/green and final gates

The test-only flush control was added first, before changing `run_preprocessor`.
It uses valid input `[{"context":true},{"items":[]}]`; its writer
accepts all output bytes and returns an I/O error only from `flush`.

| Command | Result | Evidence |
|---|---|---|
| Before implementation change: `cargo test --offline --locked --manifest-path tools/epub-image-paths/Cargo.toml --target-dir target/book-tools --test protocol deferred_writer_flush_errors_are_reported` | **101**, 0 passed/1 failed/14 filtered | Expected red: `writer.bytes` was nonempty, but `run_preprocessor` returned `Ok`, so the `Err(Error::Io(_))` assertion failed at `tests/protocol.rs:322`. This is the exact deferred-flush gap. |
| After adding `writer.flush()?`: same focused command | **0**, 1 passed/0 failed/14 filtered | Same valid input and test now returns `Error::Io` as required. |
| Full `make test-build` after correction | **0**; 15 integration tests passed, 0 failed; lib/main unit tests 0/0; doc tests 0/0 | `cargo fmt --check`, all-target Clippy with `-D warnings`, and locked Cargo tests all passed. |
| `git diff --check` | **0** | Clean. |

No normal mdBook command was run during correction01, as instructed. The initial
S02 ordinary-render failure and zero-byte partial EPUB/no-HTML state above
remain the only CC build observation; root owns the next normal build after
review. The tool README now states actual tested `rustc`/Cargo `1.100.1`,
Cargo plus `rustfmt`/Clippy prerequisites, and explicitly makes no lower
supported toolchain claim.

### Correction01 scope and proposed disposition

Exact book changes relative to clean `9636d8262c755ee0c277ea498a00594565c37fba`:

- `tools/epub-image-paths/src/lib.rs`: flush after successful complete write,
  propagating its error before returning success.
- `tools/epub-image-paths/tests/protocol.rs`: add one specific flush-failing
  writer/test; test writes valid JSON, confirms accepted output bytes, then
  expects the flush I/O error.
- `tools/epub-image-paths/README.md`: qualify tested Rust/Cargo version and
  explicit Cargo/rustfmt/Clippy prerequisites; no minimum invented.

No manifest/lock, Make, book configuration, static workflow, chapter, language
source, or deleted Python file changed. Existing eight-oracle/JSON/path behavior
and all initial `9636` attempt history remain unchanged.

| Row | Correction01 CC disposition | Remaining work |
|---|---|---|
| S02-01 | Retained as independently done from CDC `9636` review | None introduced by R01; correction diff stays within approved app. |
| S02-02 | Retained as independently done from CDC `9636` review | None introduced by R01; cover-path policy unchanged. |
| S02-03 | Retained as independently done from CDC `9636` review | None introduced by R01; JSON policy unchanged. |
| S02-04 | CC attests R01 repaired | Focused red/green and final 15-test Make gate above. CDC independently reviews the flush result and full protocol suite. |
| S02-05 | Retained as independently done from CDC `9636` review | None introduced by R01; eight named cases unchanged. |
| S02-06 | Open | Corrected native Make gate passed. Root must complete the normal mdBook build in its approved environment. |
| S02-07 | Open | Actual HTML/EPUB archive, cover paths, links, assets, fonts, chapter presence and navigation still require a successful normal build and inspection. |
| S02-08 | Open | Python retirement remains unchanged; normal build completion and CDC source/static-route review remain pending. |
| S02-09 | Open | CDC owns independent disposition, canonical close/retrospective and separate S01 correction assignment. |

Proposed local commit message: `Report buffered output errors from native book preprocessor`.
Root owns scoped Git transport with both required contiguous trailers. No
commit, source acceptance, or render success is claimed. The exclusive book
source/build lease is returned to CDC/root now; existing ignored `target`
output and the prior zero-byte `book/epub/Lykn.epub` are not altered.
