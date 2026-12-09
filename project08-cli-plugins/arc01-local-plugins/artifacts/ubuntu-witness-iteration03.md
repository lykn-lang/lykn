# Ubuntu witness iteration03 — plain output prerequisite

## Bounded continuation authority — 2026-12-09

Root supplied this exact offered question:

> Approve pushing reviewed `322bc701` to `lykn-lang/lykn` and running Ubuntu, with up to three CI-only attempts from here on `codex/cli-plugins-linux-witness`? Product stays `dacb3a79`; the full gate, tools and permissions stay unchanged, and setup-only adjustments get fresh review before any push.

Verbatim Operator reply:

> Approved! Go ahead with up to three CI-only attempts, keeping the product code and full gate unchanged, and work through to Arc01 closure :-D

This explicitly authorizes up to THREE additional attempts from this point;
the two earlier failed runs remain historical and do not consume this new cap.
Before the next external action the counter is **0/3 consumed**. First action
is the exact reviewed322bc701c7f4cb17f88e8295b34f75f1d06a911a forward refspec
below. Further setup-only amendments require fresh independent review before
push; same-code retries also consume the cap. Product must remain exactdacb,
full make check/tool versions/read-only single Ubuntu job/permissions/product
equality/final tracked diff unchanged. No force/other refs/remotes, PR, merge,
publication, VM, new arc or substantive source repair is covered. Exhaustion
or changed product/gate/tools/permissions returns to the Operator.

Before action CDC revalidated clean taskdacb, release82, localvalidation322bc,
reviewed workflowblob36b08c7767bd0cab21359ca6c80de1a2f0d4f094 and expected
remote3037433b, github=git@github.com:lykn-lang/lykn.git. Planning was clean
49844a97. The preapproval statements below are historical and superseded only
by this bounded authority; Linux/closure rows remain open until actual success.

The exact forward push then exited0 (3037433b→322bc701), updating only the
named validation ref. **Attempt1/3 consumed;2/3 remain.** Immediate native gh
lookup had not indexed the run yet; no retry or other write followed.

## Actual bounded attempt1 result — success

[Run48240604239](https://github.com/lykn-lang/lykn/actions/runs/48240604239),
job148086429358, exacthead322bc701, completed success2026-12-09T06:05:04Z.
Canonical make check and final tracked diff pass; actual Linux plugin/full
populations are now witnessed. [Original evidence manifest](../slice03-local-lifecycle-and-composition/artifacts/evidence/ubuntu-48240604239/README.md)
retains complete raw log/metadata, hashes, exact populations, tools, warning
and15generator-skipped blocks. Product unchanged.1/3consumed,2unused; no
further attempt is needed or executed. S03/arc final acceptance is recorded
in their final independent verification/closing records; historical pending
statements below are preserved rather than treated as current conclusions.

No third push/job is authorized. Two exact approvals were consumed once each;
the original proposals, workflows, authorities and failures remain preserved.
Product stays clean `dacb3a7968c367995a6ed15f0cfff75694019cb8`; validation
branch/remote currently point to `3037433bdeb8702db65b0f03fd65a357be24f4de`.

## Second actual failure

[Run48236424655](https://github.com/lykn-lang/lykn/actions/runs/48236424655),
job148072564833, exact head3037433b, completed failure2026-12-09T05:31:15Z.
Original [metadata](../slice03-local-lifecycle-and-composition/artifacts/evidence/ubuntu-48236424655/run.json)
and [complete job log](../slice03-local-lifecycle-and-composition/artifacts/evidence/ubuntu-48236424655/job.raw)
are retained unchanged. The exact approved forward push exited0. Tool versions,
product equality and frozen graph preparation passed; the log shows the missing
internal/types.ts fetched. Ubuntu26.04.1/image20261129.15.1,
Rust1.97.0/Deno2.9.6 x86_64-unknown-linux-gnu match the first runner conditions.

Earlier Rust populations include99 CLI-library and207 binary tests passing.
M6's strict cached-only public child now exits0 with70 passed/0 failed. The
unchanged outer assertion at macro_dependencies.rs1161 demands literal
`ok | 70 passed | 0 failed`; Deno inserts ANSI between `ok` and the separator
under GitHub Actions. Thus macro_dependencies is13 passed/1 failed, Cargo101,
Make2. Plugin executable/project/lifecycle, permissions/scaffold, remaining
Rust, full JS and docs Linux populations remain unrun. Final tracked-file
verification is skipped. Provisioning cargo-binstall WARN about downloaded
cargo-outdatedv0.20.0 remains in the original log. No Linux success is claimed.

## Faithful local format comparison

Installed `deno --help` documents FORCE_COLOR and NO_COLOR. Using the same
product, pinned tools, unchanged M6/strict flags and prepared owned cache from
iteration02, CDC compared the following actual invocations. All used existing
LYKN_MACRO_DEPENDENCIES_EVIDENCE_DIR hooks, a new owned output directory per
condition, and this exact filtered command:

```sh
cargo test --locked --offline -p lykn-cli --test macro_dependencies m6_embedded_compiler_payload_matches_canonical_and_runs_from_cold_cache -- --exact --nocapture
```

Actual outer logs, strict-child command/config/status/streams and all14 payload
comparison receipts are retained in
[color-diagnosis](../slice03-local-lifecycle-and-composition/artifacts/evidence/ubuntu-48236424655/color-diagnosis/).
Generated JS and cache remain under ignored source target paths.

The shared explicit DENO_DIR was
`.worktrees/0.6.x/target/lykn/cdc-m6-ubuntu-48233617883/deno-cache`;
each evidence hook was `.worktrees/0.6.x/target/lykn/cdc-m6-ubuntu-48236424655/`
followed by `color-on`, `color-off`, `github-color` or `github-no-color`.
These intended tool settings were process-scoped; no HOME/global change.

1. Exploratory FORCE_COLOR=1 with NO_COLOR unset: outer101 at1150, inner37/33.
2. Exploratory FORCE_COLOR=1 plus NO_COLOR=1: same outer101/inner37/33.
   Explicit FORCE_COLOR colors nested console primitives in this runtime;
   NO_COLOR does not override it. These are overbroad probes and do not reproduce
   the actual CI failure, whose inner population is70/0. They remain visible.
3. Faithful GitHub condition: `env -u FORCE_COLOR -u NO_COLOR GITHUB_ACTIONS=true`
   plus the same owned DENO_DIR and evidence hook: outer101 at1161, inner70/0,
   ANSI summary. This reproduces the actual second CI failure.
4. Same GitHub condition with only `NO_COLOR=1` added: outer0,1 passed/0 failed/
   13 filtered; strict child0,70 passed/0 failed, plain summary. All14 payload
   comparisons retain canonical=embedded and canonical=materialized.

This supports ordinary Deno plain-output configuration, without changing or
weakening the assertion, cached-only check or test population. It is a bounded
macOS control, not proof of a Linux full gate. The new intended variable in the
faithful pair is NO_COLOR; source/cache/tools/GitHub flag are held fixed. No
additional replay is needed merely to export evidence.

## Minimal next delta and remaining debt

Iteration03 adds only `NO_COLOR: "1"` to the canonical make-check step's env.
Everything else remains byte-identical to iteration02: immutable product,
tool versions, frozen graph preparation, one read-only Ubuntu job and final
tracked-file check. No FORCE_COLOR override, source/test/lock edit, skip,
permission or dependency expansion. A forward local workflow-only commit
requires fresh same-model delta review, then a concrete Operator approval
packet; no further remote action is inferred.

The [late routed-guide audit](../slice03-local-lifecycle-and-composition/artifacts/guide-provenance-audit.md)
is complete and found no product change necessary. The original omission is
preserved. Ordinary main/release CI is not repaired by a validation-only YAML.
Its two observed M6 prerequisites are separately routed as D-2612-M6CI to
existing Project03 Arc02 maintenance intake, with no repair execution opened.
S03-07/09 and A01-03/07 stay open (25/27 child,5/7 arc done).

## Bounded older hosted-fixture applicability preflight

Root requested the exact two fcc786bf hosted-ci-repair fixtures be checked
before another proposal. Both current product files are byte-identical to
their already-repaired fcc786bf blobs, and release82 has those same blobs:
binding_scan_shadows_macros=e43dd547 and match_clause_validation=2ae3b58a.
Native Git diff fcc786bf→dacb for both paths is empty. The accepted patch was
already composed historically as e9eeee3d; no pending fix import is needed.

Binding scan already passed4/4 in the actual second Ubuntu log1052–1060.
Match-clause population remains unreached after M6, but its source already
uses LYKN_TEST_DENO or PATH, not the old hardcoded /opt/homebrew path. This is
source applicability evidence, not a new Linux runtime claim. The bounded
preflight found no outstanding version-applicable defect from those two old
fixes; no general CI audit or source modification followed.

## Exact prepared third approval packet

[Actual fresh return](fresh-review-followup02-return.md) found no actionable
finding on the output delta, guide provenance/disposition, maintenance routing
and exact older-fixture applicability. Local validation branch now points to
**322bc701c7f4cb17f88e8295b34f75f1d06a911a**, parent/current remote
**3037433bdeb8702db65b0f03fd65a357be24f4de**. Validation tree is
dc48be4e514413546170c8902ca99877577a3f55; reviewed workflow blob
36b08c7767bd0cab21359ca6c80de1a2f0d4f094 matches the artifact exactly.

Native proofs: parent ancestry exit0; excluded-workflow product diff empty
exit0; only .github/workflows/arc01-linux-witness.yml differs from product;
only two added env lines versus prior validation; actual contiguous trailers
verified; committed-HEAD citations64/601 pass. Task checkout restored clean
to codex/cli-plugins-local/dacb3a79, release82 unchanged. Read-only remote query
reports expected3037433b. No source/mac full suite repeated for unchanged code.

Exact proposed operation, **not executed**:

```sh
git push github 322bc701c7f4cb17f88e8295b34f75f1d06a911a:refs/heads/codex/cli-plugins-linux-witness
```

github remains git@github.com:lykn-lang/lykn.git. Effects: upload this one
forward workflow-only commit to the same validation ref and trigger one
additional read-only Ubuntu job, using the same pinned tools/locked graph
downloads/Actions minutes and unchanged canonical make check/final diff.
Only new effect is ordinary plain-output configuration during that gate.
No force, other ref/remote, source/test/lock change, PR, merge or publication.
Prior two failures remain visible; no third push/run authority exists yet.
S03-07/09 and A01-03/07 remain open pending actual successful Linux/closure.
