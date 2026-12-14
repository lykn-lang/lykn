# Arc07 integration and CI

2026-12-14. Root owns this record and remote/ref reconciliation. It records
observed actions; pending delivery and Linux evidence are not acceptance.

## Authority and reviewed local candidate

Duncan's standing instruction was: “Rebase onto the latest from GH, validate,
push to release/0.6.x, and monitor CI.” The current instruction explicitly
authorizes the whole Arc07 in Autonomous Mode, retaining check/compile/run as
core and native Rust shipped providers. Root applies the standing delivery
instruction to this finite reviewed Arc07 payload. Contributors have no remote
authority. This does not carry an old witness retry budget, authorize later
arcs, registry publication, workflow/tool/permission changes, force pushes or
merge commits.

The current source candidate is
`af817e59f5b04f3d7eb35d8da866ac5ff46b3009`, tree
`84a01a9881e323b6284004a676557cbb6a612e9c`, on dedicated
`codex/cli-command-catalogue` in the attached cli-plugin-onboarding/lang
checkout. Its baseline is `7a5db68775731931c081119860bc5557715a4cdc`.
The three commits implement S01, its test-import correction, and S02. Root
reviewed the source changes; CDC reproduced the affected checks. Actual S02
full `make check` exited 0 (author session40964); its complete output is in
[the S02 raw](../slice02-native-fmt/artifacts/make-check.raw). Root inspected
the actual Rust109/266/1300 summaries, normal1730/76 and docs485/footer;
documentation extraction reports15 skipped blocks, not additional executed
tests. Independent CDC selected12 tests passed with native command exits0.

The source workflow at that exact candidate is unchanged and triggers on a
normal release push. Root read its complete contents: six Ubuntu jobs, Lint;
Rust + JS + lykn tests; Documentation tests; Layer 2: Rust integration tests;
Bundle size check (DD-37); Publishing pipeline tests. The existing ignored Rust
integration gate remains enabled. No new workflow or Linux environment is
introduced. The successful Linux non-UTF8 cwd/operand/root-help case must appear
in actual current CI evidence before acceptance; macOS cannot supply it.

At this entry no source push has occurred. Final independent composition review,
fresh ref reconciliation, linear integration, remote CI and final acceptance
remain outstanding.

## Planning reconciliation observed

With all writers returned, root fetched GitHub and preserved local planning
`e466a5050c987765fcf8402b8621b77042b9387e` under
`backup/planning-before-arc07-e466a505`. Normal rebase onto
`a324cfa2f5ba639b4fde8c780cbb6c4900fb2572` exited0, yielding
`c7bc8bcc7613865dad05ca5a4f7f792a19e91053`. The two skipped S10 commits were
already represented remotely; all six own commits had equal range-diff patches.
The entire tracked tree compared equal before/after (native diff0), and both
preexisting S04 prestates and all untracked S02 execution/raw evidence remained
present. Source GH/local release both remained at the baseline; no source ref
was changed by this planning rebase.

## Source transport observed

Final independent composition returned pre-transport PASS with no blocking
source finding; [the frozen review](final-composition-review.md) retains Linux
and closing holds. Immediately before integration root fetched again (native0):
GitHub and canonical local release were still
`7a5db68775731931c081119860bc5557715a4cdc`; task HEAD was the reviewed
`af817e59f5b04f3d7eb35d8da866ac5ff46b3009`; both source checkouts were clean.
The three-commit span contains no merges. Workflow, Makefile and Cargo.lock
compare unchanged between baseline and candidate (native diff0).

`git merge --ff-only af817e59f5b04f3d7eb35d8da866ac5ff46b3009` in the canonical
0.6.x checkout exited0 and fast-forwarded all ten intended paths.
`git push github af817e59f5b04f3d7eb35d8da866ac5ff46b3009:refs/heads/release/0.6.x`
then exited0, reporting the normal remote advance7a5→af817. No force push,
merge commit, source rewrite or workflow change occurred.

The resulting [CI run49406634392](https://github.com/lykn-lang/lykn/actions/runs/49406634392)
reports exact head `af817e59f5b04f3d7eb35d8da866ac5ff46b3009`, CI workflow,
in progress. Initial complete native `gh run view` lists all six expected jobs:
tests152070440994, bundle152070441485, docs152070441503,
publishing152070441507, lint152070441565, Rust integration152070441660.
The first view reports bundle success20s and the other five in progress.
This initial observation is not final CI or Linux acceptance.

## Completed Ubuntu evidence

The same run completed **success, six jobs out of six** at exact source
`af817e59f5b04f3d7eb35d8da866ac5ff46b3009`. Complete native `gh run view`
returned0 and reported:

| Job | Result | Duration |
|---|---|---|
|Rust + JS + lykn tests|success|3m37s|
|Bundle size check (DD-37)|success|20s|
|Documentation tests|success|1m8s|
|Publishing pipeline tests|success|1m44s|
|Lint|success|41s|
|Layer 2: Rust integration tests|success|2m9s|

Root saved the complete native [run metadata](ci-run-49406634392.json),
including exact head, all six jobs and their steps, with direct `gh run view
--json` redirection (native0). Root downloaded the official **complete**
[run log archive](ci-run-49406634392-logs.zip) through `gh api .../logs`
(native0), inspected all73 safe member names, and extracted it to
`/private/tmp/lykn-arc07-ci-49406634392` with native unzip0. The archive contains
2,749,860 uncompressed bytes. No shortened `gh --log` transcript substitutes for
the archive.

The normal job's `5_Rust + JS + lykn tests.txt` lines972–981 and the ignored
integration job's `0_Layer 2 Rust integration tests.txt` lines960–969 both show
**native_fmt5/5, zero failed/ignored/filtered**. In each, the named
`non_utf8_caller_and_operand_work_for_fmt_and_root_help` case passes alongside
the common raw-operand/native-I/O case, copied-binary preview, mode/precedence
and failure cases. This is actual successful Linux filesystem evidence for the
case that Darwin could not construct. The integration metadata also confirms
the unchanged `cargo test --workspace --all-features -- --include-ignored` step
completed successfully. No rerun or CI amendment was needed.

SHA256:

- Official ZIP: `1c2ef72504ea27253968baf7bfa1f5f4703e21f3ec030a2eba1e648044f8aed4`.
- Complete metadata: `3c08946ccb18e6f525c54d352b3927e3a33cd7c1cc01381e90321d4de44b6a23`.

The sole final verifier now has these actual records for independent final
platform/delivery disposition. CDC owns S02/arc closing, retrospectives and
parent reconciliation; this root receipt itself does not close their ledgers.

## Canonical usable-binary endpoint

CDC identified that the canonical release checkout's ignored `bin/lykn` still
predated Arc07 even though its source had fast-forwarded. Root did not call the
old executable delivered. At exact sourceaf817, root ran the **existing,
unchanged** `make fresh-artifacts` in
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, with complete direct output in
[release-fresh-artifacts.raw](release-fresh-artifacts.raw). Initial native
exec returned session51735; its final original poll object was:

```json
{"chunk_id":"3f6009","wall_time_seconds":0.000019541,"exit_code":0,"original_token_count":0,"output":""}
```

The actual output shows the optimized Rust build completed and successful builds
of lang/browser/testing/htmx/consl into the canonical `target/lykn/build/`.
The unchanged Make target performs the remove-then-copy installation; matching
binary hashes below confirm its result. The output ends `Test artifacts fresh`.
This was usable-source-home delivery, not another full validation gate.
The canonical source remained clean and ataf817 before/after.

From that canonical cwd, root then ran two direct commands, each native exit0:

- `/usr/bin/env -u FORCE_COLOR PATH= NO_COLOR=1 ./bin/lykn --help`, captured in
  [release-help.raw](release-help.raw). It shows the standard header/options and
  one alphabetical Commands section containing all15 expected roots, help
  included.
- `/usr/bin/env -u FORCE_COLOR PATH= NO_COLOR=1 ./bin/lykn fmt /private/tmp/lykn-arc07-delivery-smoke.lykn`,
  captured in [release-fmt.raw](release-fmt.raw). The literal Surface fixture
  `(bind  delivered   7)` produced exactly `(bind delivered 7)` plus newline.

These were real canonical installed-binary invocations with empty PATH, no
Deno lookup and no source edits. Both `bin/lykn` and its freshly compiled
`target/release/lykn` have SHA256
`b54f849b63fafad35cba68755b1eec2bdaf2cc51c4c56e466da9cbe7423df3a3`.
Root's canonical build/output lease is now returned; no process remains active.
Final verifier and CDC receive these actual receipts for terminal delivery
disposition and finite closure.

## Terminal delivery disposition

The sole final reviewer independently inspected complete metadata/archive,
both Linux physical-path runs, the canonical refresh and all three endpoint
raws, and returned **product/composition/platform/delivery PASS**. Its frozen
[terminal receipt](final-composition-review.md#terminal-usable-endpoint-receipt--2026-12-14)
resolves the stale-bin hold while preserving the original hold and evidence.
No source finding remains. CDC now owns final S02/Arc07 close and parent rows;
human UAT, book rewriting and Arc08+ remain held/outside this delivery.

Root's last pre-receipt-commit fetch exited0: local/GitHub release and task all
remain exactlyaf817; GitHub planning is
`a324cfa2f5ba639b4fde8c780cbb6c4900fb2572`, ancestor of current local planning
`95a96f696db9f59b6c58729f99f39cfc522e102d`. No reconciliation or source rerun is
needed for this unchanged candidate. Root will commit only its six receipt
paths; CDC retains its canonical closing paths and both S04 prestates remain
untouched.
