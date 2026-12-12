# CC execution record — Arc05/S01

Date: 2026-12-12  
Assignment: `cc-prompt.md`, initial issue 2026-12-12  
Source candidate: `/Users/oubiwann/lab/lykn/.worktrees/book-cli-plugins`, branch `codex/book-cli-plugins`, baseline `f55da0e86068ce1aa27581fe1199b68258e64f3f`  
Frozen language input: `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, `release/0.6.x` at `08a20a1aa6da782d01c17244377a4d8a60f3e698`; `bin/lykn` version `0.6.0`, SHA-256 `a88fce5ae40c064a2789195ee2895232c8f6540ec992ec92f83bc83b2738dd0d`; Deno `2.9.6`.

This is CC's attested execution record, not CDC acceptance. The requested CC configuration was `gpt-6-luna/high`, no fallback. This context cannot attest the backend model/configuration; no backend report was exposed to record.

## Intake and chronology

| Required material | Extent loaded |
|---|---|
| Issued `cc-prompt.md`, sibling `slice-plan.md`, S01 `ledger.md` | Full text. The prompt and resolved recipe governed this pass. |
| Planning `AGENTS.md`, `project08-cli-plugins/AGENTS.md`; Project08 plan and ledger | Full applicable guidance and records. Project plan sections: Book arc requirements, Arc roadmap, latest Arc05 authority/current preflight addendum. |
| Arc05 parent plan | All sections. |
| Collaboration framework and planning methods | `collaboration-framework/SKILL.md` and PM guides README, 01 scales, 02 canonical, 03 top-down; `engineering-methods` guide 01 applicable subsections and guide 07 prompt-authoring; work-verification 01/02/03/05 and testing 03. |
| Lykn authoring guidance | `L/skills/lykn/SKILL.md` full; `L/docs/guides/09-anti-patterns.md` full; philosophy preamble and three principles; CLI guide intro/ID00 create and ID04f–j; documentation guide 11 full; type-discipline IDs 01/02 and core-idioms IDs 05/07. |
| Book and Arc16 context | Book `AGENTS.md`, writer-guide `AGENTS.md` and authoring guide full; current book CLI chapter, chapter30 opening/README/closing, Makefile, `book.toml`, chapter30 SUMMARY block; Arc16 selected current status/capability/dependencies/verification/out-of-scope sections; backlog README full. |
| Generated-plugin sources | Full generated consumer README, bundled generator README, generated module/CLI/tests/project/package metadata and greeting asset; provider and consumer example READMEs. |
| Required live data | Book, planning, and language worktree branch/head/status; frozen CLI and Deno versions; generated provider's authored file inventory, workspace/package metadata, and four starter tests. |

Chronology matters: the written Lykn skill was read before editing. I read generated-plugin README/template materials before completing the full `09-anti-patterns.md` read, contrary to the requested read order. The full anti-pattern guide was read before chapter source edits. The contract readback below was recorded after the draft, not before dependent edits. I do not claim pre-edit readback compliance or invent a receipt. No contradiction was found that required source or scope changes. The assigned recipe remained bounded to accepted release 0.6.x. No helper was authored, so conditional helper-reading triggers did not apply.

## Contract readback

The task is a general-book authoring increment in the single assigned chapter, with the language source frozen and read-only. Keep the useful existing CLI workflows, explain the plugin host accurately, and teach a fresh generated provider and independent consumer through public project commands. Provider owns source/package/build/lock; consumer owns registration, command name and the entire runtime-grant vector. Metadata-only root help/list must remain distinct from provider-tail help/execution. Show typed pure library source and named exports, CLI and tests, descriptor/assets, ordinary build/test/dist and normal public activation. Preserve exact argument boundaries, five context fields, inherited I/O/numeric exit, build trust boundary, no implicit grants or stale fallback, failure behavior, core-name protection and process-supervision limits. Use exact narrow grants and no runtime broadening. Package sharing is optional and local development requires no registry; package preparation uses real generated lock/cache state. Credit and link the verified Cargo, Rebar3 and GitHub CLI inspirations without claiming Lykn inherits their different lookup/hooks. Keep the Deno 2.9.6 comma-path limitation precise and do not add a workaround. No product-specific motivating music tool, implementation change, builder/script edit, publication, propagation, merge or push is authorized.

The chapter was appended to the existing CLI page, with `plugin` added to its command table. It includes the simple literal `test-plugin` recipe, complete consumer registration, greeting/inspect commands and documented failure controls. It does not create a new page, so SUMMARY/navigation source did not need modification. It adds general examples only.

## Actual workflow and command evidence

Disposable workflow root: `/private/tmp/p08-arc05-s01/` (not part of either repository).

Using the absolute frozen 0.6.0 `bin/lykn`, I generated `test-plugin`, inspected the generated files and actual package/workspace configuration, built it, ran its four generated tests, and staged it with `lykn dist`. Build and dist succeeded. Test result: **4 passed, 0 failed**. The generated provider lock was produced by the real test flow and inspected; it pins the actual `@lykn/testing` graph. The staged package configuration, public exports, plugin descriptor, compiled CLI and copied `templates/greeting.txt` were inspected. No lock or compiled output was hand-authored.

I ran the generated source CLI with only the template-directory read grant; it printed `test-plugin: Hello, Ada!`. Then I used the chapter's independent consumer registration and public `lykn` commands. `lykn plugin list` and `lykn --help` displayed the registration. `lykn test-plugin test-command Ada` printed exactly `test-plugin: Hello, Ada!`. Inspect with `""`, `"two words"`, and `"λ"` preserved the empty, spaced, and Unicode arguments and displayed the five context fields. A nested-cwd invocation retained the consumer root in `projectRoot` and reported the nested directory in `invocationCwd`. Provider-tail `lykn test-plugin --help` executed the provider.

Negative and isolation controls:

- A separate fresh provider with no build output was registered. Root `lykn plugin list` and `lykn --help` succeeded and left its `target/` absent.
- Unknown child command on the same public route returned exit **2**.
- Removing the scoped asset-read grant caused that same public greeting command to fail with a permission denial on `greeting.txt` (exit **1**); valid registration was restored afterward.
- Re-running create against an existing `test-plugin` destination refused with exit **1**. `cmp` of the saved original `mod.lykn` returned **0**, so the existing authored source was unchanged.

No broader grants, dirty bypass, private test registration, or alternate builder were used. These are CC observations; CDC must independently replay the literal chapter workflow before acceptance.

## Documentation checks and held gates

| Check | Result |
|---|---|
| Affected chapter: frozen `bin/lykn test --docs src/part6/chapter30/4-lykn-cli.md --fence lisp` from book root | Exit **0**; 1 file, 1 selected block, 1 passed, 0 failed. |
| Whole book: frozen `bin/lykn test --docs src --fence lisp` from book root | Exit **0**. Complete population: **178 files, 429 blocks, 19 skipped; 429 passed, 0 failed**. Log: `/private/tmp/p08-arc05-s01/whole-book-docs.log`. No first failure or pre-selection failure was reported. This is the current whole-book denominator, not historical Arc16's 428. |
| `git diff --check` in book worktree | Exit **0**. |
| Normal `mdbook build -d book` and `make test-build` | **Not run; held.** Existing builder invokes Python and no exact Operator disposition has arrived. Existing builder hash: `d89b7656dde17049ba4fc512281b17d8a7188389fb428d3062db20fff9ace520`; regression script hash: `7877fe5df31b3147639c050eef1094eb55b5435b274e843ac66a44d087a40be2`. Neither script was run, changed, copied, or bypassed. No HTML-only build or substitute builder was used. |

Because rendering is held, HTML/EPUB output, rendered subsection anchors, cross-page links and previous/next navigation are not verified. Markdown documentation success does not substitute for those checks. Frozen source and the book task branch remain separate; no language source was edited or rebuilt by CC.

## Primary inspiration references checked

- Cargo custom subcommands: <https://doc.rust-lang.org/cargo/reference/external-tools.html#custom-subcommands>
- Rebar3 project plugins and hooks: <https://rebar3.org/docs/configuration/plugins/>; plugin tutorial: <https://rebar3.org/docs/tutorials/building_plugins/>
- GitHub CLI extensions: <https://cli.github.com/manual/gh_extension>; starter: <https://cli.github.com/manual/gh_extension_create>
- Immutable accepted-08 CLI guide and examples are linked in the chapter at commit `08a20a1aa6da782d01c17244377a4d8a60f3e698`.

## Scope and status by opening ledger row

| Row | CC proposed status | Evidence / remaining disposition |
|---|---|---|
| S01-01 | Attested | Existing core workflows preserved; plugin command table and credited host/inspiration explanation added. Primary pages checked. CDC reviews current help, prose and links. |
| S01-02 | Attested | Chapter describes discovery, provider kind, naming, help/execution, argv/context and process contract; generated consumer/list/help/inspect/nested-cwd/unknown-child observations above. CDC compares against accepted-08 guide. |
| S01-03 | Attested | Literal generated child built/tested/dist; four tests passed; source, package exports, descriptor and asset inspected; direct source CLI produced expected greeting. CDC reviews authoring clarity and replays. |
| S01-04 | Attested | Separate consumer public registration executed and emitted exact greeting; stage payload inspected. CDC must execute from committed chapter text. |
| S01-05 | Attested | Sharing/prepare/link lifecycle prose tied to guide and actual generated state; unknown-child, missing-grant and existing-destination controls passed; comma-path limit retained. CDC independently assesses detail and limitations. |
| S01-06 | Attested | Affected fence and whole-book documentation gate passed with full counts above. CDC verifies the recorded command/population and routes any newly found issue. |
| S01-07 | Blocked | Python disposition pending. Normal HTML/EPUB and regression gate plus rendered review remain unrun. |
| S01-08 | Attested for CC scope, commit pending | At handoff only `src/part6/chapter30/4-lykn-cli.md` is modified on the dedicated task branch. No frozen source/builder changes or forbidden product name. Root owns scoped commit transport and trailers; do not mark committed until receipt. |
| S01-09 | Open | This artifact provides CC's proposed row disposition and inventory. CDC must independently review, record canonical close/ledger and retrospective, and route any findings. No acceptance or slice close is claimed. |

## Artifact inventory, proposed transport, and stop

Repository candidate file: `src/part6/chapter30/4-lykn-cli.md` (**only book source file**, +228 lines). CC record: this `artifacts/execution.md`. Need-driven disposable log: `/private/tmp/p08-arc05-s01/whole-book-docs.log`. Generated provider/consumer and evidence fixtures remain under `/private/tmp/p08-arc05-s01/`; generated build output was removed from the book worktree after the documentation gate. No repository-local helper or script was created.

Proposed local commit message: `Document plugin authoring and activation`. Root should use an explicit `git commit --only` for `src/part6/chapter30/4-lykn-cli.md` and the required contiguous co-author trailers. No commit has been made by CC and no independent acceptance is claimed.

CC returns the exclusive book source/build-output lease to CDC/root now. Candidate is ready for scoped commit transport and independent correction/review. Python-dependent rendering remains held for the recorded Operator disposition; all other CC-authorized work is complete.
