# Ubuntu witness iteration02 — exact amended run approved

## Second Operator authority — 2026-12-08

Before action, root supplied this verbatim approved question:

> Approve one further push of `3037433b` to `codex/cli-plugins-linux-witness` in `lykn-lang/lykn` and one Ubuntu job? The reviewed CI-only amendment prepares the locked assertion/type graph before the unchanged `make check`; product code and tests are identical.

Exact submitted answer:

> Approve amended push and run

Root attests the Operator explicitly submitted approval. This authorizes only
the exact3037433bdeb8702db65b0f03fd65a357be24f4de refspec below and one
additional Ubuntu job, not further repetition. CDC revalidated clean task
dacb3a79/release82, local validation3037433b with parenta0e0e559, reviewed
workflow bloba2059c3a, empty excluded-path product diff, clean planning3d81a511,
and github=git@github.com:lykn-lang/lykn.git. Native ls-remote still reports
expecteda0e0e559 before this record. No second push/run has happened yet.
The preapproval proposal below remains historical except that this narrow
submitted authority supersedes its no-second-approval statements.

The exact first approved push/job was executed once and failed. No second
push/run is authorized. Product remains clean taskdacb3a7968c367995a6ed15f0cfff75694019cb8;
no source/lock/test/dependency change or pending repair is imported. The
[first proposal/authority](ubuntu-witness-proposal.md) and original workflow
remain preserved. This proposal narrows the next attempt to one diagnosed CI
prerequisite plus truthful product identity recording.

## First actual run and remaining populations

[Run48233617883](https://github.com/lykn-lang/lykn/actions/runs/48233617883),
job148063236739, push head a0e0e559498f12d0d125e7184d320553e53a837f,
completed failure2026-12-09T05:09:10Z. Original metadata and full job output:
[run.json](../slice03-local-lifecycle-and-composition/artifacts/evidence/ubuntu-48233617883/run.json),
[job.raw](../slice03-local-lifecycle-and-composition/artifacts/evidence/ubuntu-48233617883/job.raw).
Native push exited0 and remote ref was independently verified; no retry, PR
or other ref write occurred.

Actual environment: Ubuntu26.04.1 LTS, ubuntu-26.04 image20261129.15.1,
Rust1.97.0, Deno2.9.6 x86_64-unknown-linux-gnu. Product-tree equality, setup,
dependency/citation/build/lint/format/syntax and earlier Rust binaries including
CLI-library99/binary207 passed. Existing macro_dependencies then reported
13 passed/1 failed/0 ignored/0 filtered. Failing M6's strict public child said
specifier https://jsr.io/@std/internal/1.0.12/types.ts was absent under
--cached-only; raw numeric stderr bytes are preserved verbatim in the log.
Cargo exited101 and Make exited2. The job's tracked-file verification was
skipped. Plugin executable/project/lifecycle, permissions/scaffold, remaining
Rust workspace, JS1578 and docs482 Linux populations were not reached. No
Linux plugin/full-gate success is claimed.

One provisioning warning is preserved: cargo-binstall WARN reported downloaded
cargo-outdated v0.20.0 from github.com. Setup's native actions also log their
own HOME/config handling; CDC authored no such helper or system-variable change.

## Owning source and prior ownership

Native Git diff exited0 comparing release82 to productdacb3a79 for Makefile,
macro_dependencies.rs, project.json/deno.lock, all seven selected M6 public
files, canonical packages/lang and embedded compiler payload. The failure
paths are unchanged by Arc01. M6's deno_cache_dir reads the ambient DENO_DIR;
the strict child at macro_dependencies.rs1133–1154 runs those seven files
with --cached-only and performs no dependency acquisition. 'Cold' is the owned
embedded compiler/XDG materialization, not a cold external Deno graph.

Bounded planning evidence already qualifies this: P03 Arc05 S03 closing-report
records intentionally warm shared DENO_DIR and no uncached JSR/network claim;
P03 Arc05 S08 initial CDC review records npm-only seeding failing @std/assert
metadata before a warm npm+remote cache worked. These are historical cache
limitations, not current Linux acceptance. The inspected hosted-ci-repair
fcc786bf changes only binding_scan_shadows_macros/match_clause_validation
fixtures and has no M6 cache repair; its planning record owns different
portable-path/shared-fixture failures. No pending code was consumed.

## Bounded local comparison and limits

Question: does the unchanged M6 strict child require the external assertion
graph, and can its precise locked type-inclusive preparation satisfy that
prerequisite without changing product/test/lock state? Decision: whether a
small CI setup amendment is warranted, rather than a compiler/test change.
This is recorded debugging evidence from the actual sequence, not a
preregistered study or a Linux reproduction.

Constants: productdacb3a79, macOS/Rust1.97.0/Deno2.9.6, existing filtered M6,
seven files,14 payload comparisons, strict cached-only flags and owned evidence
hook. Intended intervention: external @std/assert graph availability in one
new owned DENO_DIR. No HOME override, shared-cache copy, implicit grant or
product/test modification. M6 independently creates a new cold embedded/XDG
fixture each invocation. Stop condition was one cold run, one named graph
preparation and one unchanged test rerun; this sequence is complete.

Actual commands/results and receipts are in
[m6-diagnosis](../slice03-local-lifecycle-and-composition/artifacts/evidence/ubuntu-48233617883/m6-diagnosis/):

1. Existing filtered Cargo M6 with owned initially empty DENO_DIR and existing
   LYKN_MACRO_DEPENDENCIES_EVIDENCE_DIR: exit101,0 passed/1 failed/13 filtered.
   Embedded compilation/comparisons pass; strict child fails because
   https://jsr.io/@std/assert/meta.json is not cached. Exact before log and
   child command/config/status/stdout/stderr plus14 comparisons are retained.
2. `deno cache --check=all --frozen-lockfile --config project.json jsr:@std/assert`
   with that same owned DENO_DIR: exit0. Original log shows exactly two JSR
   packages @std/assert1.0.19 and @std/internal1.0.12, zero npm packages, and
   download of the exact missing internal/types.ts. No lock/source mutation.
3. Same filtered M6 and same DENO_DIR, fresh output-hook home, no test flag
   changes and sandboxed/offline Cargo: exit0,1 passed/13 filtered. Inner
   strict public child status0,70 passed/0 failed; all14 comparison receipts
   retain both canonical=embedded and canonical=materialized. Original after
   log, commands/config/status/streams and comparisons are retained.

Interpretation: the named type-inclusive locked graph is sufficient for this
unchanged local M6 after the cold control, and contains the exact missing Linux
file. This supports precise CI dependency acquisition before the cached-only
test. It does not establish Linux success or that a single type file alone is
sufficient. The local cold control lacked manifest metadata whereas the runner
was partially warm and lacked a transitive type; OS/cache/order differences
remain limits. The intervention includes the graph and Deno type/code cache,
not only one file. A real next Ubuntu canonical gate is still the decisive
external witness, and may expose another previously unrun failure.

## Minimal reviewable workflow delta

[Iteration02 workflow](arc01-linux-witness-iteration02.yml) preserves branch,
read-only permissions, tool versions, product equality, canonical make check
and final tracked-file check. It adds only the exact frozen @std/assert graph
preparation above. M6 remains --cached-only with all70 strict cases; no -A,
skip/no-check/frozen bypass, source repair or blanket-cache seeding is added.
The identity step records the literal product candidate instead of calling
HEAD^ a product parent, because a fast-forward amendment's parent is the prior
validation commit. Original first-run failure remains visible.

Fresh same-approved-model reviewer checks only this diagnosis/workflow delta.
After readiness, prepare a local fast-forward CI-only commit on the existing
validation branch, verify its only path differs from product and bytes equal
the reviewed artifact, restore task branch, then return exact SHA/refspec and
effects for explicit second push/job approval. No new model/scope question.

Additional effects versus the first proposal: one locked JSR graph download/
typecheck on the ephemeral runner. No new package declaration, lock mutation,
runtime permission, cache-upload action, dependency update, PR/merge/release or
later arc. If approved, one exact fast-forward update would trigger one new
Ubuntu job; no additional repetition is implied. S03-07/09 and A01-03/07 stay
open,25/27 child and5/7 arc rows done, retrospectives interim.

## Exact prepared second approval packet

[Fresh actual delta review](fresh-review-followup01-return.md) found no
actionable finding and independently checked source/lock/flags/effects and
the actual diagnostic receipts. Its reviewed workflow blob is
a2059c3a3442793a8c9d0cdb8c5f6ff00b10c732.

Local codex/cli-plugins-linux-witness now points to
**3037433bdeb8702db65b0f03fd65a357be24f4de**, parent
**a0e0e559498f12d0d125e7184d320553e53a837f**. This is a forward CI-only
commit, tree9dcafe1c0f3506f957b7db11fce3267dd3d867a7. Product stays
**dacb3a7968c367995a6ed15f0cfff75694019cb8**, tree4938be363c094e2c7665208454bed0505b3c1b5a.

Actual native proofs: old validation is an ancestor (exit0); excluded-workflow
product diff is empty (exit0); only .github/workflows/arc01-linux-witness.yml
differs; source workflow blob equals the reviewed artifact; actual two trailers
parse correctly; committed-HEAD citations64/601 pass. No source/mac suite was
replayed for unchanged product. Task checkout restored clean to its original
codex/cli-plugins-local/dacb3a79; release82 unchanged. Read-only ls-remote
still reports originala0e0e559, so the proposed change is a normal fast-forward.

Exact proposed operation, **not executed**:

```sh
git push github 3037433bdeb8702db65b0f03fd65a357be24f4de:refs/heads/codex/cli-plugins-linux-witness
```

github remains git@github.com:lykn-lang/lykn.git. This would update only the
existing validation ref and trigger one additional Ubuntu job, with the
precise frozen assertion graph acquisition followed by unchanged canonical
gate. It uploads one additional workflow-only commit, uses Actions minutes
and the stated tool/dependency downloads. No force/main/release/tag/tasksource/
other-remote write, PR, merge or publication target. Existing first-run failure
remains preserved. Revalidate expected remotea0e0e559 before any approved push.
First authority is exhausted; root must obtain explicit approval for this
second exact operation. No additional repetition is implied.
