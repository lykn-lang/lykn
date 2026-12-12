# CC assignment — Arc05/S02 Python-free normal book build

Initial S02 assignment, 2026-12-12. Execute this port, return to CDC
`/root/cdc_arc05`. Preserve this issued prompt. This is not a S01 correction;
S01's chapter18f/history/findings and0/5 correction count remain unchanged.

## Exact authority and ownership

Operator directed porting the two Python scripts, then explicitly answered
“Book-local Rust tool and Make targets”. Approved product scope is exactly
the original preprocessor+eight regression cases, book-local Rust/native tests,
Make/book.toml/static CI/ignore and owned maintainer documentation. No existing
Python execution, frozen-original parity exception, new/edited/copied Python,
language-core API, new runtime research helpers or publication follows.

Requested OpenAI CC gpt-6-luna/high, CDC/reviewer gpt-6.1-sol/high, no fallback,
whole Arc05 Autonomous Mode. You resume the same approved CC role. Source lease
is exclusively yours after issue: `/Users/oubiwann/lab/lykn/.worktrees/book-cli-plugins`,
branch `codex/book-cli-plugins`, clean18f0880bda4ef992fce3032aacc048aa1dfb2b5e.
Root owns native book Git-metadata transport; ask for exact scoped commit with
file list/message/trailers. CDC owns planning; you may write only this slice's
artifacts/execution.md and need-driven supporting evidence there. Do not edit
plans/ledgers/acceptance/close files. Return source/build lease for review.

Frozen language `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x` local release08
and bina88fce are read-only, no rebuild. Do not fix S01 chapter content here.
No merge, push, publication, release, remote workflow trigger or other project.
Static .github/workflows/publish.yml edit is authorized solely to replace the
Python setup/build dependency; preserve publishing effects without triggering.

All other authored helper/script/orchestration/JSON/evidence/validation logic
MUST remain Lykn. THIS TWO-PROGRAM PRODUCT PORT and its native tests are the
explicit Rust/Make exception. Native direct CLIs/simple filesystem lifecycle
allowed; no Bash/Node/Ruby/awk replacement logic or Python to compare outputs.
Read old Python as specification only; derive independent expected fixtures.

## Required reading/intake — complete before dependent edits

Source root B is book worktree above at18f. Planning root P is
`/Users/oubiwann/lab/lykn/lang/.worktrees/planning`. Host skills root H is
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`.
Record actual full/section extents, source state and concise contract readback
in artifacts/execution.md BEFORE authoring source. Recover truncation in bounded
chunks; do not convert full reads to headings/grep, or record late readback as
pre-edit. S01's earlier timing gaps remain history; apply the correct order now.

| Category | Exact material/extent | Why |
|---|---|---|
| Required-full | This prompt, sibling slice-plan.md and ledger.md | Binding resolved design, nine rows, eight original oracles and proof. |
| Required-section | Parent arc-plan.md current authority/preflight, slice breakdown, Python history/current resolution and verification; Project08 plan latest Arc05/port authority | Current decisions supersede never-approved exception route. |
| Required-full | B/AGENTS.md; P/AGENTS.md and Project08/AGENTS.md current guidance | Separate book content/planning, broad helper rule plus explicit narrow Operator port choice. |
| Required-full | H/rust-guidelines/SKILL.md, THEN guides/11-anti-patterns.md FIRST before reading/writing Rust implementation | Actual Rust safety net and routing. Recover its long output completely. |
| Required-section | Rust12 project structure PS01–03,21,25,29;03 error EH01,04,08;01 core intro/ID02,04,05;14CLI README wayfinder then02 arguments CLI05/06/10;04 output CLI27;03 errors CLI55;15Cargo README then01 basics CG05–07 | Applied exact decisions listed in slice-plan readiness. CLI09 common-pitfalls is absent on installed disk; use actual CLI02 complete clap rule, do not invent a replacement/read claim. |
| Required-full | B/scripts/mdbook-epub-image-paths.py and scripts/test_epub_preprocessor.py, B/Makefile, book.toml, .github/workflows/publish.yml, .gitignore | Full actual program and pipeline, read-only until approved retirement; NEVER execute Python. |
| Required-section | B/src/README.md cover/reference content and src/redirects/mdbook.html complete; B/README.md current build instructions | Actual asset/attribution tests and maintainer documentation integration. |
| Required-section | collaboration-framework canonical Autonomous mode and prompt-authoring07 intake/readiness; PM README then02 canonical/03 iteration/04 slice close/05 arc close; work-verification01/02/03/05; testing03 | Existing workflow/evidence rules. Previously fully loaded stable contracts may be retained with exact reference and reliable scope, not falsely re-read. Reload anything no longer available. |
| Required-data | Book/planning/lang head/branch/status; original program SHA256; native rustc/cargo/mdbook versions; font/render prerequisites; inspected dependency versions; actual native selected-test population and final file list/diff | Exact runtime/build input and evidence. Native commands only, not scripted source census. |
| Reference-only | S01 initial prompt/execution/CDC18 review; closed Arc16 history; original Python commit history | Preserve useful findings/edition obligations, no new implementation authority. |

Readback must explain cover-only path policy, JSON unknown-value preservation,
items/sections precedence/nesting, exact supports/usage and clean stdout,
eight-source-case migration without executing old oracle, normal direct build,
Python retirement/static CI boundaries and independent acceptance. Surface
contradictions before dependent edits, then proceed under current authorization.

## Concrete implementation spine

Sibling slice-plan `Binding design and implementation recipe` steps1–9 is the
resolved implementation, not a menu. Follow its API/control/error and path
details, plus `Discriminating original oracles` table. You may choose private
symbol names and exact test grouping; observable semantics are binding.

1. Add `/target` ignore before generating output. Create private
   tools/epub-image-paths Cargo package `mdbook-epub-image-paths`, edition2024,
   publish=false, main/lib/native protocol tests and actual generated Cargo.lock.
   Only direct deps serde_json1.0.150 with arbitrary_precision+preserve_order,
   regex1.13.2, clap4.6.1 derive (inspected local versions). No license invention,
   unsafe, async, build.rs, extra test framework or mdbook-model dependency.
2. Pure library preserves exact existing three regex matching scopes and
   POSIX cover-only normalization. Construct/compile patterns once per book
   transform. Borrow inputs, return owned changed text; preserve all non-target
   bytes. Named fallible errors and no panic on external data. Do not broaden
   into a Markdown formatter or generic language tool.
3. serde_json Value validates `[context,book]`, returns book only, selects items
   if present otherwise sections, recursively handles sub_items, preserves
   unknowns/non-chapter items/numeric values. Validate malformed selected shape
   as error, not ignored success. Missing/null paths/content skip own rewrite
   but keep recursion. Buffer serialization before stdout so invalid input emits
   no partial JSON. OS write failures propagate; stdout itself is not atomic.
4. Thin clap-derived Supports optional-subcommand parser uses try_parse and
   suppresses default help/version additions; exact arity additionally rejects
   separator-only/extra forms. Noargs is transform; exactly supports epub =>0,
   supports other =>1. Every unexpected argv/input error =>1 with stderr;
   never stderr-to-stdout diagnostics or default clap2. Return ExitCode.
5. Native tests preserve eight original named behaviors, actual cover and
   attribution files, plus strict process protocol/unknown JSON cases. Expected
   literals come from old source/tests and slice plan, never running Python or
   simply calling the same helper to generate expected output. std::process
   integration tests use CARGO_BIN_EXE, no Python/jq wrapper.
6. Wire book.toml to cargo run --quiet --locked --manifest-path
   tools/epub-image-paths/Cargo.toml --target-dir target/book-tools --, preserving
   preprocessor key/renderers. Normal mdbook build works without preinstall.
   Existing Make test-build executes native fmt-check, clippy all-targets
   -Dwarnings, cargo test --locked; same manifest/output ownership. Static
   workflow replaces setup-python with native component readiness as needed,
   preserves all triggers/publish/deploy steps and never runs remotely here.
7. Document native maintainer entrypoint in owned tool README/root README as
   needed. Validate replacement/new normal pipeline, then delete both Python
   scripts and active old hooks. Run final native+normal HTML/EPUB after removal.
   Preserve their Git history, no dual route or hidden Python fallback.

Allowlist: tools/epub-image-paths/** authored Rust/manifest/lock/tests/README,
Makefile, book.toml, .github/workflows/publish.yml, .gitignore, scoped root README,
and removal of the two exact original scripts. No chapter/theme/cover/font/
language-source changes. New dependencies are product-port inputs only; no
renewed ecosystem investigation. If unavailable, report exact blocker to root.

## Proof and return

Use actual eight-oracle+protocol matrix in slice plan. Critical negatives reject
overbroad path rooting, context-wrapper output, typed-model field loss, false
renderer support, stdout diagnostics, missing native regressions and Python
remaining behind normal mdBook. Compare unknown JSON fields structurally as
well as checking intended content. All eight original names/oracles must map
to native tests even if added subcases change actual test count.

Check installed renderers/fonts early without running Python. `make test-build`
and normal `mdbook build -d book` are now allowed once wired to ONLY native
replacement. No preprocessor-disabled/HTML-only route. Inspect actual HTML
large-cover and EPUB small-cover/relative image references, current CLI chapter
presence/navigation and EPUB assets/fonts; preserve warnings and actual counts.
Do not add font-fetch/version/Calibre redesign; a missing prerequisite returns
exact command/blocker. No whole language full gate or remote CI required.

Before final commit send root/CDC exact changed/removal paths and message. Root
will perform explicit git commit --only transport, including contiguous:

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

In artifacts/execution.md return exact assignment/source identity, pre-edit
intake/readback chronology, nine-row attested walk, original-eight mapping,
actual commands/exits/populations/warnings/failures, raw log only when needed,
file/artifact inventory and honest scope/bubble-up. No independent acceptance,
final retrospective, S01 correction or Arc05 closure claim. Return book lease
explicitly. CDC reviews actual diff and independently reproduces gates. Up to
five preserved S02 corrections; do not overwrite this prompt or reset budgets.
