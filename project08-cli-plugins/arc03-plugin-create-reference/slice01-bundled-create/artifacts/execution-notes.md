# Arc03 S01 doer intake and readback

Source identity revalidated before edits: `codex/cli-plugins-scaffolder`,
`6884d0a65aa9f72877a3fb3047ac13cad48f7542`, clean. CDC owns planning;
CC owns source/index. No source edits or builds preceded this intake.

## Required reading received

- Source `AGENTS.md`; Lykn skill wayfinder1–180 first; complete
  `docs/guides/09-anti-patterns.md`1–1117 before any other routed Lykn guide;
  Lykn skill181–868; `docs/philosophy.md`1–465. 09-first ordering completed.
- Full active prompt, slice plan, slice ledger, parent Arc03 plan and ledger,
  project AGENTS, shared plugin contract, canonical examples. Project current
  Arc03 authorization/status and P08-12/13/A03 ledger sections. Historical
  Arc01/02 evidence used only for accepted input/limits, not re-audited.
- Lykn guide extents: 00 sections specified by prompt (1–340,811–1055);
  01 ID01–05/12–14/25–29; 02 ID01–03/06–10; 03 ID01–04/08–15/23–24;
  06 ID01–02a1–353; 07 ID10–12/18; 10 ID01–04/08–17; 12 runtime full
  1–205; 14 intro/ID01–14; 15 ID00/01/04h–j/04b–d; 16 full1–650
  (the file ends at613).
  The issued 06 citation ended at160, and my first read stopped there.
  CDC then identified ID02a's continuation through353; I loaded161–353
  before edits. The initially bounded read is preserved truthfully; no
  dependent edit occurred before completion.
- Framework: collaboration-framework, project-management, its README and
  guides01–03; methodology roles/Autonomous Mode; prompt-authoring guide07
  full1–524; agent-coordination contributor packets/integration;
  work-verification ledger-discipline and independent-verification; testing
  entrypoint and guides01/03.
- Rust: rust-guidelines SKILL1–611; anti-pattern sections AP01–10 and
  AP25/33/34;
  core idioms ID02/04/05/06/07/08/10/13/18/20/27/28/29/31/33/35/38/39/
  44–47; error handling EH01–04; complete CLI README; CLI argument
  sections05/06/10/11 and error sections16–20/55. The full anti-pattern
  chapter was not claimed; only required named sections were loaded.

## Source inspection and contract readback

- At this source revision, `main.rs` defines the static `plugin`
  subcommand/dispatch and existing `new` flow. The shared host process
  lifecycle is in `plugins.rs`: `PluginContext` records version, command,
  project root, invocation cwd, and executable; `launch` supplies actual
  argv, inherited streams/env/current directory and waits for numeric status.
  The plugin-create adapter should reuse this boundary, preserve the caller's
  original cwd, resolve a relative destination parent from that cwd, and keep
  any owned temporary runtime directory alive through the wait. The owner must
  return before the existing `process::exit` path so RAII can clean up.
- `compile.rs::compile_source` is the strict native compiler API. The new
  ordinary Lykn reference modules and fixed assets/templates must be embedded
  from the allowed bundled tree; no runtime source lookup, helper installation,
  persistent writable cache, or network/bootstrap dependency is needed for
  creation. Existing `plugins/registry.rs` embeds a fetch-only Lykn helper for
  a different package operation; it is not the create path.
- `dist.rs` owns current plugin descriptor/export/asset validation,
  `plugin_source_entrypoint`, build/stage output checks and generated
  `project.json`. The child should use that ordinary publisher shape: source
  exports `.` and `./cli`, tooling descriptor, module-relative asset,
  root-owned explicit imports, and source-only files. No generic publisher
  change or permanent relocated-consumer claim belongs in S01.
- Existing `tests/scaffold_runway.rs` covers `lykn new` and normal wrappers;
  plugin executable/lifecycle tests exercise the actual native process/context
  boundary. Keep those behaviors and add actual process tests for the new
  public CLI. The Makefile's existing lint population does not include the
  new bundled tree, so validate its Lykn modules explicitly through the actual
  built Lykn CLI as well as the unchanged repository gate.
- Binding observable contract: `lykn plugin create NAME [--path DIR]` creates
  the complete source child without installing a binary, Git init, overlay,
  lock, build, test, or package fetch. The facade grants only read access to
  its fresh compiled resource tree, write access to the exact destination, and
  env `LYKN` plus `LYKN_PLUGIN_CONTEXT`; no net/run/broad grant. Deno's
  permission-list grammar requires literal commas in derived paths doubled.
  The generated CLI's ordinary source use requires its caller to grant its
  declared asset/env permissions. Cold creation and later pinned DSL-test
  dependency acquisition are separate claims; normal Deno local code/analysis
  cache writes are permitted and must not be hidden.
- Generator rendering and validation finish before nonrecursive destination
  mkdir. Existing file/directory/symlink and invalid name/parent failures
  preserve caller data; failed mkdir establishes no ownership. After successful
  acquisition, create-new writes may leave a partial new destination on I/O
  failure; report that accurately and do not delete/rollback it. Name
  validation must exist in the Lykn generator boundary, not only Clap or
  stripped assertions.
- S01 includes the actual copied-binary cold bootstrap and useful generated
  build/test/source-run/dist path. S02 owns the permanent relocated staged
  consumer witness. All nine ledger rows remain open until CC attestation and
  independent CDC reproduction; no self-acceptance.

No blocking disagreement or additional Operator decision was found. Conditional
Lykn async/error routes were triggered by the generator, terminal and asset
behavior and were loaded before edits. The referenced source paths and section
extents above are the actual reads, not a claim that all repository or skill
chapters were read.

## Intake corrections before source edits

CDC identified that engineering-methods guide07 had been recorded as sections
6–7 only although the issued manifest leaves the named guide unbounded. Before
any source edit, I loaded its complete1–524 extent in bounded reads, recovering
sections1–5 and the previously truncated test-oracle passages as well as the
corrective/worked tail. CDC also identified the Rust error-handling route's
AP01–10 prerequisite. Before source edits I recovered AP01–05 in lines1–150
and AP06–10 in151–310, then confirmed AP09/25/33/34 individually. The Lykn
testing guide16 was read with requested range1–650; the actual file ends613,
so that command loaded its complete extent. These are intake corrections, not
source changes or product iterations.

## First embedded-source compile observation

The first native targeted command was `target/debug/lykn check
crates/lykn-cli/bundled/plugin-create/packages/plugin-create/mod.lykn
crates/lykn-cli/bundled/plugin-create/packages/plugin-create/cli.lykn`.
It returned exit 1: `mod.lykn` passed with four top-level expressions, while
`cli.lykn` reported `unterminated list at 85:1`. This was an unmatched async
form in `_write-new` / `_create`; the source was corrected and the same direct
check now returns exit 0 for both files (4 and 8 top-level expressions).
These are tool-output observations; no separate raw log was captured for this
first syntax check.

The first focused command `cargo test -p lykn-cli --test plugin_create
-- --nocapture` exited 101 (0 passed, 2 failed). The invalid-name assertion
expected an application error string, but Clap correctly rejected the value
first with `must match [a-z][a-z0-9-]*`; the other test hit Deno's empty-path
error on the comma parent. Its raw log is
`target/lykn/arc03-s01/focused-plugin-create-first.log`. The second invocation
exited 101 (1 passed, 1 failed): the destination was created, but the test
looked for the success status on stdout although Lykn reports it on stderr.
Its raw log is `target/lykn/arc03-s01/focused-plugin-create-second.log`. The
assertion was corrected; neither focused failure represents acceptance.

The next direct Lykn API check initially failed because its temporary runtime
bundle copied source names ending in `.tmpl` without restoring the runtime
resource keys expected by the generator. After correcting the fixture copy,
the public `valid-plugin-name` predicate test passed for percent-decoded LF,
CR, and CRLF suffixes, and the direct Deno generator rejected `bad!` before
creating anything. The successful command was
`cargo test -p lykn-cli --test plugin_create
generator_and_public_name_predicate_reject_invalid_names -- --exact
--nocapture`; its log is `target/lykn/arc03-s01/generator-name-fourth.log`
(1 passed, 0 failed, 2 filtered). Earlier attempts and their logs remain at
`generator-name-first.log`, `generator-name-second.log`, and
`generator-name-third.log`.

The actual host runtime reports `deno 2.9.6 (stable, release,
aarch64-apple-darwin)`, `v8 15.0.245.2-rusty`, `typescript 6.0.3` from a
related `deno --version` diagnostic. A plain no-comma exact write scope passed
the native help-only control; `--allow-write=/private/tmp/lykn-comma,,test`
and the actual create with a comma-containing destination both failed before
generator execution with `Empty path is not allowed`. These are direct CLI
tool receipts, not separate raw logs. Current binding disposition follows
planning's Deno2.3.1 compatibility floor and upstream issue #37114: keep the
documented doubled-comma exact scope, retain positive Unicode/space scope
coverage, and report the installed 2.9.6 parser limitation truthfully instead
of broadening the grant or making a runtime-specific success assertion.

The first native `lykn plugin create` smoke run with a comma/space/Unicode
parent exited 1 with `error: Empty path is not allowed`; no raw log was
captured. The next ASCII-parent process run exited 1 with a missing embedded
`templates/gitignore` resource because the host bundle had stored it under
`.gitignore`. After correcting that resource key, the ASCII-parent process
create exited 0 and printed the created destination, but the generated
`packages/basic-tool/cli.lykn` then failed its first `lykn build` with
`unterminated list at 13:1`. This template's `_main` async form lacked a
closing delimiter. Those process/build observations are separate from the
embedded CLI-source check above; each is an original tool-output receipt, not a
separate raw log.

The current comma-scope disposition is preserved in planning commit
`23736210`: it supersedes the original positive comma-path promise only for
this selected runtime limitation, keeps the 2.3.1 compatibility floor,
`--no-config`, and documented exact doubled-comma scope, and leaves positive
space/Unicode creation required. The original issued prompt was not edited and
the correction count remains 0/5. A new tool-captured version receipt is
`target/lykn/arc03-s01/deno-version-corroboration.log`; the focused exact-scope
control is `target/lykn/arc03-s01/deno-comma-permission-corroboration.log`
(Deno exits 1 with the same error). The comma destination parent was inspected
afterward and was empty, so that control did not create a project.

The final focused invocation
`cargo test -p lykn-cli --test plugin_create -- --nocapture` exited 0 with 4
passed, 0 failed, 0 ignored, and 0 filtered in 1.73s; its first passing full
target log is `target/lykn/arc03-s01/focused-plugin-create-final.log`. The
Unicode/space parent completed create, build, test, asset-backed run, and
inspect. The separate direct public-name predicate test rejects decoded LF,
CR, and CRLF; direct generator input `bad!` is rejected before destination
creation. The partial-output test deliberately denied only the later `test`
directory and observed a nonzero named partial-output error with the earlier
owned directories retained. These are local doer observations only; CDC still
owns independent review and all ledger rows remain open.

## Final source-candidate checks

The final-source focused target supersedes the earlier intermediate 4-test
receipt above: `cargo test -p lykn-cli --test plugin_create -- --nocapture`
exited 0 with 5 passed, 0 failed, ignored, or filtered in 2.56s. Its captured
log is `target/lykn/arc03-s01/focused-plugin-create-final-source.log`. It
includes the copied executable outside the checkout and an empty invocation
directory, the current 5-case Rust harness, and the starter DSL's named result
`ok | 4 passed | 0 failed`; it also exercises default and nested-relative
destination resolution, file/directory/dangling-symlink preservation, exact
JSON inspection, source and compiled CLI behavior, denied asset read, and
source plus staged `dist` asset execution.

Existing plugin/scaffold regressions exited 0: `cargo test -p lykn-cli --test
scaffold_runway --test plugins_executable --test plugins_lifecycle --test
plugins_project`, totaling 18 passed (1 + 4 + 5 + 8), no failures; captured at
`target/lykn/arc03-s01/focused-regressions.log`. The first Clippy run reported
one `redundant_closure` in `scaffold.rs`; after replacing it with the variant
constructor, `cargo fmt --all -- --check` and
`cargo clippy -p lykn-cli --all-targets -- -D warnings` exited 0 with no
warnings (`clippy-candidate.log`). `cargo build -p lykn-cli` also exited 0
(`build-final.log`).

The current direct native Lykn source checks exited 0: `lykn check` accepted
the three bundled `.lykn` files plus template copies, and `lykn lint` reported
no findings in six files. Their exact receipts are
`target/lykn/arc03-s01/lykn-check-candidate.log` and
`target/lykn/arc03-s01/lykn-lint-candidate.log`; generated-child lint is also
asserted in the focused process test. An earlier mistaken `lykn check` command
passed a directory where file paths were required and exited 1 with
`Is a directory`; the subsequent named-file checks above passed. The current
source run adds the bare package import alias to built `mod.js` alongside the
slash-prefix mapping and the starter test imports through that bare alias. The
creation success message prints the destination, the ordinary build/test/dist
next steps, and README guidance on stdout; operational/input errors remain on
stderr.

Still open at this point: the first unchanged canonical `NO_COLOR=1 make
check`, package-inclusion inventory, committed-HEAD citation check, and
independent CDC review. The canonical gate has not yet been run on this source
candidate, and all nine acceptance rows remain open pending review.

## Corrected public bundled-build fixture

CDC identified that the earlier passing 5-case log above used a private
compile-and-copy helper that stripped `.tmpl` from the template filenames.
That did not verify the delivered provider layout and is not evidence for
ordinary bundled assets. The test harness now copies the bundled provider
tree while excluding `target`, `.git`, and `node_modules`, invokes ordinary
`lykn build` from that copied project, asserts that `mod.js`, `cli.js`, and
the three `.lykn.tmpl` assets exist in `target/lykn/build/plugin-create/`,
and runs the direct generator controls against that actual build. The public
name-check fixture alone is separately compiled beside the built module.

After this correction, the first `cargo test -p lykn-cli --test plugin_create
-- --nocapture` invocation exited 0: 5 passed, 0 failed, 0 ignored, 0
measured, 0 filtered, in 2.42s. The tool output showed the ordinary generated
DSL run's four named cases and `ok | 4 passed | 0 failed`; the cold fixture
fetched `@lykn/lang@0.5.2` and `@std/assert@1.0.19`. This is a tool-output
receipt, not a separately captured raw log. Current direct `lykn check` on
the three bundled `.lykn` sources accepted 4, 8, and 3 top-level expressions;
direct `lykn lint` found no findings in those three files. `cargo fmt
--all -- --check` and `cargo clippy -p lykn-cli --all-targets -- -D warnings`
both exited 0 with no warnings. These latest checks supersede the stale
template-copy applicability described earlier, without deleting that history.

## Committed candidate validation

Candidate `2f1f4ffb33035bfc453581acb3b18b833cb8a931` is on
`codex/cli-plugins-scaffolder`; the source worktree was clean after the
commit. The unchanged canonical invocation `env NO_COLOR=1 make check`
exited 0. Its first captured output is
`target/lykn/arc03-s01/make-check-2f1f4ffb.log`: 49 Rust test-result records
sum to 1,888 passed, 0 failed; Lykn reports 1,578 passed across 67 steps,
and documentation reports 482 passed. The log contains no warning lines and
ends with `All checks passed (build + lint + test)`.

On the same committed HEAD, `make check-cited-paths` exited 0: 64 documents
and 601 historical citations accepted. `cargo package -p lykn-cli --list`
exited 0 and included the complete `bundled/plugin-create/` project, all
template assets including `.lykn.tmpl`, the name-check fixture, and
`src/plugins/scaffold.rs`. These two command results are tool-output
receipts; the canonical make-check output is the captured log above. CDC
independent review and disposition remain outstanding; all S01 rows are
still open from the CC side.

## Correction01 intake and contract readback

For preserved correction01/5, I revalidated clean source HEAD
`2f1f4ffb33035bfc453581acb3b18b833cb8a931` on
`codex/cli-plugins-scaffolder`; CDC owns planning and this source/index lease
is exclusive to CC. Before edits I read the complete canonical correction
prompt, current slice plan/ledger, CDC Review01, original issued prompt and
current Arc03 contract. The candidate remains unaccepted; initial focused and
full-gate observations above remain tied to that candidate.

The relevant authoring rule was rechecked in source `skills/lykn/SKILL.md`
around DD-50 Rule 5 (line599) and the complete `if / ?` section of
`docs/guides/00-lykn-surface-forms.md` (lines929–970): use `?` in expression
position and `if` in statement position. No statement-position branches need
mechanical rewriting. The earlier guide09-first, philosophy, guide03/07 and
other routed reads/chronology are preserved in the intake above.

The complete correction recipe calls for: a real valid, LF, CR and CRLF
predicate population with every result asserted plus native CLI malformed
argument/no-write controls; generated ignore rules that retain author-owned
`deno.lock` and `lykn.plugins.lock.json` while ignoring target and
project.local.json; a child README limited to its actual test-command,
inspect/help and build/test/dist workflow; a canonical provider README and
first-party Apache-2.0 license; precise guide15 destination and Deno2.9.6
comma-limitation wording; expression-position conditional correction; and
actual DENO_DIR inventory immediately around cold creation plus inspection of
the complete native argument tail. Existing command, exact-grant, source-only,
partial-output and comma-limitation contracts remain unchanged.

Source inspection before this correction: `tests/name-check.lykn` reads only
`Deno.args[0]`, though the native test supplies three terminal-control values;
the template `.gitignore` ignores both lock files and lacks
`project.local.json`; the child README advertises a recursive `create` action
that its CLI does not implement; ordinary reference README/LICENSE do not
exist; guide15 claims no project remains after a failed acquisition; and the
three value-returning conditionals are in `mod.lykn::render-template`,
`cli.lykn::_create` parent, and the child CLI's `context` binding. The authored
greeting asset bytes are `Hello,\n`; the CLI trims the line ending and the
library inserts spacing, yielding the visible `NAME: Hello, Ada!` contract.
Existing Deno2.9.6 comma startup failure remains a limitation, not a successful
create. No source edit preceded this readback.

## Correction01 execution and candidate

The first captured correction attempt,
`focused-plugin-create-correction01-first.log`, exited101 with 0/5 cases
passing. Rewriting `render-template` as `? condition value (throw ...)`
generated invalid JavaScript because `throw` is not a ternary expression;
Deno reported `SyntaxError: Expression expected` at embedded `mod.js:20`.
The next captured attempt,
`focused-plugin-create-correction01-second.log`, also exited101 with 0/5;
after that throw-arm was changed to a guard, a statement-only `(block ...)`
could not produce the function's declared string return. The final Lykn
function uses a statement-position early `if` guard and the following tail
string expression, following the source guide's guard-clause example.

One direct command passed `package-cli.lykn.tmpl` to `lykn lint`; the command
correctly exited2 with `not a .lykn file`. No source change followed from that
command error. Subsequent named-file `lykn check` and `lykn lint` covered only
the three actual `.lykn` sources and passed (4/8/3 top-level expressions; no
findings).

The final focused command was `cargo test -p lykn-cli --test plugin_create --
--nocapture`, captured at
`target/lykn/arc03-s01/focused-plugin-create-correction01-exact-scope.log`:
exit0, 5 passed, 0 failed/ignored/measured/filtered, 2.20s. The complete
actual bundled binary fixture starts with an empty DENO_DIR inventory, records
the immediately-after-create local analysis/cache entries, and observes no
`Download https://` during create. Later DSL test resolution creates the real
`deno.lock`; the generated `.gitignore` keeps that and future consumer plugin
locks trackable while ignoring `/target/` and `/project.local.json`. Four named
DSL cases pass. The predicate checks each value in a separate public Lykn
process (valid name returns1; LF, CR, CRLF each return0), with native malformed
CLI/no-write cases and the direct ordinary-generator invalid-name/no-write
case kept separate. Inspect returns exact tail
`["inspect", "", "two words", "λ", "--frozen=false"]` with null context.
The ordinary reference README command is also exercised through `lykn run`
against the built bundled CLI with template read access and write access only
to the exact new `examples/ordinary-tool` destination; that source-only child
contains project.json and LICENSE.

Candidate `edc54b6d141a5989a4a95a3fe8226579a1e7224c` is on the dedicated branch
and was clean at handback. The new canonical first-run log is
`target/lykn/arc03-s01/make-check-edc54b6d.log`: unchanged `env NO_COLOR=1
make check` exited0; 49 Rust test-result records sum to1,888 passed, Lykn is
1,578 passed across67 steps, and documentation is482 passed. There are no
warning lines; the log ends `All checks passed (build + lint + test)`. On this
HEAD, `cargo package -p lykn-cli --list` includes bundled README/LICENSE,
embedded modules/assets/templates/name fixture and `scaffold.rs`; the command
exited0. `make check-cited-paths` exited0: 64 documents and601 historical
citations accepted. Rust fmt, Clippy `-D warnings`, explicit source check and
lint passed. These remain CC observations until CDC reproduction; all nine
slice rows are open.

Fresh CDC review of `edc54b6d` found no new behavior finding. CDC identified
two small wording leftovers to carry into S02 guidance: guide15's opening
`bundled executable-plugin reference` phrasing, and the child README's mention
that inspect reads `LYKN` although the child only reads
`LYKN_PLUGIN_CONTEXT`. Per CDC instruction, neither prompted a late source
edit or a second C01 full-gate replay; preserve this candidate/gate identity.
