# Fresh independent Arc01 review — actual return

2026-12-08. Reviewer /root/cdc_arc01/fresh_arc01_review, requested approved
gpt-6.1-sol/high, fresh no-edit context. Requested settings do not establish
unreported backend identity. CDC records the returned findings/evidence below;
the reviewer made no source/index/planning writes.

**Verdict:** no actionable serious or correctness-grade finding in the reviewed
local assembly or proposed workflow. Suitable for concrete local Linux-witness
preparation and separate Operator approval. Arc01 is not closed: exact-candidate
Linux and final closure/retrospectives remain pending.

Verified throughout: clean source codex/cli-plugins-local at
dacb3a7968c367995a6ed15f0cfff75694019cb8; release/0.6.x unchanged82f1b65b.
Contract/packet/proposal/workflow anchor is planning
fcf0de52fe292a346fb0c74a8a5fa580c5c92059. Subsequent identified CDC planning
evidence and interim retrospectives did not change those reviewed bytes.

## Actual independent execution

Each command exited0, zero failed/ignored/filtered:

| Suffix after cargo test --locked --offline -p lykn-cli | Passed |
|---|---|
| --test plugins_lifecycle -- --nocapture | 5 |
| --test plugins_project --test plugins_executable -- --nocapture | 8+4 |
| --bin lykn --test run_permissions --test scaffold_runway | 207+16+1 |

git diff --check release/0.6.x..HEAD also passed. These executions reproduce
the real mixed catalogue/example/process boundary, both-adapter streaming,
group SIGINT cleanup/provider disappearance, child-only SIGTERM/named1,
provider ownership/config/lock/overlay versus poison consumer, explicit
permission contrasts, exports, refresh/failure/deletion/no-stale, numeric17/23,
static sentinel, parser escape and actual Clap suggestion controls.

The reviewer inspected CDC's original final gate log including selected plugin
binaries, JS1578/67, docs482 and successful conclusion. It did not independently
repeat make check, citations, actual PTY or Linux. Those counts/observations
remain attributed to CDC, not reviewer execution.

## Loaded extents and seven-row assessment

Complete: plugins.rs1–1535; executable integration1–463; project integration
1–658; lifecycle integration1–592; all eight Lykn fixtures; all eight delivered
example files; every baseline→candidate public-doc addition/changed main hunk.
Also inspected actual parser/RunRuntime/dispatch, config readers/root discovery,
cmd_build/dist::build_project, compile/copy/package traversal and runtime
helpers. Planning reads covered project/arc authority and ledgers, contract,
three child ledgers/CDC reviews/closing reports/intake and S02/S03 detailed
plans. Truncated required reads were recovered.

Source anchors reported: plugins.rs134/274 discovery;608 actual-host build /
provider config with consumer cwd;722/884/952 exports/lock/overlay; main.rs
462–488 clears both Clap external settings; lifecycle.rs286/310/365/397/502
integrated runtime witnesses.

| Arc row | Reviewer's independent assessment |
|---|---|
| A01-01 | Executable capability reproduced; child acceptance inspected. |
| A01-02 | Separate multi-file provider, refresh, broken-consumer independence/no-stale failures reproduced. |
| A01-03 | macOS automated lifecycle reproduced; CDC persistent-shell PTY evidence inspected, not executed by reviewer; Linux pending. |
| A01-04 | Mixed core/duplicate/error isolation reproduced including escape/invalid core args. |
| A01-05 | Context/host/cwd/tail, graph/config/lock and explicit permission contrasts reproduced. |
| A01-06 | Complete additions/examples inspected; scaffold/paired-example routes reproduced through integration tests; full/docs gate is CDC evidence. |
| A01-07 | Exact assembly/ownership and seven-row coverage inspected; final child/arc dispositions and retrospective completion remain CDC-owned pending Linux. |

## Workflow readiness

Complete proposal/workflow inspected with no actionable defect. Workflow blob
dba34ed44f355e09909e4f924b45b317c51e25c0 matches planningfcf0de52.
Actual github remote targets lykn-lang/lykn; exact validation-branch push
filter, read-only contents and credential-persistence opt-out are appropriate.
Full history supports the candidate-tree comparison; the one excluded path is
precisely the workflow. Product and workflow identities remain separate.

Owning Make prerequisites select unfiltered real lifecycle/native populations,
refresh artifacts and include canonical lint/build/JS/docs. Rust1.97.0 and
Deno2.9.6 match observed tools. All three existing workflows were inspected;
none adds another push-selected job for this proposed branch. GitHub's
[push-event contract](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#push)
permits unmerged push workflows; [checkout v5](https://github.com/actions/checkout/tree/v5)
documents full history and credential opt-out.

Effects accurately disclosed: source/history upload, Actions minutes,
action/tool/dependency downloads and existing Make provisioning. No deploy/
publish/cache/artifact-upload action or secret input. Failed installation/gate
prevents success; final tracked-file diff follows successful prior steps.
Ordinary Actions logs supply the witness. A successful exact-identity Ubuntu
run is still required; this review authorizes no push/CI and closes no Linux row.
