# Arc06 S01 CC closing report

## CDC final disposition — 2026-12-14

**Accepted10/10 at source7d/book2f.** [Final verification](cdc-verification.md#final-technical-closure)
and [ledger](ledger.md) reconcile the original ten criteria, original local
controls, preserved frontend/host attribution, fresh affected30 and exact-product
Ubuntu49233551524. Current Mac/book/render success outputs retain the missing
author scalar qualification. [Retrospective supplement](retrospective.md#final-closure-supplement)
records the final learning; root owns local FF/delivery. Rolling/human acceptance
remains open. The doer report and earlier proposed/held statuses below are
historical, not rewritten as an earlier acceptance.

CDC archive annotation,2026-12-12: this returned doer record preserves original
S01/02 checkpoints and9-row proposals.02 original8bc is locally archived;
root's message-only correction317ea has identical treee70a0251de45bf29d704ce0e3db1180068fb665c.
No retroactive trailer or helper-language compliance is inferred. Current03
handoff has original9 plus user-originated10, all open, and remains unaccepted.

Status: implementation candidate; returned to CDC for independent review.
Author: `/root/cdc_arc06/cc_arc06_s01`. This is a doer-authored proposed row
walk, not acceptance. All nine canonical ledger rows remain open until CDC and
independent review disposition them.

## Candidate and ownership return

- Source lease: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`, branch `codex/cli-plugin-onboarding`, based on `08a20a1aa6da782d01c17244377a4d8a60f3e698`. The returned implementation candidate is `b76773e5f0f8adf1b13ca68b7107362362904d75`; its earlier commit receipt remains part of the history.
- Source files changed: `crates/lykn-cli/src/plugins/onboarding.rs` (new), `crates/lykn-cli/src/plugins.rs`, `crates/lykn-cli/src/dist.rs`, `crates/lykn-cli/src/main.rs`, `crates/lykn-cli/tests/plugins_add.rs` (new), `docs/guides/15-lykn-cli.md`, and `examples/plugins/README.md`. No manifest, feature, dependency, source metadata version, or catalogue version change.
- Delegated process record: [`artifacts/cc-execution.md`](artifacts/cc-execution.md). No other planning file was edited. CDC retains the canonical plan/ledger, independent review, and commit of these delegated records.
- Refinement in force: `cc-prompt-iteration01.md` at planning `bb4c6de8e25249c077cc8d24924edd179d2e47b3`; initial prompt `cc-prompt.md` at `925f02a9` is preserved. Source was clean before edits; executed corrections remain `0/5`.
- Contract boundary: generated local records include optional `buildPolicy:"existing"`; omission keeps legacy auto-build. The provider grammar gains that field while metadata and catalogue version remain v1. Add and existing-policy invoke never build implicitly. Ordered complete-manifest editing preserves exact `i64`/`u64`, rejects duplicate keys and all `f64`/decimal/exponent/negative-zero/out-of-range numeric input unchanged, and leaves marker-like keys ordinary. No arbitrary-JSON claim. User-visible refusal and A06-UAT-01 debt are in help and maintained guidance.
- Native verification ran on macOS. No real Linux witness is available; platform parity is not claimed.

## Proposed dispositions by canonical row

| Row | CC proposed disposition | Candidate evidence | Remaining limit / CDC disposition |
|---|---|---|---|
| A06-S01-01 | Proposed complete | `plugins_add::public_create_build_test_dist_add_and_nested_consumer_invocation` passes through public provider create/build/test/dist, separate consumer creation, add/list/invoke from nested cwd, distinctive asset/output, argv/context/native executable checks, and byte-no-op repeat. | Independent reviewer reproduction still required; Linux witness absent. |
| A06-S01-02 | Proposed complete | Static candidate enumeration and exact package/export selector paths; `plugins_add::add_does_not_run_or_build_unbuilt_provider_and_legacy_policy_stays_opt_in` inserts a harmless top-level exit marker, proves add and prebuild invoke do not execute/build, then author build runs it; ambiguity controls pass. | Independent review of source admission and non-execution evidence. |
| A06-S01-03 | Proposed complete | CLI reserves actual root command names dynamically; invalid core name and occupied/conflicting claims fail unchanged; existing adapter suites and `plugins_add::explicit_selectors_names_and_grants_reject_conflicts_without_editing` pass. The source inventory found 14 root names and no alias attributes. | CDC/reviewer should verify collision coverage against the runtime command table. |
| A06-S01-04 | Proposed complete within refinement01 | Ordered full manifest editor, nested decoy preservation, exact `i64::MIN`, `i64::MAX`, `u64::MAX`, marker-like object keys, duplicate-key rejection, six numeric refusal cases, dry-run/no-op byte and temp assertions all pass through public process tests. | Explicit numeric refusal boundary remains A06-UAT-01 UX debt; do not treat as arbitrary-JSON preservation. Independent review required. |
| A06-S01-05 | Proposed complete | Five onboarding unit tests cover precommit write/temp/rename failures, competing manifest edit, owned temp cleanup, symlink/read-only refusal, and accurate committed parent-sync failure. | Independent review of race/transaction limits and platform specifics. |
| A06-S01-06 | Proposed partial | Default registration visibly grants only the two context env vars and exact declared asset files; actual asset read/context success passes. Invalid broad/wildcard grants reject unchanged, and valid bounded explicit grants persist. Comma asset path is rejected rather than broadened. | No focused actual runtime-denial witness for undeclared read/env/write/net was added to this slice. Keep open for the negative-control scope and reviewer judgment. |
| A06-S01-07 | Proposed partial | Space/Unicode provider and consumer paths, nested invocation cwd, native argv/status/context, unbuilt registration and author-build recovery pass. Comma path refusal preserves config/cache. | A separate broken-consumer-build control was not added; known Deno comma-path constraint remains. Linux witness absent. |
| A06-S01-08 | Proposed partial | Maintained CLI guide and examples README document add workflow, selector/build/policy/grant/numeric limits and preserve manual legacy registration. Focused plugin regression matrix passes 56/56. | Mandatory `make check` is not green: after fixing two clippy findings in attempt one, attempt two stopped at existing `scaffold_runway::fresh_scaffold_supports_local_bin_tests_nested_build_and_source_run` with a macro file-URL `%20` path failure. Exact failure reproduced on immutable old host against same normally generated spaced-path fixture. Root-cause packet identifies path conversion sites in `lykn-lang`; no out-of-scope fix was made. Full gate remains failed and CDC must disposition. |
| A06-S01-09 | Open | This report and execution evidence are prepared for review. | Independent exact-candidate row walk, own process witness, canonical close/retrospective and all unresolved platform/gate dispositions remain outstanding. |

## Verification receipts

- `cargo fmt --all -- --check`: pass.
- `cargo check -p lykn-cli`: pass after initial compile correction.
- `cargo test -p lykn-cli --bin lykn plugins::onboarding::tests`: 5 passed, 0 failed (233 filtered).
- `cargo test -p lykn-cli --test plugins_add -- --nocapture`: 7 passed, 0 failed, 0 ignored.
- Eight focused plugin integration binaries (`plugin_create`, `plugins_add`, `plugins_executable`, `plugins_lifecycle`, `plugins_local_override`, `plugins_package`, `plugins_package_dist`, `plugins_project`): 56 passed, 0 failed, 0 ignored. Repeated in full-check attempt two with the same per-suite populations 8/7/4/5/15/1/8/8.
- First `make check`: dependency/cited-path/release-build steps passed; clippy failed with two findings (argument count and collapsible conditional). Both were corrected without suppressions.
- Second `make check`: dependency, cited paths, release build, clippy, formatting, Lykn syntax/lint, refreshed artifacts, Rust unit suite 239/239 and preceding integration suites passed. It failed at `scaffold_runway::fresh_scaffold_supports_local_bin_tests_nested_build_and_source_run` with `import-macros: no macro entry found in /Users/oubiwann/Library/Application%20Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang/packages/testing`. Isolated exact rerun failed identically. Recreated `/private/tmp/arc06-scaffold-runway-control/runway-fixture` through public `./bin/lykn new`; on the same temp project/config/path, current and immutable old 0.6 binaries both returned exit 1 and the identical `%20` diagnostic. The old checkout was never mutated. The initial old-host control invocation with unsupported `--project` was retained and corrected to fixture cwd.
- Old-host plugin grammar control: immutable `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/bin/lykn`, SHA256 `a88fce5ae40c064a2789195ee2895232c8f6540ec992ec92f83bc83b2738dd0d`, version 0.6.0, HEAD `08a20a1aa6da782d01c17244377a4d8a60f3e698`; fixture `/private/tmp/arc06-old-host-control.iGw9cN/project.json`. Public `plugin list` exits 2 and reports unknown `buildPolicy`, but retains unrelated command; root help exits 0 and likewise retains unrelated entry.

## Blockers and handoff

CDC has the narrow macro-root-cause packet: URL `.pathname` retains percent escapes at `crates/lykn-lang/src/expander/env.rs:147–154`, `crates/lykn-lang/embedded/packages/lang/macro-imports-deno.js:277–286,297–299`, and `crates/lykn-lang/src/expander/pass0.rs:237–239`. Proposed focused delta is URL-aware file URL to native-path conversion with Rust/embedded-JS parity and encoded-space/`#`/`%`/Unicode controls. This lies outside my seven-file implementation and awaits CDC disposition; I did not change compiler code or weaken tests.

Returning the source/index/build lease to CDC/root for exact-candidate review, gate/root-cause disposition, Linux witness routing, and commit transport. No remote action, merge, publication, release, book edit, or acceptance was performed.

## Correction02 continuation (history retained)

CDC issued preserved `cc-prompt-iteration02.md` at planning75620f51 after root
authorized a bounded file-URL prerequisite and completion of existing runtime
permission/broken-consumer controls. This report's prior per-row partial
dispositions and failed `make check` receipts above remain the returned
candidate history; they are not rewritten as green or accepted. The original
seven-file implementation remains source commit b76773e5, clean at correction02
intake. Correction02 is now active as executed correction1/5; source editing had
not yet begun at this intake checkpoint. Its dedicated intake and exact URL/API,
lock/cache, scope-control and required-reading record is in
[`artifacts/cc-execution.md`](artifacts/cc-execution.md). Compiler changes and
retained-control additions will be committed as a follow-up candidate only after
the correction02 gates and normal cache behavior are dispositioned. All nine
rows remain open, and the Linux witness and independent review are still absent.

### Correction02 candidate and lease return

Correction02 source candidate is committed as
`8bc241889a667b2ef81713251a91c9415b927ace` on the authorized source branch.
The source worktree was clean immediately after the named-file commit. The
13-file candidate adds pinned `url2.5.9/std` conversion, the pinned
`@std/path@1.1.4` helper and source/embedded lock/config metadata, mirrored
source and embedded JS helper edits, and native plus public expander Lykn
fixture coverage. It does not alter cache readiness or runtime grant policy.

Correction02 focused evidence and exact failures are retained in
[`artifacts/cc-execution.md`](artifacts/cc-execution.md). On a fresh owned XDG
cache, the encoded URL public expander fixture passed1/1, pass0 decoding and
malformed/NUL controls passed2/2, and the native Deno resolver test passed1/1.
Both compiler helper files pass frozen-lockfile `deno check`; `cargo check`,
`cargo fmt --all -- --check`, and `git diff --check` pass. The public local
source compiler Lykn fixture passed `lykn test --compile-only` after replacing
an invalid bare helper alias with the pinned direct JSR import. The old owned
cache control still fails1/1 with a closed Deno subprocess because readiness
checks metadata existence but not bytes; no cache change was made pending the
separately preserved correction. The original scaffold test still fails on
the immutable published `@lykn/lang@0.5.2` compiler route; it is not claimed
fixed by this local candidate. A single inline JS probing command was run and
is explicitly retained as a process deviation in the execution artifact; it
is excluded from compliant proof. Deno formatter check also returned nonzero
because it would reformat hundreds of unrelated preexisting lines in both
mirrored helpers; no formatting churn was applied.

This is a partial candidate only. Runtime denial witnesses, broken-consumer
build control, complete collision inventory, normal stale-cache recovery, the
mandatory full `make check`, independent review, and Linux witness remain open.
All nine acceptance rows remain open and CDC/root retain disposition and
acceptance authority. Source/index/build lease returned to CDC/root at clean
candidate `8bc241889a667b2ef81713251a91c9415b927ace`. No remote action, merge,
publication, release, or acceptance was performed.

## Correction03 candidate handoff (supersedes prior candidate status only)

Correction03 was issued at planning `69830be8`. Its exact named-file candidate
is `5083dadb7013223286f503fbeef32e02cb570818` on
`codex/cli-plugin-onboarding`, parent `317ea793ee1f41eb1b0ddada005693be7753e00e`.
The source tree is clean after the commit and required gate. The actual commit
body was inspected and has adjacent Codex/Billo AI coauthor trailers in one
paragraph. The detailed reads, failed/retried attempts, focused receipts,
cache evidence and full gate log location are in
[`artifacts/cc-execution.md`](artifacts/cc-execution.md).

The unchanged `make check` passed at this exact candidate: release build,
clippy, formatting, Lykn syntax/lint (195 files), Rust test suites, Lykn tests
(1,578 passed across67 steps), documentation tests (482 passed), and final
`All checks passed (build + lint + test)`. The full output is retained at
`/private/tmp/arc06-s01-make-check-5083dadb.log`. This does not erase the
historical immutable published-compiler scaffold failure from the earlier
candidate, and does not establish a Linux witness or independent acceptance.

### Correction03 proposed row walk

| Row | CC proposed state | Current exact evidence | Remaining disposition |
|---|---|---|---|
| A06-S01-01 | Proposed complete, subject to review | Public provider lifecycle remains covered by the original onboarding controls; latest `plugins_add` run is10/10 and the original nested-consumer invocation remains in that set. | CDC identified alias-summary wording mismatch in current `onboarding.rs`: fallback summary still uses package basename instead of selected `NAME`. Leave row open pending the issued correction/review. |
| A06-S01-02 | Proposed complete | Public add and prebuild invocation do not run/build provider; broken consumer manual build fails while add/invoke succeed without producing `broken/mod.js`. `plugins_add`10/10. | Independent review of no-execution scope. |
| A06-S01-03 | Proposed complete | Actual Clap command names, aliases and synthetic `help` population test1/1; collision/refusal controls remain in `plugins_add`10/10. | Independent review. |
| A06-S01-04 | Proposed complete within explicit numeric boundary | Ordered editor and public process cases preserve supported integers/marker-like ordinary keys, reject duplicates and unsupported numeric forms unchanged; `plugins::onboarding::tests`5/5 and `plugins_add`10/10. | Numeric limits remain A06-UAT-01 debt; independent review. |
| A06-S01-05 | Proposed complete | Transaction tests cover precommit failure, competing edits, temp cleanup, symlink/read-only refusal and post-rename sync report; `plugins::onboarding::tests`5/5. | Independent review and platform scope. |
| A06-S01-06 | Proposed complete, subject to review | Public runtime actually denies ungranted read/env/write/net and accepts bounded explicit grants; denied net diagnostic is asserted using `Deno.listen`, while the earlier port9 safe-port result is retained as nonqualifying. `plugins_add`10/10. | Independent review of permission boundary. |
| A06-S01-07 | Proposed partial | Special-path source and embedded compiler controls pass; stale owned-cache recovery metadata matches current embedded files; broken-consumer add/invoke is covered; scaffold2/2 and bridge1/1. | CDC review found the bridge config exercises inline `imports` and `scopes` only; it does not exercise a separate external `importMap` file. The earlier execution note's claim to the contrary is a reporting error preserved in the correction record. External-map-file and old hosted-compiler path remain open; Linux witness absent. |
| A06-S01-08 | Proposed complete for local gate/docs | Older-host documentation corrected, selected plugin regression matrix passes, and unchanged `make check` passes at5083dad. | CDC alias-summary finding and independent/documentation review remain. |
| A06-S01-09 | Open | Candidate and detailed evidence returned to CDC. | Independent exact-candidate row walk, own process witness, canonical close/retrospective, and unresolved Linux/human disposition remain. |
| A06-S01-10 | Proposed partial | Canonical provider JS-emission witness1/1; same source/metadata in separate native/JS provider copies, public add, `buildPolicy:"existing"`, normal shared Rust host output. Existing selected JS bytes are compared from after-add to after-invoke. | CDC review found the earlier captured JS module values (`js_cli`/`js_mod`) are never compared, and the actual `runtime_before` snapshot follows add. The required before-add to after-invocation identity comparison is therefore absent. The earlier execution note's claim to the contrary is a preserved reporting error. Independent review remains; this is not whole-package JS build or byte parity. |

All10 canonical rows remain open until CDC and independent review disposition
them. The correction03 source/index/build lease is returned to CDC at clean
candidate `5083dadb7013223286f503fbeef32e02cb570818`. No remote action, merge,
publication, Linux success claim, or acceptance was performed.

CDC's post-commit immutable review also identified the two proof gaps recorded
as explicit corrections in `artifacts/cc-execution.md`: no external
`importMap`-file control, and no before-add JS output snapshot comparison.
Earlier doer claims remain visible as historical wording mistakes and are not
accepted as evidence. Source candidate stays clean at5083dad; no edits followed
the review.

## Correction04 candidate handoff (supersedes correction03 proposal only)

Correction04 source candidate is
`6bf3831deb9915df566fc5cdbc17f96b4f73d0fe` on
`codex/cli-plugin-onboarding`, parent
`5083dadb7013223286f503fbeef32e02cb570818`. Five named files changed, and the
source tree is clean. The actual raw commit body was inspected and contains
adjacent Codex/Billo AI coauthor trailers. Current package inventory passed
`cargo package -p lykn-cli --list`; it includes both private Lykn helper
payloads and the retained bundled generator's source/template files.

The unchanged `make check` passed at this exact committed candidate. It covers
the release build, clippy, formatting, Lykn syntax/lint (195 files), fresh
generated artifacts, Rust suites, Lykn tests (1,578 passed/0 failed across67
steps), docs tests (482/482) and final `All checks passed (build + lint +
test)`. Full output is retained at
`/private/tmp/arc06-s01-make-check-6bf3831d.log`. This remains doer evidence;
it is not Linux or independent acceptance.

### Correction04 proposed row walk

| Row | CC proposed state | Current candidate evidence | Remaining disposition |
|---|---|---|---|
| A06-S01-01 | Proposed complete | Validated selected `CommandName` now supplies fallback summary for both default and alias. Public alias dry-run, committed manifest, `plugin list`, root help, repeat-byte no-op and occupied-name refusal all assert the actual summary/name. | CDC and independent review. |
| A06-S01-02 | Proposed complete | Static add/invocation no-build controls and broken consumer manual-build failure followed by add/invoke without `mod.js` remain green in `plugins_add`10/10. | Independent non-execution review. |
| A06-S01-03 | Proposed complete | Actual Clap command names/aliases/synthetic-help unit1/1 and public collision/occupied selector controls remain in the current full gate. | Independent collision coverage review. |
| A06-S01-04 | Proposed complete within accepted integer boundary | Ordered editor public process and transaction controls remain: editor tests5/5, `plugins_add`10/10, unchanged full gate green. | A06-UAT-01 numeric limitation and independent review. |
| A06-S01-05 | Proposed complete | Precommit/competing edit/temp/symlink/read-only/post-rename reporting tests5/5 remain in the full green gate. | Independent review/platform limits. |
| A06-S01-06 | Proposed complete | Actual undeclared read/env/write/net denials and bounded scoped grant success remain covered by `plugins_add`10/10. | Independent permission-boundary review. |
| A06-S01-07 | Proposed complete for current-host path/error controls | External `importMap` file selects a scope-only macro alias despite conflicting consumer `astring`; current compiler emits expected JS and config/map/matching user-lock snapshots remain unchanged. Mapped target missing macro metadata fails cleanly through driver with no output; invalid map has source/alias/config context and no stack/output. Direct compiled-resolver test proves bare-alias child error JSON/status/no-stack only. | Product macro dispatch routes truly bare names through project.json before callback; direct resolver check is child-unit proof, not public bare-name routing. CDC/independent review and Linux remain. |
| A06-S01-08 | Proposed complete for current platform gate/docs | Maintained older-host wording/docs and package inventory pass; unchanged `make check` is green at6bf3831. | CDC/independent docs and platform review. |
| A06-S01-09 | Open | Candidate and detailed evidence returned for review. | Independent exact-candidate row walk, own process witness, canonical close/retrospective, Linux and human close remain. |
| A06-S01-10 | Proposed complete, bounded witness | Both current frontends emit the same canonical provider runtime source; complete JS `cli.js`/`mod.js` bytes are captured before add and compared after add, nested greeting/inspect/unknown invocations. Same Rust host checks asset greeting, inspect package+space/empty/Unicode/option-shaped argv, five context fields and unknown-action status2 in both lanes. JS module emission versus asset/layout staging is explicit. | Independent review; no whole-package JS-build or generated-byte equality claim. Existing separate status17 host proof is unchanged. |

Correction04 explicitly qualifies correction03's earlier external-map and
before-add snapshot statements as historical reporting errors; those original
lines remain, but are not accepted as evidence. Correction04 now supplies the
separate external map and true pre-add byte comparison. All10 canonical rows
remain open until CDC/independent review disposition them. Source/index/build
lease is returned at clean candidate
`6bf3831deb9915df566fc5cdbc17f96b4f73d0fe`. No remote action, merge,
publication, Linux success or acceptance was performed.
