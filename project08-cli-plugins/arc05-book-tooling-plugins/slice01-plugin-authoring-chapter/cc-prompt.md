# CC assignment — Arc05/S01 plugin authoring chapter

Initial assignment, 2026-12-12. Execute this implementation pass, return to CDC
`/root/cdc_arc05`. This file is preserved after issue. Current assignment is
recorded in `slice-plan.md`; reconcile any mismatch before dependent edits.

## Authority, configuration and ownership

Duncan authorized whole Arc05 Autonomous Mode before Arc04, with unchanged
OpenAI CDC/reviewer `gpt-6.1-sol`/high and CC `gpt-6-luna`/high, no fallback.
You are the CC context. Confirm applied requested configuration where tool
reports it; do not invent backend attestation. Scope is current general book
documentation through local task candidate and checks, not language redesign.
Duncan may request small or large follow-on design after chapter review; do not
treat this arc's closure as design freeze, project completion or future authority.

Book source/build-output lease is exclusively yours during this assignment:
`/Users/oubiwann/lab/lykn/.worktrees/book-cli-plugins`, branch
`codex/book-cli-plugins`, baseline f55da0e86068ce1aa27581fe1199b68258e64f3f.
Root handles book Git-metadata/escalation transport because `.git` is outside
writable roots. Source authoring and ignored build outputs here are allowed.
Ask CDC/root for exact scoped commit transport after presenting explicit files.
Never mutate `/Users/oubiwann/lab/cnbb/lykn` main or lang source.

Frozen accepted language input:
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, local `release/0.6.x`
08a20a1aa6da782d01c17244377a4d8a60f3e698; use its `bin/lykn` absolute path
(0.6.0), Deno2.9.6. Before issue CDC ran `cargo build --release -p lykn-cli`
on clean08 (exit0) and cmp0 verified existing bin identical to resulting target
binary; both SHA256 a88fce5ae40c064a2789195ee2895232c8f6540ec992ec92f83bc83b2738dd0d.
No CC rebuild/source mutation. New remote maintenance lineage is separate;
do not integrate it or claim docs tested against it. CDC owns planning except
your explicitly allowed `artifacts/execution.md` and need-driven supporting logs
under this slice. Do not edit ledgers/plans/close records yourself; return the
attested proposed close and CDC will record it serially. No merge, push, remote
CI, publish, release, source propagation or other project start.

All authored helper/script/orchestration/JSON/evidence/validation logic MUST
use Lykn. No Python, handwritten JS/Node, Ruby, Fennel or awk scripting. Native
direct CLI invocation and simple filesystem lifecycle are allowed, not shell
as replacement logic. No Python execution is currently permitted. The normal
HTML/EPUB builder invokes existing Python and is HELD for explicit Operator
disposition; so is `make test-build`. Root has a concrete pending policy
question and chronology, recorded in the arc plan. Do not run, edit, copy or
replace those scripts/builders, disable preprocessors or bypass the gate. Proceed
with permissible authoring/CLI checks; report build gate blocked unless CDC
delivers a recorded approved disposition. Generated output belongs under ignored
`target/` or `book/`; no post-hoc formatting of compiler output.

## Required reading and intake

Resolve installed skills from the current catalog. The installed host path is
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/`.
Source paths below use language root `L`=
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x` at08 and book root above atf55da.
Planning root `P`=`/Users/oubiwann/lab/lykn/lang/.worktrees/planning`.

Read in this order before dependent work; record loaded extents and contract
readback in `artifacts/execution.md`, as required by prompt-authoring intake.
Use bounded reads, recover truncated portions, separate text reads from queries.
Hashes/existence/another context's reading do not count as your full reading.

| Category | Material and extent | Purpose |
|---|---|---|
| Required-full | This prompt, sibling slice-plan.md and ledger.md | Current implementation/design/proof contract. |
| Required-full | Book `AGENTS.md`; `P/AGENTS.md`; `P/project08-cli-plugins/AGENTS.md` | Local scope, source/plan separation, fences, helper policy and commit rules; historical checkpoints stay historical. |
| Required-section | Project08 project-plan.md: `Book arc requirements`, `Arc roadmap`, and latest Arc05 authority/current preflight addendum; parent arc-plan.md all sections | Current general teaching and authorization. |
| Required-full | collaboration-framework/SKILL.md; its PM guides/README.md then01-scales,02-canonical,03-top-down; engineering-methods guides/07 prompt-authoring | Real workflow, preserved prompts/intake and five correction cap. |
| Required-section | engineering-methods guides/01: Notes for Codex, roles/shared invariants, Two-Contributor, Autonomous (all subsections); testing03 gates full; work-verification01/02/03/05 full | Independent acceptance, actual population/gates, honest doer evidence. |
| Required-full | `L/skills/lykn/SKILL.md`, then `L/docs/guides/09-anti-patterns.md` FIRST before other Lykn code reads/edits | Source-first authored Lykn and actual anti-patterns. |
| Required-section | `L/docs/philosophy.md`: Preamble and three principles; `L/docs/guides/15-lykn-cli.md`: intro, ID00 including create subsection,04f through04j;11-documentation full;05-type-discipline ID01/02;01-core-idioms ID05/07 | Exact CLI/provider/package contract; typed pure function and named exports. |
| Required-full | `/Users/oubiwann/lab/cnbb/lykn-writers-guide/AGENTS.md` and authoring-guide.md | Existing book voice/structure and verification conventions. |
| Required-section | `P/project02-language-toolchain-alignment/arc16-book-0.6.0-edition/arc-plan.md`: current status, capability, dependencies, verification strategy, out-of-scope; `P/backlog/README.md` full | Coordinate existing closed edition, route defects rather than normalize. Historical design packet not needed for this current extension. |
| Required-full | `L/examples/plugins/create-consumer/README.md`, bundled/plugin-create/README.md, generated template package-mod.lykn.tmpl, package-cli.lykn.tmpl, mod_test.lykn.tmpl, project.json, package-deno.json and greeting.txt under `L/crates/lykn-cli/bundled/plugin-create/packages/plugin-create/templates/` | Concrete canonical generated child/source and exact expected output. |
| Required-full | Book4-lykn-cli.md, chapter30 opening/README/closing, Makefile, book.toml | Preserve useful teaching; choose native gates without running held Python. |
| Required-section | Book SUMMARY.md chapter30 block; `L/examples/plugins/README.md` plus package-provider/README.md and package-consumer/README.md | Navigation and sharing details, no invented registry claim. |
| Required-data | Direct `git status --short`, branch/head in book/planning/lang; `bin/lykn --version`, `deno --version`; inspect whole generated project's authored filenames+package/workspace metadata and four starter tests after generation | Actual baseline and template population, not a source census. Preserve exits and mismatches. |
| Conditional | Any authored new helper: load Lykn01 core/02API/10structure applicable sections; Lykn07 async before async helpers;16testing+03errors if tests authored; installed Deno guidance only if runtime API claims need it | No new helper is required by design. Record triggers. |
| Reference-only | Earlier Arc01–03 prompts/reports, historical Arc16 design packet, project research | Provenance, not executable assignment or renewed investigation. |

Contract readback should connect scope/exclusions, consumer/provider ownership,
metadata/help versus execution, pure source/exports/assets, normal public
activation, exact grants/no broadening, failure behavior, actual validation and
held Python gates to the specific rows/source sections. A complete receipt is
attestation, not independent acceptance. Resolve contradictions before edits,
then proceed under the existing authority without a new permission request.

## Concrete implementation spine

Use sibling slice-plan.md `Scope and design` as the resolved recipe, not a menu.
Main source allowlist is `src/part6/chapter30/4-lykn-cli.md`. Small general
chapter30 opening/closing/README connective edits and SUMMARY changes only if
needed by added pages are allowed, but avoid unrelated rewrites. No builder,
theme, image, writer-guide or language source edits. Keep book `lisp` fences.

Keep the existing useful new/run/build/test/compile/check/fmt/lint/dist/publish
guidance and expand with a navigable plugin teaching sequence. Explain why one
language executable is also the tooling host. Give accurate concrete credits:

- Cargo: external subcommands, unchanged argument tail and host callback idea;
  [official custom commands](https://doc.rust-lang.org/cargo/reference/external-tools.html#custom-subcommands).
  Lykn does not inherit ambient PATH discovery or Cargo's extra command argument.
- Rebar3: project-configured providers and grouped tasks;
  [plugins](https://rebar3.org/docs/configuration/plugins/) and
  [building plugins](https://rebar3.org/docs/tutorials/building_plugins/).
  Do not imply Lykn has in-process BEAM provider hooks/core override.
- GitHub CLI: external command/core protection and explicit create starter;
  [extensions](https://cli.github.com/manual/gh_extension) and
  [extension create](https://cli.github.com/manual/gh_extension_create).

These primary pages were rechecked by CDC/root Dec12; browse relevant sections
yourself for any additional niche claim. Prefer concise original paraphrase,
no quotes needed. No uniqueness claim across languages or current REPL.

Use generated name `test-plugin`, pure typed greet/CLI/tests and exact metadata.
Teach reader to create provider, build, test its four actual tests, dist, then
write complete independent consumer `project.json` registering `lykn-project`
kind, project `../test-plugin`, package `@your-scope/test-plugin`, public export
`./cli`. Runtime policy is `--no-prompt`, scoped
`--allow-read=../test-plugin/target/lykn/build/test-plugin/templates`, and
`--allow-env=LYKN,LYKN_PLUGIN_CONTEXT` for inspect. Explain which grant the
greeting and inspect need. Use `lykn` project operations throughout.

Observe exact `test-plugin: Hello, Ada!`, inspect quoted empty/space/Unicode
arguments and five-field context; nested invocation shows root/original cwd.
No publication needed for local development. Explain how library+CLI+tests,
`exports`, descriptor and declared assets change when writing your own tool.
Dist output/locks are generated, never hand authored. For optional package
sharing explain namespace ownership, exact JSR root pin/public key,
prepare-generated native tool lock/cache, frozen/offline prerequisites and
reversible local link/unlink with grants replaced as a vector; no placeholder
published claim, no publishing in validation. Link maintained source08 public
guide/examples with immutable version links where branch accuracy needs it.
Do not ask ordinary readers to delete their project as a workflow.

Document real core-name protection/duplicates, help execution distinction,
trusted build and runtime permission boundary, numeric exits/I/O, no stale
fallback and no arbitrary-descendant cleanup promise. Preserve observed scoped
comma-path Deno2.9.6 limitation/deno#37114; do not broaden grants/work around.
No music-product-specific name added anywhere in book source.

## Checks and oracles

S01 ledger has nine rows; account for each. Literal chapter workflow must run
against source08 in a fresh disposable workspace, not private fixture wiring.
Native direct shell commands and `apply_patch` for data are fine; if you need
programmatic assertions/extraction/orchestration use Lykn, not another language.
Do not build a new validation framework merely for this chapter.

Using a separate fresh unbuilt provider as a negative control, list/root help
must succeed without creating provider build output. Keep ordinary positive
chapter order simple; then build/test/dist and normal consumer invocation must
give exact expected greeting. Test existing-path create refusal preserves a
known authored source, unknown child returns2, and missing asset-read grant
actually denies the same public command. Restore valid registration afterward.
Inspect staged workspace config, compiled public exports/static descriptor and
asset. Review real provider deno.lock; no fabricated tool lock or dirty bypass.

Check changed complete `lisp` fences via actual docs command plus literal
workflow; whole-book `lykn test --docs src --fence lisp` from book root is
mandatory with actual passed/failed/skipped counts. Historical Arc16 428 is no
substitute. Preserve pre-existing failures with location/owner for CDC routing.
`git diff --check` required. Book normal mdbook HTML/EPUB and existing
regression gate remain required but HELD pending exact Python disposition.
Do not run a weakened HTML-only config or claim rendered success without it.
On approval CDC will supply preserved follow-up instructions before execution.
Escalate network/tool permission blockers with exact command and output;
unaffected work may continue. Do not add `-A` or skip safety checks.

## Return, commit and stop

Before commit, send CDC/root exact changed book paths and requested commit
message. Root can run scoped `git commit --only` for those named paths with
contiguous trailers:

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

Return exact prompt/candidate hash/source status, file list, concise intake
coverage/readback, actual per-row evidence, command exits/counts/warnings/failed
and unrun gates, artifact inventory and honest scope diff/bubble-up. Put that
attested proposed close in `artifacts/execution.md`; CDC owns final canonical
close/ledger updates. Retain useful prior failures and do not create acceptance
records. Stop affected gate for design/policy contradiction, source drift,
unavailable model or consequential new defect; do not normalize it in prose.
Return book source/build lease explicitly for independent review. CDC may issue
up to five preserved numbered corrections; never overwrite this issued prompt.
