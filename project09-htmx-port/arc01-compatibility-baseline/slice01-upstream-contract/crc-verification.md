# Independent static verification

Luna/high reviewer `/root/htmx_baseline_review` independently verified the
source tree identities, case declarations and downstream application hash pins and reviewed
the static catalog and version-aware crosswalk. The implementation inventory
was authored by `/root/htmx_inventory_cc` (Luna/high); the coordinator authored
the separate downstream application patch crosswalk.

- HC-01: The official core commit and release files are pinned. The SSE
  package and shipped browser script are verified by bytes. Matching official
  repository source and tests are separately pinned, with the registry
  gitHead caveat preserved.
- HC-02: All 863 indexed core declarations and all 28 SSE declarations match
  their source lines. Fifty core files and one SSE file resolve through the
  reverse map. The source catalog covers public exports and types, configuration,
  attributes, headers and events, including catalogued dynamic cases.
- HC-03: Real consumer call sites, source configuration, version deltas and
  future acceptance oracles are traceable to the frozen inputs.
- HC-04: The readback and Slice02 plan retain the actual package, browser and
  toolchain questions with explicit owners.

These are static observations. The execution denominator for the upstream
corpus remains unrun in this slice. The exact reviewed file identities are
in the [inventory checksums](artifacts/inventory.sha256).

---

# v4 first independent review (2026-12-15)

## Review identity and authority

Fresh CRC review of the exact first candidate at planning commit
`095f350a324a973fc57827f776630f6fd4f29629` (parent
`1062aae06102769ea73b5c78ef7b705a3d9690f5`; candidate tree
`a649e9a0a71ddc892484e365d83d0144c65584ef`). The candidate changes 20 paths
(16 v4 artifacts, the Slice01 close addendum, and three proposed Slice02 files).
The unrelated Project03 parent commit is retained. I inspected committed HEAD
and did not modify canonical planning or CC artifacts. This file is a review-only
scratch candidate; the existing v2 prefix was copied byte-for-byte before this
addendum.

The assignment requested GPT-6 Luna/high with no fallback. This review was
performed under that task context; the available execution surface did not
expose a separate provider/model telemetry receipt, so I cannot independently
attest deployment configuration beyond the assignment record. Scratch owner:
`/private/tmp/lykn-p09-v4-contract-crc.20261215/`.

## Independent identity and population reproduction

Commands were direct Git, `shasum`, `openssl`, `rg`, `wc`, `awk`, `cmp`, and
filesystem inspection. No code was built or executed and no test, browser,
HTTP, package, install, npm/Node, Python, or source/compiler experiment ran.

- Frozen upstream checkout reports detached HEAD
  `b3ad39a947fe6ee48dd5e9958959e24964dac430`, tree
  `0b459d91c2cdeb4226205542110a7b44f171c21e`; `git status --short` is empty.
- `registry.tgz` independently hashes to SHA-256
  `4364721f369c5addcd305bb74f3ae48147e688cdcb02b004e0f9289abce5d1ae` and
  SHA-512 base64
  `rt+yUQwgQXLhpMZQZmT97vP9wiThqfTyxsPy60WntlQHKyS0o4uBCbcdNWOTh6n5LCCPuI8WYSQedP1K7xaQlQ==`;
  prepending `sha512-` exactly matches registry `dist.integrity`. Metadata
  identifies 73 package files and `gitHead` equal to the frozen commit.
- `shasum -a 256 -c artifacts/v4-registry-files.sha256` from the extracted
  package root returned OK for all 73 listed files (the captured tail was the
  final five, all OK). The candidate manifest records a recursive extracted
  package/release-tree comparison with no differences; I did not independently
  rerun that full path-by-path comparator. Thus the tarball identity/SRI and
  73 registry file digests are reproduced; full source/dist correspondence
  remains attested in the candidate, not independently reconciled here.
- Candidate path index counts reproduce: release tree 973; tar listing 73;
  package checksum rows 73; runner paths 88; count rows 88; case declarations
  1,846; all tracked test paths 126; manual paths 27; support paths 3;
  relevant-test paths 118; source seam rows 859; versioned docs paths 30;
  reference paths 128. The candidate states 1,844 non-skipped and 2 explicit
  skips and two loop sites producing four alternative registrations; these
  classifications are plausible and the selected skip/loop lines were checked,
  but I did not regenerate the complete lexical census or every per-file count
  independently. I did not independently reconcile all runner/config and
  declaration-level populations. No execution outcome is implied by any count.
- Release tree, runner index, file counts, census, manual/support/reference/docs
  indexes are present with the stated row totals. The reverse map groups many
  runner files by path sets and families; it does not give each of the 88 files
  its own requirement/oracle disposition. Static presence and equal totals do
  not prove complete semantic coverage.
- The current assigned source candidate is the named clean
  `.worktrees/0.6.x` checkout at `c12e0da7373079be16b7f06a6cf45687a486242c`
  (release/0.6.x). It is a source identity only; no binary-built-from-this
  claim is reproduced. The checkout’s source guidance supports Lykn-authored
  logic, actual `lykn build`/`lykn dist`, target output locations, and separation
  of source package from staged package; this is consistent with the proposed
  handoff but does not make that handoff executable.

## Semantic witnesses inspected

I read the full v4 feasibility handoff, contract matrix, release manifest,
closing-report addendum, proposed Slice02 slice plan/ledger/prompt, current
Slice01 plan and six-row ledger, Arc01 plan, project decision/ownership sections,
and source philosophy/SKILL guidance from `release/0.6.x`. I inspected the
frozen SSE implementation’s parser and takeover/release control flow, the core
request/finally path, and the relevant SSE test portions covering ordinary
streams, cursor inheritance/reset/id-only handling, and mocked replay. These
are source/static witnesses only. I did not read every individual test body,
all 128 reference bodies, all versioned docs, every source/type/API declaration,
or every manual page. Accordingly I do not certify the complete matrix/corpus
semantic crosswalk or claim every unresolved applicability/oracle decision was
resolved.

The source witnesses establish these limits: `hx-sse.js` is Fetch plus
ReadableStream; `getConfig` defaults `releaseOn` to `end` for non-`hx-sse:connect`
requests and to `immediate` for persistent connections; the named `hx:release`
event and `releaseOn: first` are explicit early-release paths; core awaits
`ctx.extensionPromise` before its finally cleanup/queue continuation. Parser
logic updates last ID, ignores IDs containing NUL, and clears stale reconnect
headers on empty ID. The upstream replay test builds server replay behavior
inside a mock and cannot establish real-server replay or client deduplication.
Core `before:response` cancellation returns before `response.text()` and
`after:request`; later finally still awaits extension completion.

## Findings

### F1 — High: Slice02 stream sentinel lacks a discriminating early-release recipe

`artifacts/v4-feasibility-handoff.md`, “Sentinel C: SSE cursor and early
ownership release,” says a finite POST should release ownership before EOF but
specifies only a named event and an open response. For ordinary finite POST,
source default is `releaseOn: 'end'`; a named event alone does not release it.
The proposal therefore asks for an observation its stated stimulus does not
cause. The adjacent proposed Slice02 prompt repeats the requirement but does not
select a control that releases ownership. Corrective shape: while keeping the
same connection open, send an explicit `event: hx:release` frame (or expressly
configure `releaseOn: first`), observe the actual finally/indicator/queue release,
then send another fragment on that still-open stream before EOF. Preserve
message-before-EOF and request-release-before-EOF as separate observations.
This is a future-probe design correction, not a run. HC-04 and HC-06 cannot be
closed from the current handoff; CDC owns the Slice02 handoff correction.

### F2 — High: Slice02 proposed proof rows are additive, not current v4 rows

`slice02-reference-and-feasibility/ledger.md` keeps the four v2 `HF-01`–`HF-04`
rows marked done and adds `V4-HF-01`–`V4-HF-04` as open. The governing current
Slice01 plan explicitly identifies the prior v2 ledger as historical and the
current v4 contract as a new run; the issued v4 assignment requires four current
HF-01–04 rows open with the original v2 outcomes preserved in versioned history.
As written, the proposed current ledger convention is ambiguous and risks
reading accepted v2 row identities/statuses as continuing current rows. CDC
should amend current ledger rows to HF-01–04 v4-open and retain the original v2
ledger/close/review/prompt evidence under the existing versioned history links.
The four v2 outcomes themselves remain historical and are not challenged here.

### F3 — Medium: proposed Slice02 artifact link resolves to the wrong owner

`slice02-reference-and-feasibility/cc-prompt-iteration01.md` links
`../artifacts/v4-feasibility-handoff.md`. From Slice02 that resolves to
`arc01-compatibility-baseline/artifacts/`, which is not the owning Slice01
artifact directory. The intended target is
`../slice01-upstream-contract/artifacts/v4-feasibility-handoff.md`. This is a
broken handoff link and must be corrected before issuance. CDC owns this
planning-text correction; planning-link validation must be direct path/anchor
inspection because planning has no Makefile and source `make check-cited-paths`
would not validate this packet.

### F4 — Medium: source/package attribution and completeness are overstated in handoff

In the Slice02 handoff’s “Sentinel C,” the persistent Fetch/ReadableStream path
is called “persistent GET EventSource.” This is materially misleading as an
upstream transport description: upstream 4.0.2 SSE uses Fetch, not the browser
`EventSource` API. Describe it as a persistent GET Fetch/ReadableStream
connection. In “Sentinel D,” the README attribution groups “cold ESM, separate
`browser.js` global and Deno `--format iife` recipes” in a way that reads as
upstream guidance; those are Lykn/package delivery forms and must be sourced to
Lykn guidance or clearly labelled as proposed Lykn probes, separate from
upstream package metadata/README. The handoff also asks for actual `lykn build`
and `lykn dist` but does not identify exact working directory, command
arguments, binary selection/build provenance, generated path checks, staged
consumer placement, or explicit failure/result capture sufficient to satisfy
the promised real package gate. The prompt partly elaborates paths/consumer
cases but remains dependent on the incorrect link and does not make this a
fully self-contained, source-grounded usable handoff. CDC owns attribution and
specificity correction before issuance. HC-04/HC-06 remain open.

### F5 — Medium: broad population totals do not finish HC-02’s semantic audit

The 88/1,846/27/3/30/128/73 indexes and matrix IDs are useful, distinct
populations. But the assignment requires independent bidirectional accounting,
all per-file counts, each declaration’s disposition, every manual/support/out-of-
glob path, all unresolved applicability/oracle decisions, and semantic
witnesses. I reproduced the line totals and selected source behaviors, not the
full census or all bodies. The matrix also compresses “request identifiers” to
`HX-Request-Type` at `V4-HTTP-HEADERS-STATUS`; core `src/htmx.js` emits
`HX-Source`, `HX-Request`, `HX-Current-URL`, `Accept`, and conditional
`HX-Boosted` in addition to the later `HX-Request-Type`. The required complete
field inventory is not visible in that row. This leaves a concrete semantic
coverage gap in addition to the incomplete independent CRC population review.
CDC/CC must expand the row and map the exact request-header behavior/tests/docs
(or name owned gaps) before HC-02 is eligible for closure. Also reconcile the
manifest’s 30 versioned docs (28 docs/extensions plus two navigation inputs)
against the handoff/prompt line that says 28 docs/extension guide files; those
are different populations, not interchangeable totals.

### F6 — Low: “only native inspections/copy operations” is imprecise

The closing report’s method wording says “only native inspections/copy
operations,” while the candidate also authors Markdown and indexes. The
indexes may be direct native command outputs while Markdown was authored with
an editing tool; state that distinction precisely. This is not an evidence
integrity issue by itself, but the current wording is broader than the actual
method. CDC can correct that in the close addendum.

## Candidate preservation, handoff links, and unrun evidence

The v2 `crc-verification.md` bytes in this scratch are an exact prefix copied
from the committed candidate; this addendum follows the v2 record. The v2 close
prefix preservation is asserted by CC and the commit diff, but I did not compare
its entire byte range independently. I made no canonical edits. The 20-path
commit inventory above is reproduced; the `closing-report.md` change is an
addendum and the original v2 close section remains present.

I inspected relative links in the proposed Slice02 materials directly. The
handoff link defect F3 is real. Other visible links to `../arc-plan.md`,
`../slice01-upstream-contract/slice-plan.md`, and the real build/dist anchor
resolve by their paths/anchor text. The Slice02 plan’s references to its own
future `closing-report.md`/`crc-verification.md` are prospective filenames, not
present files. No planning link checker or source citation gate was run or
represented as applicable.

Not run: upstream browser/compiler/runtime/build/test, candidate Lykn build or
dist, registry install, package import, HTTP or event-stream observations,
source/dist full comparator, full census regeneration, all-reference/doc/type
semantic reconciliation, full v2 Arc02/Arc03 receipt/pin walk, exact staged
consumer path audit, and all unresolved-oracle review. Lockfile/CI mismatch and
CDN remain candidate-documented limitations; no CDN evidence was inspected.
There is no claim of a built compiler binary identity or remote tracking-tip
currency.

## HC row walk and disposition

- **HC-01 — partial reproduced; keep open.** Upstream commit/tree, checkout
  cleanliness, registry metadata agreement, tar SHA-256/SRI, and all 73
  registry file checksums reproduced. Full 73-file correspondence against
  release-tree paths and source/dist recipe comparison remain attested only;
  recipe was not rebuilt. Lock/CI and CDN remain accurately limited in the
  manifest.
- **HC-02 — not independently closed; keep open.** Distinct candidate
  denominators reproduced as row totals, and selected core/SSE source/test
  witnesses inspected. Full lossless query reconciliation, exact per-file and
  reverse mapping audit, every reference/doc/type item, every source-only seam,
  complete semantic witness coverage and the header-field gap remain open.
- **HC-03 — no-op stands.** Operator-owned application migration remains
  outside this slice. No application identity or migration was inspected.
- **HC-04 — not closed; keep open.** The real browser, network, compiler and
  package gates are explicitly future work. The current sentinel design has
  the release-trigger gap (F1) and insufficiently precise package handoff
  (F4); retain exact re-entry ownership with CDC before issuance.
- **HC-05 — not independently closed; keep open.** Candidate crosswalk is
  present, but I did not inspect every original Arc02/Arc03 pin, receipt,
  unresolved BODY-load/matching-ID/ADT/consl obligation or current owner. No v2
  result is promoted to v4 evidence. CDC retains prior v2 status/history and
  must confirm owners/re-entry during correction.
- **HC-06 — not closed; keep open.** Candidate matrix and four sentinels
  provide a useful structure, but F1/F3/F4 plus the missing full independent
  row-to-asset/hash, request/event/transport ordering, fixture path and
  acceptance-owner reconciliation mean the proposed assignment is not yet
  reliable enough to issue.

No new architecture or project-level scope change is indicated by these
findings. They are corrections and explicit gap ownership within the already
approved 4.0.2 core/SSE-first contract. Retain all unresolved claims and
historical records; no row is promoted based on this review.

## Verdict

**Return for correction; do not accept the Slice01 v4 close or issue/execute
Slice02.** The independently reproduced identity evidence is useful but does
not satisfy the required full CRC population and semantic review, and the
proposed Slice02 assignment has concrete defects that could make its stream
acceptance impossible to demonstrate as written. CDC owns a distinct numbered
correction directive/prompt decision, the ledger and link/attribution repairs,
and the requested follow-up assignment. After correction, this same CRC
context is to review the changed evidence without resetting findings or
iteration count. Slice02 remains unissued and unexecuted.

Prefix check: `cmp` of the first 1,437 bytes against the exact v2 file at
candidate commit `095f350a` exited 0. Prefix SHA-256 is
`05368d6c2780eb16851ba52dceca0853fc74ccc531dda9f9432fab58ed74bcc3`.

## Completion pass against the unchanged candidate

I completed the required population and witness pass against the same commit
`095f350a324a973fc57827f776630f6fd4f29629`. This section supplements the
first-review addendum and preserves its return verdict. The following native
query outputs are in this scratch directory; no helper/program was authored.

### Whole-population reproduction

- `git ls-tree -r --full-tree b3ad39a947fe6ee48dd5e9958959e24964dac430 | sort`
  compared with sorted `v4-release-tree.tsv`: `diff` exit 0, 973 rows. This
  reproduces each release-tree path, Git mode, object type and object ID.
- `tar -tzf registry.tgz | sort` compared with sorted
  `v4-registry-tar-list.txt`: `diff` exit 0, 73 members. `shasum -a 256 -c
  v4-registry-files.sha256` from `extracted/package/` returned `OK` for all 73
  entries; filtering for non-OK lines returned none. For every tar member I ran
  direct `cmp` between the extracted registry path and same relative path in
  the frozen checkout; loop exit 0, no differences. A 73-member `stat -f %Lp`
  comparison found no source/extracted mode mismatch. The Git mode index above
  also matches the complete release tree. The archive SHA-1, SHA-256 and SHA-512
  SRI are respectively `ee51297b9b701ad929d8ce602c4b91f8f54bcfa0`,
  `4364721f369c5addcd305bb74f3ae48147e688cdcb02b004e0f9289abce5d1ae`, and
  `sha512-rt+yUQwgQXLhpMZQZmT97vP9wiThqfTyxsPy60WntlQHKyS0o4uBCbcdNWOTh6n5LCCPuI8WYSQedP1K7xaQlQ==`.
  The v4.0.2 tag is lightweight: `show-ref`, ref and peeled `rev-parse` all
  point at the selected commit, and `cat-file -t` says `commit`.
- The full configured runner path list was regenerated from the pinned runner
  glob with `rg --files -g '*.js' test/tests | sort`; comparison against the
  sorted candidate index exited 0 at 88. I regenerated declarations with
  `rg --no-heading -n '^[[:space:]]*(it|test)(\.skip|\.only|\.todo)?[[:space:]]*\(' test/tests | sort`.
  Sorted comparison against the entire candidate census exited 0 at 1,846
  declarations, including exact repository path, line and declaration text.
  `rg -c` with the same lexical selector, sorted by path, compared losslessly
  against `v4-case-file-counts.txt`: exit 0, 88 per-file counts. These establish
  lexical coverage only, not runtime registrations, assertions or outcomes.
- The full tracked `test/` file set regenerated by `rg --files test | sort`
  compares equal to `v4-all-test-paths.txt`: exit 0, 126. `test/manual` (27)
  and `test/lib` (3) also compare byte-for-byte by sorted path to their indexes.
  `www/src/content/reference` regenerated from its own content directory
  compares equal to the 128 indexed paths, and versioned docs/extensions plus
  the two navigation inputs compare equal to all 30 indexed paths. `src/ext`
  has 17 files. Every status is path-query evidence, not semantic review of all
  128 references or all 30 docs.
- I compared the grouped runner reverse-map member sets with the actual 88-path
  query. Grouping is expressly permitted by iteration01 and is losslessly
  enumerated here; all 88 runner paths have a group. The first review's concern
  about needing a one-row-per-file format is withdrawn. Semantic coverage still
  has the specific gaps F5/F7/F8 below. All 27 manual paths and all three
  support paths are enumerated with dispositions. Machine indexes include the
  entire 126-file test population; two out-of-glob tracked entries need an
  explicit scope disposition as described in F8.
- `src/ext` and `dist/ext` contain the same 17 extension basenames. The registry
  tar contains 17 extension basenames × 3 forms (`.js`, `.min.js`, and
  `.min.js.map`) = 51 extension files. The complete 73-file tar index and
  hashes contain these paths. Selected relevant correspondence
  was checked: source/dist SSE and live are byte-identical; source/dist
  declarations are byte-identical. Core classic/ESM differences follow the
  exact `package.json` recipe text: protected `__proto__` rewrite, private-name
  rewrite, and ESM window adapter/default export. These are static recipe
  checks; no build was run. See F10 for a manifest count error.
- The current Lykn source checkout independently reports clean branch
  `release/0.6.x` at `c12e0da7373079be16b7f06a6cf45687a486242c`. This does not
  identify an executable binary or prove it was built from that source.

The exact one-off `awk` invocation in my first pass was
`awk -F '\t' 'NF>1{a[$2]++} END{for(k in a)print k,a[k]}' v4-release-tree.tsv`.
It returned no rows because the index is whitespace-delimited, not tab-delimited.
It was authored shell-processing logic contrary to the Lykn research-tooling
policy and is discarded as evidence; it supported no result in this report.
The full Git tree reproduction above replaces any inference from it. The other
first-pass `wc -l` totals are likewise replaced by these source-to-index diffs.

### Semantic witnesses and ownership crosswalk

In addition to the full bodies listed in the first addendum, I read complete
representative test bodies for HCON (`test/tests/unit/HCON.js`), FormData and
submitter collection (`unit/__collectFormData.js`), status handling
(`unit/__handleStatusCodes.js`), basic OOB (`end2end/oob.js`) and script/nonce
policy (`unit/__executeJavaScript.js`). Their tests use the runner's mocked
fetch and source-only internals; they are provenance, never real-network
acceptance. I read source control-flow for form collection and request headers,
request queue and abort/history restore, `noSwap` defaults and status handlers,
OOB/partial extraction, morph persistence and script nonce handling, plus the
pinned SSE parser/stream/takeover body. I inspected the v4 HCON guide body, SSE
and live implementation hooks/types/docs pointers, and multipart and WebSocket
extension request/response hooks as excluded extension consumers. The live
hooks concretely consume after-process, before-cleanup, before-morph-attr,
before/finally-swap and expression-scope events; those core host seams remain
Arc09-owned and the extension remains Arc10-owned. The source says
`registerExtension` rejects denied/duplicate cases with `false` and returns
`undefined` on successful fallthrough, while the declaration says `void`.

I read Arc02's accepted v2 close, ledger, CDC record, independent composition
review and retained follow-up table. Its bounded accepted source is
`b1c16c1c27cc9656d3dd2fb7a31ed8cba28501ff`, compiler `7c61da5c94f96a2a4323e43602ffdaa422357e1f`,
and upstream 2.0.11 `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`. Receipts
attribute browser, package and gates to their actual owners and limits; this
v2 close does not establish v4. The follow-up table preserves the BODY
`htmx:load` gap, matching-ID `attributesToSettle` behavior, broader request,
trigger, API, SSE, type/package/license, Arc07 and Arc08 obligations. The
Slice01 matrix maps the first two to new Arc09 lifecycle/swap oracles, the
remaining core work to Arc09, SSE to Arc04, full package to Arc05, and ADT and
consl only to Arc07/Arc08 if a concrete v4 caller requires them.

I read Arc03's current 2.0.11 arc plan and ledger, its accepted S01/S02/S03/S04/
S11 close/CDC records and the bounded S05 B08 hold record. Arc03's original
contract is 862 ordinary declarations plus one explicit skip at upstream
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`; bounded accepted child evidence
includes S01 `1539449b40084f9973a742a71a456ed20d790a6a`, S02
`388ce36794c6cf5127f8db61d6faa3ad1a717d96`, S03
`57b91ad06525380c4a8bb2a841a5bc4360663f16`, S04
`b9f0b7187d812823d6b4158810633f4ebb7a9851`, and S11
`eb1d2dddb8130103ff2c6f62331540eb06f90020`; S05 B08 is accepted only as a
bounded subset while the six-row S05 remains open. Full Arc03 rows FC-01–07
remain open and v2 assignments are paused/superseded by v4. The current
project/Arc01 plans give new v4 core obligations to Arc09, SSE to Arc04, package
composition to Arc05, and live to Arc10; Arc07 and Arc08 remain separate
conditional owners. BODY/load and matching-ID history are specifically
preserved. No v2 success or v2 ordinary-case denominator is promoted to v4.
This confirms the high-level HC-05 crosswalk and real owners; I did not rerun
those historical browsers, gates or suites and do not claim their receipts as
new observations.

Relative links in the proposed Slice02 plan were rechecked against canonical
paths. Its `closing-report.md` and `crc-verification.md` files do exist: they
are the preserved v2 close/review records, not absent prospective files. The
proposed v4 addenda are pending. My earlier sentence calling those files
prospective/non-present was wrong and is withdrawn. F3 remains only the bad
`../artifacts/v4-feasibility-handoff.md` reference, which resolves to the wrong
directory. The reviewer-record v2 prefix check remains cmp exit 0 for 1,437
bytes at the exact candidate source; its SHA-256 is recorded above.

## Completion-pass additional findings and corrections

### F2 attribution correction

The required current-ledger convention of four v4 `HF-01`–`HF-04` rows open
comes from `cdc-directive01.md` and the coordinator clarification for this
review, not a sentence in the original issued S01 iteration01. I withdraw the
first-review attribution to iteration01. The ledger conflict and required
correction remain because the directive governs the current review contract.

### F5 completion and concrete header inventory gap

The runner and case populations, all 88 per-file counts, and all indexed path
sets named above now independently compare losslessly. The grouped reverse map
is valid as written; the earlier format concern is withdrawn. However,
`V4-HTTP-HEADERS-STATUS` still says only that request identifiers include
`HX-Request-Type`. In `src/htmx.js` the base request also emits `HX-Request`,
`HX-Source`, `HX-Current-URL`, `Accept`, conditional `HX-Boosted`, and the
resolved `HX-Target`; `HX-Request-Type` is added on the request path. Those
specific public header items and their versioned reference files are not
enumerated in that row. Expand the row to list every request and history header
with source/type/docs/test oracle, or explicitly disposition any item outside
scope. HC-02 remains open for this semantic gap and the skip/out-of-glob gaps
below. Other 30-versus-28 denominator wording remains a correction.

### F7 — High: eight runtime `this.skip()` calls are omitted from the skip accounting

A fresh source query `rg -n '\bthis\.skip\s*\(' test/tests` finds eight
runtime skip call sites: five Navigation-API/Firefox-conditioned history cases
at `end2end/basic-history.js:378,405,439,472,505`; one explicit unsupported CSS
transition case at `unit/swap.js:274`; one feature-conditioned view-transition
case at `unit/swap.js:385`; and the body-replacing `ajax` case at
`unit/ajax.js:208`. The independent declaration census correctly matches all
1,846 lexical starts and finds two explicit `it.skip` declarations, but the
manifest says “exactly two explicit skips” without accounting for these eight
runtime skip branches. The trigger loops are correctly separated; dynamic
registration is not the only non-lexical test-runner behavior. Record all eight
as runtime/conditional skips with their condition/reason and do not fold them
into the two lexical declarations or assert execution. This is a missing oracle/
applicability disposition under HC-02; CRC now independently establishes the
sites, while CC/CDC own the contract/index correction.

### F8 — Medium: two of the 126 tracked test paths lack an explicit population disposition

`v4-all-test-paths.txt` exactly matches all 126 tracked files. In the matrix's
out-of-glob reverse-disposition paragraph, however, only the six HTML demo paths
are named. `test/benchmarks/hx-live.mjs` is not assigned to V4-LIVE-INVENTORY or
explicitly excluded with an owner; it is relevant benchmark provenance for the
Arc10-owned live extension. `test/web-test-runner.config.mjs` is covered in the
manifest as runner configuration, but not in the matrix's test reverse map.
Add both paths to the reverse disposition: runner config as corpus selector and
benchmark as non-conformance Arc10 evidence or explicit exclusion. Do not imply
the six demos are the entire out-of-runner/out-of-manual remainder. This is a
scope-accounting correction, not a reason to execute the benchmark.

### F9 — Medium: reference index base is mislabeled and does not self-resolve from repository root

`v4-reference-paths.txt` has 128 correct paths, but entries begin
`reference/...`, relative to `www/src/content/`; they are not repository-relative
as `v4-contract-matrix.md` states. The independent comparison succeeds only
when run from that explicit content directory. Record the base in the index
header and matrix (or store `www/src/content/reference/...` paths) so reviewers
can resolve all members from the documented base. The reference population
itself is complete; this is path provenance/rehydration precision, not a
missing 128-file inventory.

### F10 — Medium: registry extension group count is wrong

`v4-release-manifest.md` says “16 extension script/minified/map group members.”
Native `git ls-tree` reports 17 names under both `src/ext` and `dist/ext`; the
registry tar has 17 extension basenames × (`.js`, `.min.js`, `.min.js.map`) =
51 extension files. All 17 basenames and all 51 registry paths are present and
their hashes/checkouts reconcile. Correct the prose to these exact numbers and
distinguish any excluded Brotli forms from the registry file set. This is a
manifest count error; no content discrepancy was found. HC-01 remains open
until the candidate corrects this and other narrative/index-base details.

## Updated verdict and row accounting

The complete native population and archive checks substantially strengthen the
reproduced evidence: HC-01's exact tag/tree/archive, all 73 registry hashes,
all 73 path/byte matches and source/extracted modes now reproduce; recipe
transforms remain inspection-only. HC-02 remains open for the omitted eight
runtime skips, incomplete header itemization and F8 out-of-glob paths. HC-03
no-op stands. HC-04 remains open because no actual runtime/build probe ran and
F1/F4 remain handoff blockers. HC-05 high-level retained-v2 mapping and current
owners now reproduce from the historical plans/close records, but no historical
runtime or gate was rerun; no v2 result becomes v4 evidence. HC-06 remains open
because the exact stream-release stimulus, attribution, path and package-gate
specificity issues F1/F3/F4 remain. The 30-versus-28 count discrepancy is
explicitly disclosed above.

One review index claim needs correction before the candidate is accepted: the
full 126-member test path set is present, but two members are not individually
classified in the reverse map. The grouped reverse mapping across the 88
configured runner files is accurate and accepted as a grouping.

The verdict remains **return for correction; do not accept the Slice01 v4 close
or issue/execute Slice02**. This completion pass adds no source/product changes,
no runtime evidence and no plan-scope change. CDC owns the consolidated
numbered correction assignment; the existing first-review verdict and all
findings remain in force.

## Factual qualification before canonical import

HC-04 and HC-06 are static Slice01 handoff criteria. The absence of actual
Slice02 runtime/build execution is an explicit boundary, not by itself a reason
those S01 rows must remain open; they can close once the future recipe, owners,
and observable oracles are sound. The remaining static handoff defects F1/F3/F4
still prevent closure in this candidate.

I withdraw the causal explanation for the discarded `awk` command's empty
output. I did not independently establish why it emitted no rows. Retain only
the exact attempted invocation/result, its policy violation and discarded
status; the native Git tree reproduction and direct comparisons replace it as
evidence.

## Independent correction review — iteration02 candidate (2026-12-16)

Reviewed exact planning candidate `a85b7e97bb1bd5e23c8c4794c1ad5fea765d3d24`
(tree `76db9b68e7ed10fc59ddebb895921b1cd9c0d076`) against CDC directive02
`4495d9148b7cd46a91d2369b34b9447cdae11a63`. The candidate is committed on
`planning`; worktree status was clean and `git diff --check` from its parent
returned 0. I read the complete directive, changed feasibility handoff, matrix,
release-manifest changes, iteration02 close addendum, current S02 plan/ledger/
prepared prompt, and all changed population artifacts. No candidate or
canonical files were modified. The four disclosed EOF blank normalizations in
the handoff, S02 prompt, ledger and plan are included in the candidate; the
candidate-wide whitespace check is clean.

### Fresh checks and retained evidence

Fresh native checks against frozen upstream checkout
`/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream` at
`b3ad39a947fe6ee48dd5e9958959e24964dac430`:

- `git ls-files 'www/src/content/reference/**' | cmp - <candidate index>`
  returned 0: all 128 reference paths now resolve repository-root-relative.
- A direct `rg`/`sort`/`uniq` private-symbol query compared with
  `v4-private-symbol-frequency.txt` returned 0: 45 distinct names and their
  counts reproduce.
- Subtracting the candidate's runner, manual and support indexes from tracked
  `test/**`, then comparing with `v4-test-out-of-scope-paths.txt`, returned 0.
  Direct counts remain 126 total = 88 configured + 27 manual + 3 support + 8
  remainder.
- Direct `rg -n '\bthis\.skip\s*\(' ...` finds the same eight sites as the
  candidate query, but `cmp` returned 1 because the candidate orders
  `unit/swap.js` before `unit/ajax.js`, while the direct path-sorted query emits
  `unit/ajax.js` first. `diff -u` showed only that row-order difference; the
  eight records and their text are otherwise identical. Thus skip coverage is
  present, but the manifest's “direct source query output” wording is not
  byte-reproducible from the ordinary direct `rg` invocation unless the
  generation/order command is recorded or the artifact is normalized to that
  output.
- Source `src/htmx.js` lines 430–445 directly confirm `HX-Source` via the
  lowercased tag/encoded identifier helper, the ordinary `HX-Request`,
  `HX-Current-URL`, `Accept`, and conditional `HX-Boosted`; matrix row
  V4-HTTP-HEADERS-STATUS now enumerates those fields and the conditional target,
  history, request-type and SSE cases. This adequately repairs the previous
  HC-02 header inventory gap.

Identity, registry tar/hash and 73-file direct package correspondence, full
88-path/case/per-file population comparison, source pin, prior v2 pin/receipt
readback, semantic body witnesses, and six-HC historical context are retained
from the first-review and completion records above, not represented as fresh
runs here. Their inputs and criteria are unchanged. No tests, compiler, build,
dist, package resolver, browser, runtime, install, CI, or Slice02 action ran.
Current S02 remains a prepared, unissued draft with HF-01–HF-04 open.

### F1–F10 disposition

- **F1 — corrected.** Sentinel C now distinguishes finite POST from persistent
  GET Fetch/ReadableStream. It specifies `sse.releaseOn:end`, an unnamed swap,
  named `hx:release` frame with empty data and blank terminator, observable
  request/indicator/queue release before EOF, a later second frame on the same
  open response, and terminal close afterward. It rejects `after:request` as
  the release oracle and cites the source/tests as provenance only.
- **F2 — corrected.** Current candidate ledger uses the four HF-01–04 IDs,
  all open; the S02 plan and prompt identify the immutable v2 lineage and do
  not promote historical accepted v2 outcomes to v4 acceptance.
- **F3 — corrected.** The changed S02 links resolve from S02 to the intended
  Slice01 handoff, manifest, matrix, close and review files. Direct `realpath`
  checks succeeded for those targets.
- **F4 — mostly corrected; handoff remains incomplete as detailed below.** The
  handoff pins classic, ESM and SSE assets with hashes, separates Lykn README
  guidance from upstream controls, describes an owned archived compiler source
  snapshot and fixture-local Cargo target, and defines graph/runtime/body
  observations rather than trusting source-map names. Current source pin and
  toolchain separation are consistent. The consumer path/config/cwd mismatch
  remains unresolved.
- **F5 — incomplete.** Header, event, configuration, API, documentation and
  private-symbol inventories are materially improved. The 45-symbol query
  reproduces. However, the matrix's `V4-SOURCE-SEAMS` named semantic mapping
  omits `htmx.__buildIdentifier`, although it is one of those 45 names and is
  used by `src/htmx.js:420,432–439` to construct `HX-Target` and `HX-Source`;
  its unit cases are `test/tests/unit/headers.js:111–131`. The file-level
  reverse group includes `headers.js`, but the promised per-symbol semantic
  list does not assign this symbol. Add that explicit name to the request/header
  source-seam mapping. Other private names are enumerated in the corrected
  groups.
- **F6 — corrected with a small artifact-precision note.** This candidate adds
  no prohibited helper logic. The earlier discarded `awk` attempt is properly
  qualified: its actual invocation/result and policy violation remain, with no
  unsupported cause. The skip query contains the right eight source rows but
  needs its direct-output ordering claim repaired as recorded above.
- **F7 — corrected in substance.** All eight runtime skip sites, their
  conditions/reasons, owners and re-entry guidance appear separately from two
  `it.skip` declarations and 1,846 lexical starts. The two trigger loops are
  kept separate. Only the query-output ordering precision remains.
- **F8 — corrected.** The exact eight out-of-scope tracked paths are directly
  reproduced and classified: benchmark as Arc10 non-conformance provenance,
  runner config as selector, and the six demo HTML inputs.
- **F9 — corrected.** Direct `cmp` confirms all 128 paths are
  repository-root-relative.
- **F10 — corrected.** The release-manifest correction states 17 extension
  basenames and 51 shipped `.js`/`.min.js`/`.min.js.map` files; previous direct
  tar/tree evidence for those counts and 73 total package files remains
  applicable. Brotli files are correctly identified as checkout-only.

### Remaining handoff findings

**C1 — HF-02 has no bounded specimens or discriminators for its promised
native interop.** The current S02 ledger says HF-02 must prove host-reference
identity/mutation, callback receiver, Promise/finalization and stream
ownership, but the handoff's Sentinel D and the prepared prompt describe only
distinct marker modules, imports, package exports and package graph/effects.
Those markers cannot establish any of the four host interop semantics, and no
other sentinel supplies a surface-Lykn specimen plus exact expected observation
and failure discriminator for each. Add a small real host interop fixture
specification (without a fake htmx/SSE host) or narrow the HF-02 criterion
through the proper numbered planning correction. Until then, the S01 packet
does not provide the concrete HF-02 oracle it claims.

**C2 — the consumer workspace paths are internally inconsistent.** The
handoff first places consumers under `fixture/` and calls the third home
`fixture/consumer`; the later commands, consumer config and compile paths use
`consumer/none.lykn`, `consumer/deno.json` and `consumer/*.lykn` from the
fixture-workspace root. The S02 plan/prompt further say `fixture/consumer` but
put generated consumer outputs under root `target/lykn/consumer`. Since config
resolution and staged-package-relative paths depend on this base, a future
worker cannot follow the packet without choosing a directory layout. Declare
one exact fixture tree, config file location and working directory, then make
all source, config, stage, compile, graph, run and bundle paths relative to it.

**C3 — the reverse-map semantics omit one named private symbol.** This is the
`__buildIdentifier` omission under F5. The exact header behavior is otherwise
mapped with the `headers.js` runner group and the direct source witness.

### HC-01–HC-06 and bubble-up

- **HC-01:** proposed attested done, using retained independent reproduction
  of frozen tag/tree/archive, registry integrity and all 73 shipped paths and
  bytes. The correction does not change those inputs; no rebuild or runtime
  result is implied.
- **HC-02:** keep open pending the explicit `__buildIdentifier` semantic
  mapping and repair of the query's “direct output” provenance. The 126-path
  partition, reference base, counts, header semantics and grouped 88-runner
  mapping are otherwise accounted for; grouped mappings are acceptable when
  membership and semantics are precise.
- **HC-03:** no-op; Operator-owned application identity/migration remains
  untouched.
- **HC-04:** keep open because C1 and C2 leave the proposed static S02 handoff
  incomplete. Lack of S02 runtime/build execution is not itself an S01 blocker;
  the missing static recipe/oracles are.
- **HC-05:** proposed attested done for retained v2 lineage and Arc02/Arc03
  follow-up crosswalk under the immutable historical records already reviewed.
  No v2 result is v4 evidence and no historical run was repeated.
- **HC-06:** keep open pending C1/C2 because the future HF-02/HF-03/04 fixture
  and observation route is not yet unambiguous. The Arc05 standalone minimum
  table is present and clearly future-owned; no Arc05 gate is represented as
  completed.

No silent drop was found in the eight-file remainder or 128-reference
population. The one specific semantic omission is `__buildIdentifier` in the
source-only symbol mapping; the two static handoff omissions are the absent
HF-02 native interop specimen/oracles and inconsistent consumer directory
bases. HF-01–04 stay open and unissued. HC-01/03/05 dispositions above are
bounded to static evidence; the rest of v4 parity, generated package behavior,
browser/native proof, Arc05, documentation/book, maintainers and Operator
acceptance remain open.

**Verdict: return this candidate for a numbered correction; do not accept the
Slice01 v4 close or issue/execute Slice02.** Correct C1–C3 and make the skip
query provenance reproducible. No runtime work or scope expansion is needed
for this static S01 correction.

### Intake-authority clarification (2026-12-16)

The prepared S02 prompt's bounded required-full list names the previously
current CRC sections “Completion-pass additional findings and corrections,”
“Updated verdict and row accounting,” and “Factual qualification before
canonical import.” Those were appropriate when that prompt was drafted, but
this correction review now supersedes them for the exact candidate under
review. If CDC prepares another numbered corrective prompt, its intake must
direct the worker to the latest accepted S01 close and current independent CRC
verdict, while treating rejected review sections as provenance. The present
candidate remains unissued, so this is a prompt-coherence correction for any
re-entry; it does not create another review quota or require S02 execution.

## Independent correction review — iteration03 candidate (2026-12-16)

Reviewed exact local planning candidate
`3cc9f5569aa200d1dbd4f98f5f4f504cbc23f010`, tree
`30238e4750b2c19ce0a713a81186f3e50bfca004`, implementing iteration03 from
`af8b6b92`. Planning `HEAD` is `4bf1d541ae6d71332ce4a93e91dcc0a2b48ccc6b`;
the worktree is clean. It is ahead 12 and behind 9 relative to the displayed
tracking ref. This is publication state only: I neither synced nor changed any
ref. Candidate-wide `git diff --check` from the parent returned 0.

I read directive03, the exact diff from `a85b7e97`, all changed portions of the
handoff, matrix, manifest, skip query, closing addendum and S02 plan/ledger/
prepared prompt. I checked the current S02 prompt's authority rule and the
specific interop/source citations against local source commit
`c12e0da7373079be16b7f06a6cf45687a486242c`. That source worktree reports clean
`release/0.6.x`; the committed `lib/htmx/README.md`, functions/closures guide,
JS interop source tests, async/concurrency IDs 19/20/23/27, and error-handling
ID-11 plus surface `try/catch/finally` guidance match the cited material. The
source commit is available in this named local checkout but absent from current
GitHub tracking refs. The packet correctly assigns external artifact/ref
availability or approved re-pin/comparison to the future compiler owner; no
push or re-pin is inferred.

### Affected checks and retained evidence

Fresh direct checks:

- The normalized skip query was regenerated by
  `LC_ALL=C rg --no-heading -n '\bthis\.skip\s*\(' test/tests | LC_ALL=C sort`
  from the pinned upstream root and compared to the candidate index; `cmp`
  returned 0. It contains eight path-sorted records.
- The query-derived private-symbol frequency list compared with
  `v4-private-symbol-frequency.txt`; `cmp` returned 0. All 45 distinct names
  remain present, and the matrix now explicitly maps
  `__buildIdentifier` (`src/htmx.js:420,432–439`,
  `test/tests/unit/headers.js:111–131`) to the public `HX-Source`/`HX-Target`
  oracle without exposing a private API.
- Candidate scratch has 25 regular files by direct `find ... -type f | wc
  -l`; `find ... -type f -empty` returned no paths. This independently checks
  the disclosed file-count/empty-file metadata. I do not rely on CC's preserved
  `find -exec sh -c 'test -s'` aggregate exit as proof that every predicate
  succeeded.
- Changed Slice01 relative links from S02 resolve to the candidate manifest,
  matrix, handoff, closing report and CRC record. Three disclosed EOF blank-line
  normalizations are in the candidate; the full diff check is clean.

The four HF-02 specimens are concrete and distinguish the promised boundaries:

1. Actual mutable `Headers` and `FormData` references cross a typed Lykn `:any`
   function, identity is checked with the source `js:eq` comparator, and a
   same-origin real POST receipt checks the mutated values.
2. A real DOM wrapper/child click checks the bound registration path,
   `currentTarget`/`target`, exact callback reference removal and no second
   invocation. The spec correctly avoids claiming dynamic `this` for Lykn's
   arrow `fn`.
3. A server records entry and withholds response headers while the fetch
   promise stays pending; a real no-reason `AbortController.abort()` must yield
   `AbortError`, then one `finally`, then caller `after-await`, before the
   explicit server-gate release. The packet distinguishes this from body-read
   rejection and records server and browser receipts.
4. The real response stream withholds byte A9 until the actual first reader
   observes C3 and acknowledges it. A surface async generator/`for-await` path
   checks the two actual bytes, incremental TextDecoder output/final flush and
   reader lock state. Timeout/coalescing is disclosed as inconclusive, not
   simulated; the route is not represented as upstream SSE parsing.

These are sufficiently bounded static oracles for HF-02. None was compiled or
executed in this review. The exact `/absolute/probe` tree is consistent across
handoff, plan and prompt: source workspace and source-broken are separate from
sibling consumer-good/consumer-broken; each consumer owns its config, staged
package and output paths; source build/server and both consumer command groups
name their cwd and config. The old v2 workspace-array form is explicitly
identified as historical shape, while all generated paths are rooted in the
new disposable probe. No remaining source/config/cwd mismatch was found.

Identity/archive and 73-file release correspondence, full case/reverse-map and
reference census, source-to-dist reading, Arc02/Arc03 historical crosswalk,
and Arc05 future-minimum table are retained from the earlier independent
reviews at the unchanged release/archive pins. They were not rerun and are not
called fresh here. The earlier pins remain upstream commit
`b3ad39a947fe6ee48dd5e9958959e24964dac430`, registry archive SHA-256
`4364721f369c5addcd305bb74f3ae48147e688cdcb02b004e0f9289abce5d1ae`, and
Lykn source `c12e0da7373079be16b7f06a6cf45687a486242c`. This task ran no tests,
compiler, build, dist, install, runtime, browser, HTTP probe, benchmark, CI or
Slice02 work.

### C1–C3, prior F1–F10, and intake authority

- **C1:** closed in the candidate's four native HF-02 specimens. Actual
  browser-native objects, server-controlled receipts/ordering, exact failure
  observations, timeouts and cleanup are specified and grounded in source
  guidance. They remain future evidence, not observed results.
- **C2:** closed. The exact `/absolute/probe` tree and all consumer/source
  cwd/config/output paths agree across the handoff, plan and prompt. The
  archived compiler snapshot/Cargo target are isolated; source-worktree
  cleanliness and current GitHub availability are represented separately.
- **C3:** closed. `__buildIdentifier` is among the 45 named semantic seams,
  sorted eight-site query reproduces exactly, and the prompt identifies the
  latest accepted S01 close/current CRC verdict as issuance authority. Rejected
  iteration01/02 reviews are provenance only; absence of an accepted iteration03
  close/review requires return to CDC.
- **F1–F10:** remain corrected as recorded in the preserved iteration02
  review: finite POST uses the `hx:release` before-EOF discriminator; current
  HF-01–04 stay distinct from v2; links, asset attribution, semantic map,
  method evidence, skip/site accounting, eight-path remainder, reference base
  and 17/51 extension counts are corrected. The newly sorted query resolves
  the earlier ordering-only issue.

The acceptance authority is now unambiguous: full handoff/manifest/matrix plus
the *latest accepted* iteration03 closing readback/HC disposition and CRC
candidate/verdict/HC walk. If those accepted records do not exist at issuance,
the prepared prompt says stop. Prior rejected reviews are explicitly
historical. The closing addendum's reading categories and relative paths are
consistent with this rule.

### Six-HC disposition and verdict

- **HC-01 — done, retained-reproduced.** The unchanged frozen release/tag,
  registry identity, integrity and 73-file byte/path correspondence were
  independently reproduced in the first-review record. No rebuild or runtime
  claim is included.
- **HC-02 — done, retained-reproduced plus fresh affected checks.** Prior full
  static population/case accounting remains applicable. This correction's
  45-symbol frequency and all eight sorted runtime-skip entries now compare
  exactly to fresh native queries; the named identifier has its semantic
  public oracle. No declaration is represented as executed.
- **HC-03 — no-op.** Application identity and migration remain Operator-owned.
- **HC-04 — done, fresh static handoff review.** HF-01–04 have named owners,
  bounded fixtures/oracles, source/build isolation, paths, failure signals and
  re-entry. Future S02 execution is not required to close this S01 handoff row.
- **HC-05 — done, retained-reproduced.** The Arc02/Arc03 v2-to-v4 follow-up
  crosswalk and immutable historical lineage remain as previously reviewed;
  v2 outcomes do not close v4 rows and were not rerun.
- **HC-06 — done, fresh static handoff review.** Four real upstream behavior
  sentinels, four separate native interop specimens, package feasibility,
  failure controls, Arc05 minimum cells and future owners/gates are explicitly
  covered. Nothing is claimed executed.

This is an independent review disposition, not a canonical ledger write. The
candidate close/ledger preserve all five non-no-op HC rows open pending CDC's
import and HC-03 no-op; CDC may close them only after that import. Current S02
HF-01–HF-04 remain open, with its prompt prepared, unissued and unexecuted.
Full parity, generated package outcomes, browser/native behavior, Arc05,
documentation/book, maintainer and Operator gates remain open with their named
owners. The local/remote planning divergence is publication-only and creates
no proof or integration action.

**Verdict: accept candidate `3cc9f5569aa200d1dbd4f98f5f4f504cbc23f010` for
CDC's bounded canonical import/closure.** No remaining static handoff defect
was found; no runtime or Slice02 execution is needed or authorized by this
review. Stop at the stated CDC import and parent-status boundary.
