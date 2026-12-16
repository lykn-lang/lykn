# CC iteration01 — freeze the 4.0.2 upstream contract

Issued 2026-12-15 by CDC under Operator-selected Autonomous Mode. This is an
**evidence-only** assignment for Arc01 Slice01, not product translation or a
runtime experiment. Preserve the original v2 `cc-prompt.md`, close, review,
retrospective and all v2 artifacts. The Operator asked: “Go ahead and push the
updated 4.0.2 plan, then kick off Arc01 Slice01 in Autonomous Mode with Sol
6.1/high and Luna 6/high. Let’s freeze the upstream contract and get the handoff
to Slice02 independently reviewed.” The plan push is complete at `d8327bb2`.
Further pushes are outside this assignment.

## Outcome, authority and ownership

Freeze one exact upstream tree and matching registry release into the three
v4 artifacts named by the slice plan, with finite path/case accounting and
retained-v2 applicability. Prepare the next native proof; **do not run Slice02**.
The useful result is an independently reviewable release contract and a small,
discriminating native/browser/package handoff that later implementers can use.

Requested roles: CDC OpenAI GPT-6.1 Sol/high; CC and fresh independent CRC OpenAI
GPT-6 Luna/high. Actual tool-reported identities/settings, role context IDs and
any availability failures are recorded by CDC. Model choice is Operator-approved;
backend identity beyond tool reporting is not independently established.
CDC owns the canonical planning worktree and Git index. You own only a newly
created `/private/tmp/lykn-p09-v4-contract-cc.*` scratch directory and the files
listed below there. You are not alone in the repository: do not revert others'
work, write source, mutate canonical planning, create commits in canonical
planning, or change identity configuration. CDC will inspect and copy your
returned candidate before committing it locally. No source branch is needed
because this assignment authors no product implementation.

Budget/stop: the approved question covers one frozen release tree, one registry
artifact, retained Project09 v2 records and a clean compiler-candidate pin.
No additional releases, dependency installs, alternate browsers, benchmarks,
external consumer inspection or unbounded research. Stop affected claims at
identity conflicts, unavailable required inputs or consequential ambiguity;
return precise owner, affected IDs and re-entry condition. Other rows may proceed.

## Required-reading manifest and intake

Canonical planning root: `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`,
branch `planning`, committed baseline `d8327bb200362cf423eb2ce78a2ed194813edcb6`
plus this issued prompt/current assignment commit. Source home:
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, branch `release/0.6.x`, observed
clean local candidate `c12e0da7373079be16b7f06a6cf45687a486242c`. Its remote
tracking ref differs; this is not a remote-tip or compiler-proof claim.

Read in this order before dependent authoring. Use complete bounded reads;
recover truncation. Record loaded extents and a source-cited contract readback
in the candidate closing-report addendum; distinguish document reading from
query coverage. Missing required material blocks affected work.

1. **Required-full:** canonical `AGENTS.md`, this prompt, sibling `slice-plan.md`
   and `ledger.md`. All six HC IDs remain accounted for; HC-03 is a recorded
   Operator no-op, not a new application audit.
2. **Required-section:** parent `arc-plan.md` in full; project `project-plan.md`
   sections “Decision, authority and current state”, “Downstream application
   ownership and handoff”, “Compatibility baseline and boundaries”, and its arc roadmap,
   including definitions necessary to interpret current versus historical arcs.
   If headings differ, inspect headings and load the matching complete sections.
3. **Required-full:** slice `artifacts/htmx-4.0.2-plan-assessment.md` and
   `artifacts/htmx-4.0.2-retarget-research.md`. The latter's original arc numbers
   are historical: current owners are Arc09 core, Arc04 SSE, Arc05 package,
   Arc10 live, Arc07 ADT and Arc08 consl. Its spot checks are seeds, not closure.
4. **Required-full:** original slice `closing-report.md`, `crc-verification.md`,
   `artifacts/manifest.md`, `artifacts/api-contract-catalog.md`,
   `artifacts/behavior-matrix.md`, `artifacts/test-file-behavior-map.md`,
   `artifacts/feasibility-decision-readback.md`; Arc02
   `artifacts/full-core-follow-ups.md`; Arc03 `arc-plan.md` and `ledger.md`.
   **Required-data:** preserved v2 `artifacts/case-index.tsv`: count data rows
   by population and file, verify referenced IDs when reusing them, do not call
   this a semantic read of every case. The v2 consumer records are reference-only;
   no private consumer identifiers should appear in new public artifacts.
5. **Required-full:** installed collaboration-framework entrypoint and its
   Autonomous Mode/role invariants; work-verification evidence-strength,
   row-closure and independent-verification guides; testing validation-gates.
   Load project-management iteration preservation/intake rules. Resolve installed
   skills through this session's catalog; disclose missing components.
6. **Required-section:** source home's `docs/philosophy.md` three principles;
   `skills/lykn/SKILL.md` bindings/mutation, functions, async/generators, CLI and
   host/module guidance. **Conditional:** if authoring any helper, first load
   the full source Lykn skill, anti-patterns, core idioms and relevant runtime,
   file/JSON, module/CLI guides. Consult actual current source, not memory.
7. **Required-data:** exact upstream checkout described below: enumerate all
   tracked runner-matched files, manual/support files, src/dist/docs/declaration,
   notice, recipe and lock inputs; inspect complete runner/package/CI recipes;
   enumerate every static case declaration with path/line/title/status plus
   generated/conditional/ambiguous populations and their denominator method.
   Inspect complete body context for semantic witnesses used by matrix/probes.
   Registry metadata: name/version/dist.integrity/shasum/tarball/gitHead and
   package list; compare every regular tarball file to the matching tree path,
   report missing/different/no-corresponding entries. This is whole-set data
   coverage, not a claim to read every upstream line semantically.

## Frozen inputs and applied method

Use existing acquired inputs read-only:
`/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream` at
`b3ad39a947fe6ee48dd5e9958959e24964dac430`, clean tag `v4.0.2`;
its siblings `registry.json`, `registry.tgz`, `extracted/package/`.
Recheck identities before using them. Prior tree IDs are
`test/tests=6e0085d678f8e92fc6b445794fccf63ffdcb0562`,
`test/manual=696b1441180c6f9bc8ff1f22c6c0be3fc6590190`,
`dist=b3fa61348df64eed30850e995fa974e6bd4326f4`,
`www/src/content=b9479f2be17d2e389abbbfff5bc280f0ba52d9b4`.
Derive all observations afresh and disclose discrepancies rather than forcing
these expectations. Tarball SHA-256 expected from prior spot check:
`4364721f369c5addcd305bb74f3ae48147e688cdcb02b004e0f9289abce5d1ae`.
Prior observed populations: 73 regular registry files, 88 configured test JS
paths, 27 tracked manual paths. These are not case or pass counts.

The runner loads `test/lib/fetch-mock.js`, helpers and source core; it does not
establish public-dist or real-network behavior. `package.json` exposes recipes:
classic rewrites `__` to private `#` while protecting `__proto__`; ESM appends
browser-global/default export; extensions copy and minify; declarations forward;
htmax aggregates other extensions. Inspect, do not execute these npm/Python/Node
recipes. Use verified dist for future deployed-browser observations; source and
runner for implementation/test provenance; pinned types/docs for declared APIs.
Record disagreements explicitly with witnesses and decision owner.

Applied guidance: testing “Proportionate Proof” selects native identity/hash,
whole-set queries and semantic source inspection for these static criteria;
no new reusable validation framework is requested. Work-verification separates
source assertions and doer attestation from future execution and fresh CRC
reproduction. Lykn philosophy requires real `lykn build`/`lykn dist` at the later
package boundary and no handwritten generated output; those commands are only
proposed here. Agent-coordination requires separate scratch mutation ownership
and independent CRC judgment, without reviewer-authored repairs.

## Ordered work and concrete output shape

1. Create `artifacts/v4-release-manifest.md`. Pin tag object/peeled commit,
   acquisition/registry URL, metadata, tarball SHA-256 and SHA-512 SRI, modes,
   notices and all relevant input tree identities/path lists. Provide a lossless
   machine-readable file comparison/path index if needed. Account for *all*
   registry regular files, selected src/dist and extension assets, d.ts, editor,
   skills/scripts, runner, support, CI/dependency/lock and versioned doc inputs.
   Separate excluded translations (all extensions except SSE/live) and release
   contents from execution scope. Record recipe transforms without claiming a
   rebuild. State CDN evidence unrun unless a delivery channel is proposed.
2. Create `artifacts/v4-contract-matrix.md` and a case/reverse-file index sufficient
   to reconcile each population both ways. Stable requirement IDs use `V4-*`;
   static case IDs use path+line or another reproducible unique key. Every
   requirement has exact upstream source/type/doc witnesses, observable contract,
   case IDs/ranges, needed proof or owned gap, current target arc and status.
   Every configured test path/declaration and manual/support path has a reverse
   requirement or explicit exclusion with reason. Per-file counts must sum to
   the enumerated whole population; list skips, dynamic names/loops, runtime
   generation, nested observations and uncounted denominators separately.
   Do not call regex matches executed cases or assertions. A grouped mapping is
   acceptable if every member is losslessly enumerable and the group's semantic
   coverage is honest; families alone do not prove every API was accounted for.
3. Matrix semantic coverage must include every family listed in the slice plan,
   public imperative/config/event/extension surface, hidden-source `__` seams and
   substitute-Fetch cases. Example of required construction: a stable SSE cursor
   requirement cites the exact `src/ext/hx-sse.js` cursor update and the complete
   `test/tests/ext/hx-sse.js` empty-ID/reset/null and reconnect cases; mark tests
   as static assertions and propose a real server observing Last-Event-ID. Do
   not infer deduplication from replay. Trace the relevant core response takeover
   and release hook requirements. The wrong case mapping that only cites “SSE”
   must fail review because it loses reset versus retained cursor distinctions.
4. In the matrix include a retained-v2 crosswalk covering Arc02 and actual Arc03
   completed/open slices and follow-ups, not merely headline v4 differences.
   Disposition: reusable with new oracle / changed / removed / separately owned /
   unresolved; retain original proof pin and name the new owner/re-entry. Prompt
   is optional v4 extension outside translation scope; old shadow-root/filter
   failure becomes native collection/context proof, not a silently dropped row.
   Forward ADT/consl/compiler dependencies only with a concrete v4 caller.
5. Create `artifacts/v4-feasibility-handoff.md`. Select the four sentinel families
   in the plan with exact oracle asset hashes, matrix IDs, fixture inputs,
   sequence, expected observable signal and plausible wrong behavior rejected.
   Use actual in-app browser as the first route, real same-origin HTTP and native
   Fetch/streams; no runtime here. Pin the clean local compiler candidate and
   distinguish old scratch binary identity from a binary built at that candidate.
   Historical tools may be inspected: `/private/tmp/lykn-p09-a03-tools.eZbgXx/lykn`
   reports 0.6.0; `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` reports 2.9.6.
   They do not prove current compiler support. Give real later build/dist paths,
   staged fresh-consumer none/root/root+SSE and broken-sibling control, cold ESM,
   classic global, registration/load-order/repeat/instance/declaration checks.
   Name each unknown's owner, blocked claims and precise re-entry. Include Arc05
   generic standalone consumer minimum cells; no private application adoption.
6. Write a candidate v4 addendum for canonical `closing-report.md`, preserving
   its existing bytes as prefix, with intake/readback, commands/exits, artifact
   inventory, six-row HC walk, source-only proof limits, silent-drop diff and
   bubble-up. Do not self-accept: proposed done is attested until CRC. Prepare
   a suggested Slice02 open-set amendment/prompt as a candidate in your scratch
   return, preserving historical prompt/close/review. CDC/CRC finalize it and no
   Slice02 contributor dispatch occurs. Do not alter acceptance criteria.

Output only these v4 deliverables/indexes and necessary surface-Lykn helpers
in your owned scratch. Keep compiled/generated files in ignored `target/`
paths; include reproducible helper source only if needed for the whole-set
query and review. Prefer existing tools over incidental machinery. No extra
research/archives or copied upstream payloads are needed.

## Verification, restrictions and return

Research tooling authored for Lykn must use **surface Lykn for all helper,
script, orchestration, validator, evidence-processing, JSON and command-
construction logic**. Native shell/CLI is for direct invocation and simple
filesystem lifecycle only, never a substitute logic language. **No Python
execution is permitted; there is no temporary parity exception.** No handwritten
JavaScript, Node, Ruby, npm install, fake CLI/services/harnesses, mocks as
acceptance evidence, safety bypass, source edits, runtime/browser experiments,
publication/push or identity changes. Upstream mocked test code is inspectable
contract evidence, not executable acceptance proof.

Use real Git/rg/tar/shasum/cmp/openssl as direct inspection commands. If Lykn
helpers are necessary, compile/run through the real CLI with explicit minimal
read/write permissions; inspect actual emitted output and record provenance.
No fake harness or second external-behavior implementation. Helper results
need independent coverage review; a passing helper is not semantic proof.
No `make check` is required for this evidence-only assignment because no product
code changes; do not claim implementation validation. CDC will run the committed
planning citation gate where applicable and inspect its coverage/limits.

Return: exact scratch path and authored files, current assignment/baselines,
reading/query coverage and contract readback, all HC dispositions with evidence,
identity digests and denominators, commands/results/failures, unsupported claims,
open decisions/owners/re-entry, v2 preservation check and ready-to-review handoff.
If blocked, return the precise affected subset; do not manufacture closure.
