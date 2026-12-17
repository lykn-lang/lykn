# Arc02 S01 — Owning project resolution

Status: closed10done/0open after actual planning push/readback21b525d4;
technical and paired remote delivery independently accepted;
version1.3;2026-12-17. Original intake and implementation instructions below
remain historical provenance, not a new assignment.
CDC OpenAI gpt-6.1-sol high; CC gpt-6-luna high/fork-none. Full Arc02-only
Autonomous authority and paired delivery cadence are in the project/arc plans.
No consequential unresolved design decision blocks this slice. Stop before Arc03.

## Pinned inputs and useful increment

Initial technical-delivery cutoff (historical) accepted sourcec0b5acde06d0bdd0a6bfb96aa1e382e60e7960ae /
Booke7d0d4e96920dd716c784f7ba34e91473154d06b, both normally pushed/read back.
Original authoraf805726 retained; clean rebase onto liveP03release2f15 proved
patch-equivalent then fully revalidated. Actual sourceCI50004838050attempt2
SUCCESS, original kernel-only failure retained/P08 CLI-04; Book50004851966
normal build/deploy/latest SUCCESS. [Independent exact proof](cdc-verification.md)
and [retrospective](cdc-retrospective.md) complete A01–A09. A10 and formal S02
dispatch await safe canonical planning reconciliation/push/readback. Complete
S02 draft exists but is not issued. No initial render-command compliance or
original disposable docs-generated-byte preservation is claimed retroactively.

Source /private/tmp/lykn-p12-a02-source, codex/p12-a02-source, clean at
c1b83f6447b218b747432f16ab1e0fb44c5e91d0. Book
/private/tmp/lykn-p12-a02-book, codex/p12-a02-book, clean at
8fa1a55dc674a17c0eeb6069ce3cb2b8faed0199. Planning072ee39c was synchronized
after live fetch. Foreign P03/P09 untracked/staged work is protected. Baselines
are immutable inputs until an explicit preserved rebase/revalidation is recorded.

D-2612-ADCF/DX01: `lykn add` must prepare the same owning committed project
configuration it edits, even when a Deno config above or inside the workspace
would otherwise win discovery. A mandatory deno.json symlink is not the recipe.
S02 later consumes this exact supported configuration for native onboarding.

## Inspected source and binding decisions

At sourcec1b, main.rs find_config_in/find_config718–729 and cmd_add1140–1208
already find the absolute nearest ancestor project.json before latest lookup,
then exact import_pair/upsert before cache_specifier; kind lookup follows cache.
add.rs1–218 contains the only three preparation routes: latest Deno eval,
info/cache, best-effort kind eval. Its private run_deno supplies neither config
nor cwd. All callers were queried. config.rs514–735 distinguishes raw registry
manifest from dev-only overlay/effective config. Existing run/test permission
and explicit-context tests were inspected; no ordinary real add CLI harness
exists, so a focused dependency_add.rs integration home is appropriate.

Binding: pass the already found committed project_json:&Path through all three
preparation functions and use its parent as child cwd. Keep the native path as
an argument, not a shell string or lossy display conversion. Pass --config after
the Deno subcommand. Deno info remains resolution/cache only; existing metadata
eval scripts stay metadata-only. No grants, nodeModulesDir override, lifecycle
execution, new CLI selector/command, dependency/version or config format change.

Binding ordering/failures: parse/no-project errors keep their usage behavior;
no-version metadata resolution precedes upsert; fixed-pin imports are upserted
before cache validation. Cache failure exits1 with the already-written pin and
existing warning/retry guidance, never fabricated rollback. Kind lookup is
best-effort and still defaults Runtime on fetch failure. Existing String errors
and CLI boundaries remain; no general error/API migration or panic is added.

Binding ownership: add writes raw project.json, never imports the dev overlay
or changes project.local.json/effective config. Respect the project's default,
custom-relative or disabled Deno lock setting; do not force a lock path/format
or adopt P08's unselected lifecycle policy. Correctly configured Deno may write
owner-root node_modules/cache/lock; record actual state and preserve unrelated
parent/member config/locks byte-for-byte. No universal all-or-nothing promise.

Recommended implementation: add project_json:&Path to resolve_latest_version,
cache_specifier and detect_kind; update the three cmd_add calls. Refactor the
existing private runner to accept subcommand, remaining args and project path,
build Command::new("deno").arg(subcommand).arg("--config").arg(project_json)
.args(args).current_dir(parent), then retain existing stdout/error handling.
Use a fallible parent/path boundary, no production unwrap. Private names and
contract-preserving factoring are local discretion. Do not add a second config
discovery path or mutate global cwd/environment. No async/concurrency/resource
subsystem is needed: a single foreground child remains synchronously owned.

## Actual baseline and scope boundary

CDC rebuilt this task's own bin/five packages, then ran actual Lykn controls:
formatted conflict/manual parent exits1; formatted clean/no-symlink Turso0.8.4
exits0 using the retained warm cache. Exact pairs are written in both. No-version
astring beneath invalid ambient deno.json exits1 before upsert. A direct explicit-
config Deno info prototype succeeds and creates the expected owner-root
node_modules/deno.lock; this is contributor author-readiness, not a candidate fix.
Logs/helpers are source target/p12-a02/s01/cdc-baseline/. Default-cache clean
attempt failed fetching npm, not a demonstrated registry incompatibility. Initial
helper syntax failure and its retained input remain recorded separately.

The initial valid compact JSON `{\"nodeModulesDir\":\"auto\",\"imports\":{}}`
also exposes pre-existing splice_imports corruption: text before a same-line
imports key is reused as indentation. It is accepted by the config reader
before mutation; it is not called unsupported JSON. P08 add-reconciliation owns
this independent editor defect with a concrete receiving witness/trigger. This
slice must preserve unrelated files/settings in its topology controls and must
not claim universal add-editor correctness or silently normalize that residual.
Wider P08 #5/#6/#7 and existing resolve-error findings remain open.

## Discriminating tests and paired documentation

Use real native `lykn add` with real Deno, not solely mocked argv. Reuse std
Command/tempfile/actual CARGO_BIN_EXE conventions without new dependencies.
Asserting a private shared command builder supplements those real controls for
all three routes and exact OsStr/cwd wiring; it does not prove registry success.

| Population | Observable oracle and wrong implementation rejected |
| --- | --- |
| Parent manual / project auto, fixed Turso0.8.4 | Exit0 without symlink; exact bare+slash pins; root prep, parent config/lock unchanged. Rejects ambient discovery. |
| Clean/no symlink, repeat exact astring1.9.0 | Exit0/idempotent imports and preserved unrelated settings/order; actual library consumer runs. Rejects mandatory symlink or rewritten config. |
| Nested package/relative invocation, spaces and Unicode | Nearest root project is edited/prepared; member Deno metadata untouched; native path remains one argument. Rejects cwd-local config or string command splitting. |
| No-version astring, invalid ambient parent config | Latest eval and subsequent cache use explicit owner, exit0 with actual exact resolved pin, no ambient parse error; retained before red. Rejects info-only fix. |
| Kind eval shared context/fallback | Same private runner/caller path, exact config/cwd and existing best-effort fallback; attempt actual JSR route where infrastructure permits, record coverage honestly. No false claim from a mock. |
| Own manual versus parent auto | Still fails genuine manual-mode restriction after manifest pin write; no forced auto/grants. |
| Missing package, malformed input, no project | Correct nonzero/diagnostic; valid pin already written only for post-upsert cache failure; no invented rollback. Network denial is not the package-negative oracle. |
| Overlay and lock controls | Raw registry pin wins for add preparation; overlay bytes/effective file untouched. Default/custom-relative/false lock semantics and locations observed, parent/member lock sentinels unchanged. No new lock lifecycle claim. |

Required Book files, fully inspected at8fa:
src/part6/chapter30/4-lykn-cli.md (all592 lines) and
src/part6/chapter30/5-project-structure.md (whole lesson). Add a concrete ordinary
library-add lesson, root/member ownership, honest failed-add state and verified
no-symlink recipe. Preserve the substantial unrelated plugin teaching. Qualify
the blanket zero-node_modules statement for npm/native preparation. Source
docs/guides/15-lykn-cli.md gets the ordinary-add reference; guide10 ID-15/16 and
related root/package wording must agree with project.json ownership. Do not
rewrite unrelated examples or adopt plugin transaction/permission semantics.

Use one useful complete Lykn library consumer if adding a fence, not a block
whose only purpose is a test count. Existing CLI fences plus new examples must
be selected with actual --docs paths/--fence lisp and nonzero union counts;
prose/shell-only paths require real native command proof too. Review whole
changed lessons, HTML/EPUB passages and navigation, not fences alone.

## Applied guidance and author readiness

Engineering prompt-authoring07 and required intake/readback contract informed
the explicit route/API/order/ownership/test matrix above. Rust AP-02 AVOID
unnecessary owned-container parameters supports borrowed &str/&Path; AP-09
AVOID production unwrap supports fallible filesystem/child failures. CLI-31 MUST
explicit precedence supports selecting the known owner rather than Deno discovery;
it does not introduce a new config hierarchy. CLI-34 SHOULD real subprocess
tests and CLI-37 SHOULD failure oracles support real command/config diffs; use
existing std Command/tempfile instead of adding assert_cmd. JS/Deno guidance
requires awaited real children and explicit permission boundaries; Lykn policy
requires all authored observation/orchestration helpers in Lykn. No new package,
locking, permission or performance policy is delegated to CC.

CDC author-readiness: actual full project/arc/assessment/intake and relevant
DD-63/P08 ownership sections read, source and Book owners inspected, baseline
red/clean/metadata controls executed and expected explicit-config command checked.
Large tool truncations were recovered with contiguous bounded ranges; querying
headings/callers was not mislabelled full semantic reading. Required domain
decisions above are applied, not merely listed. Scope/recipe/test/Book contracts
agree and no unknown behavior choice blocks intake. Complete-reading receipts
are separate from independent behavioral evidence.

## Handoff, gates and return

CC initially owns only reading/intake evidence in artifacts/cc-evidence.md.
It must load the prompt's manifest completely, recover truncation, write its own
source-cited contract and stop with source/Book clean at pinned inputs. CDC
reviews actual coverage/readback, independently checks clean states and commits
the pre-edit checkpoint, then releases implementation internally. No new user
approval is required. After release CC owns only named source/Book indexes and
attempt-specific outputs; CDC does not build/review concurrently. Stable paired
commits and explicit yield transfer ownership back for independent review.

Initial source/Book evidence uses target/p12-a02/s01/cc01/, normal renderer
target/p12-a02/s01/cc01/book; CDC uses separate cdc01/. Each real refinement
gets numbered preserved prompt and new paths, maximum5. Never reuse an earlier
normal-render destination or clean outputs indiscriminately. Keep actual failed
commands, warnings, cache/platform limits and selected counts. No Python, Node/
npm executable, Elixir, generated JS/maps edits, snapshots or gate bypass.

Source focused tests, fresh candidate bin/packages, full make check (includes
docs), relevant package/delivery and committed citation gate are required for
this source edit. Book changed fences, actual add/consumer/failure commands,
normal HTML/EPUB,15-tool-test baseline/tool gates and full context/nav review
are required, paired before acceptance. Then actual remote source/Book targets,
CI/publication and complete planning packet delivery satisfy rows09/10 before
S02 dispatch. CC returns canonical closing-report.md with all ten rows,
explicit artifact inventory and bubble-up; CDC independently verifies and writes
retrospective. No whole-arc/project acceptance is inferred from this child.

| Assignment | Date | State |
| --- | --- | --- |
| cc-prompt.md |2026-12-17 | Phase1 complete and independently reviewed at exact clean inputs; committed checkpoint precedes internal phase2 release |
