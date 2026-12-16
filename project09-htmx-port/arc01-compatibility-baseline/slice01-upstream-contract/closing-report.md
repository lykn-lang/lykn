# Upstream contract closed

The static inventory covers htmx 2.0.11 and SSE 2.2.4 with the downstream application's 2.0.8
control. Independently reviewed evidence records 50 configured core test files,
862 ordinary declarations and one explicit skip. The SSE case index has 28
declarations. Four core support JavaScript files and 68 manual HTML files are a
separate source inventory. All four HC rows are closed at source-accounting
strength. [Independent verification](crc-verification.md)

The initial [source receipt](artifacts/upstream-inventory.md) is preserved.
The final [manifest](artifacts/manifest.md),
[contract catalog](artifacts/api-contract-catalog.md),
[behavior matrix](artifacts/behavior-matrix.md),
[case index](artifacts/case-index.tsv),
[reverse file map](artifacts/test-file-behavior-map.md),
[consumer census](artifacts/downstream-consumer-census.md),
[downstream application oracle crosswalk](artifacts/downstream-consumer-oracles.md) and
[feasibility readback](artifacts/feasibility-decision-readback.md) are the
handoff to Slice02 and the later port. Nested/dynamic assertions and real
browser outcomes remain for their owning proof and implementation arcs.

The published SSE source, script and notice match the checked-in downstream application bytes.
An official repository source is byte-identical and provides the retained
test cases. The registry's reported Git commit was inaccessible in the
official repositories. Release ancestry stays unverified. The exact npm
release remains the execution oracle.

[Slice retrospective](cdc-retrospective.md)

## v4.0.2 candidate close addendum — source accounting only

**Candidate state:** CC has completed the bounded static contract and proposed
handoff in its owned scratch directory. This addendum does not replace the
historical v2 close above, alter the canonical planning ledger, close any
runtime requirement, authorize Slice02, or claim independent reproduction.
Fresh CRC and CDC disposition remain pending. The assigned objective for this
candidate was identity, exhaustive static contract/test/doc accounting,
crosswalk and a concrete unissued Slice02 handoff; all were completed here.

### Intake, reading and readback

The full durable iteration01 assignment was read at commit
`de2887e21e4e5aac691347bd1ec2e509fea11df4`. Its required Slice01 plan/ledger,
Arc01 plan, Project09 plan, original v2 close and source/retarget research,
CRC close, API catalog, behavior matrix, case-file map, feasibility readback
and all cited source inputs were read. On CDC instruction, the binding
Project09 plan sections “Package and engineering direction” and
“Compatibility decisions carried into delivery” were additionally read with
the downstream ownership handoff. Arc02 follow-ups, Arc03 plan/ledger and
historical work were read for retention and applicability. Required skills
were loaded: collaboration-framework, agent-coordination entrypoint,
work-verification plus its evidence-strength and row-closure guidance,
testing validation gates, project-management plus its planning/closing/iteration
guides. Source guidance was read from the explicitly named `release/0.6.x`
worktree at `c12e0da7373079be16b7f06a6cf45687a486242c`: Lykn skill, philosophy,
host contract, functions/closures, async/concurrency and CLI guides. No
required intake component was unavailable.

Full frozen upstream inputs were confirmed: clean detached checkout and v4.0.2
tag commit `b3ad39a947fe6ee48dd5e9958959e24964dac430`; registry metadata
`htmx.org@4.0.2` reports the same gitHead, 73 files, BSD-0-Clause, main
`dist/htmx.js`, module `dist/htmx.esm.js`, types `dist/htmx.d.ts`, and no
exports map. The acquired tarball SHA-256 is
`4364721f369c5addcd305bb74f3ae48147e688cdcb02b004e0f9289abce5d1ae`; its
computed SHA-512 SRI agrees with registry integrity. A direct recursive
comparison of extracted package to checkout found all 73 shipped regular
files byte-identical with no tar-only path. Whole-tree `git ls-tree` inventory
retains 973 entries. Selected `src`, `dist`, tests and www subtree IDs and
source/package hashes are in the candidate manifest. Input asset paths and
outputs are archive/tree-relative; scratch persistence is not a reproducibility
dependency.

### Denominators and surface mapping

The runner config selects 88 exact `test/tests/**/*.js` files. The independent
static declaration query records 1,846 lexical starts: 1,844 non-skipped and
two explicit `it.skip` declarations at `test/tests/attributes/hx-get.js:19`
and `test/tests/end2end/basic-history.js:149`; no `.only` or `.todo` found.
The two lexical declarations in `hx-trigger.js` at lines 76 and 140 each sit
inside a loop with two alternatives, so possible additional registrations are
separate from the lexical denominator. Assertions, dynamic runtime outcomes,
and executions are not counted. All 88 paths and counts, plus every declaration
path/line/title, are in the query outputs alongside a reverse map to stable
V4-* rows.

The inventory separately covers 27 manual paths; three `test/lib` support
files; six out-of-glob HTML demo inputs (`test/test.html`, `test/debug.html`,
and four `test/scratch/*.html`); the full 128-file `www/src/content/reference` declaration and
index population; 30 docs/extension/navigation files (28 docs and extensions,
plus `docs.md` and `docs-nav.html`); all 17 `src/ext` files; and 73 registry
archive members. The first draft counted 28 guide pages without the reference
tree; CDC identified this gap before freeze. The full reference tree now maps
by attribute/header/event/config/method/tag semantics to finite stable matrix
IDs. Core API/config/event/type inventories are recorded with their exact
members; all live interfaces are Arc10-owned while core hook dependencies
remain explicit. Other www content is excluded as release-site material, not
silently omitted public declarations.

The complete tracked test tree separately records unconfigured inputs and
mocked upstream cases. Test helpers and the mock replay test are provenance,
not acceptance evidence. CI and package recipes were inspected but not run.
`ci.yml` invokes a root frozen Bun recipe, while the pinned tree has no root
`bun.lock`; root `package-lock.json` and separate www lockfiles are tracked.
The workflow's lock mismatch is recorded as an unresolved input limitation.

### Static source readback and handoff

The contract matrix preserves these discriminators: runtime extension
registration returns false for denied/duplicate and undefined on success while
the declaration says void; current ESM initialization uses document before a
guarded window adapter; SSE cursor handles empty reset and NULL ignore; server
replay remains server-owned; finite SSE takeover skips ordinary
`after:request`, awaits extension promise, and releases request ownership before
stream completion; root Lykn source metadata exports only `./mod.js`; accepted
v2 root-plus-SSE scratch evidence is historical, and its npm descriptor omitted
SSE. These are source/readback observations only, not browser or package results.

Four candidate next-slice sentinels are prepared: native request/context with
real server receipts and selected fragment/sibling control; held response
abort/race plus browser history refetch; finite POST and persistent GET SSE with
cursor/reconnect and correct release observables; actual Lykn build/dist and
fresh staged no-import/root/root-plus-SSE/broken-sibling consumer cases. The
handoff identifies each source discriminator, expected observable and owner,
and explicitly leaves runtime behavior open. Actual generated artifacts, native
network, history, SSE, host interop, package resolution, browser formats, CDN,
complete parity, app adoption, guide/book and human acceptance remain unrun or
separately owned.

### Command record, row dispositions, and preserved state

Only native read-only Git/tar/hash/find/rg/sed/wc/recursive-diff inspections and
copy operations into the owned `/private/tmp/lykn-p09-v4-contract-cc.20261215`
scratch area were used. Relevant outputs and exact path populations are retained
there. Upstream checkout status was clean. The following direct checks were
repeated from that exact checkout and exited 0:

```text
git ls-tree -r --name-only HEAD | wc -l                                  -> 973
git ls-files 'test/tests/**/*.js' | wc -l                                -> 88
rg -n '^[[:space:]]*(it|test)(\.[[:alpha:]]+)?[[:space:]]*\(' test/tests -g '*.js' | wc -l -> 1846
git ls-files 'test/manual/**' | wc -l                                    -> 27
git ls-files 'test/lib/**' | wc -l                                       -> 3
git ls-files 'www/src/content/reference/**' | wc -l                      -> 128
git ls-files 'www/src/content/docs/**' 'www/src/content/extensions/**' 'www/src/content/docs.md' 'www/src/content/docs-nav.html' | wc -l -> 30
git ls-files 'src/ext/**' | wc -l                                        -> 17
shasum -a 256 /private/tmp/lykn-p09-v4-plan.O7fjWypm/registry.tgz         -> 4364721f369c5addcd305bb74f3ae48147e688cdcb02b004e0f9289abce5d1ae
```

The registry path list has 73 entries; the extracted-file SHA-256 manifest has
73 rows. Direct package/check-out comparison found no byte differences for
shared paths and no package-only paths; the upstream checkout contains extra
non-package files. There were no tests, browser, compiler, build,
dist, install, external network call, CI, source gate or package recipe ran.
There were no command failures in the completed inventory; one first attempt to
construct a patch had a context mismatch and authored no files, then the patch
was reapplied against the exact existing text. No canonical planning or source
files were written.

Candidate HC-01 disposition: **proposed attested done**, based on exact Git/tag,
registry integrity, 73-file equality, whole-tree and selected hash accounting.
Fresh CRC reproduction still pending. HC-02: **proposed attested done** for
finite static surface, test, reference, manual, support and reverse mapping;
no execution is implied. HC-03: **no-op**, preserving the Operator-owned
application migration decision. HC-04: **proposed attested done** for four
bounded sentinels, concrete evidence and owners; execution remains open. HC-05:
**proposed attested done** for Arc02/Arc03 history applicability and preserved
v2 rows. HC-06: **proposed attested done** for requirement-linked fixtures,
signals, source bytes and handoff. All canonical v4 HC ledger rows remain open
pending independent CRC and CDC disposition. There is no independently
reproduced v4 runtime acceptance.

The original v2 close bytes were copied exactly before this addendum; canonical
v2 artifacts and HF-01–04 statuses were not changed. Candidate Slice02 files
retain the v2 plan/ledger prefixes and append an unissued v4 amendment with
V4-HF-01–04 open. A new prepared `cc-prompt-iteration01.md` repeats the Lykn
logic policy, forbids Python, keeps the original v2 prompt intact, and requires
fresh CRC. No Slice02 execution occurred. The source citation checker is
inapplicable to planning; CRC must directly inspect candidate relative links
and anchors. Planning has no Makefile.

### Candidate artifact list

- `artifacts/v4-release-manifest.md`
- `artifacts/v4-contract-matrix.md`
- `artifacts/v4-feasibility-handoff.md`
- `v4-release-tree.tsv`, `v4-registry-tar-list.txt`,
  `v4-registry-files.sha256`
- `v4-runner-paths.txt`, `v4-case-file-counts.txt`,
  `v4-static-case-census.txt`, `v4-all-test-paths.txt`,
  `v4-manual-paths.txt`, `v4-test-support-paths.txt`,
  `v4-relevant-test-paths.txt`, `v4-hidden-source-seams.txt`
- `v4-versioned-doc-paths.txt`, `v4-reference-paths.txt`
- `candidate-slice02/slice-plan.md`, `candidate-slice02/ledger.md`,
  `candidate-slice02/cc-prompt-iteration01.md` (prepared/unissued)
- `closing-report-v4-candidate.md` (this addendum follows byte-preserved v2)

Candidate status is **ready for independent review, not accepted**. CRC should
inspect identities, full case reverse map, all 128 reference paths and their
stable IDs, planning links/anchors, source witnesses, preserved v2 bytes and
the prepared open Slice02 rows. CDC imports or revises only after review.

## Corrective pass 1 — append-only disposition (2026-12-15)

This section records the issued iteration02 correction in the new scratch
`/private/tmp/lykn-p09-v4-contract-cc.iteration02.20261215`. The preceding v2
and first v4 candidate sections are preserved byte-for-byte. The earlier
candidate's inaccurate statements about additive `V4-HF-*` rows, source-home
build output, incomplete runtime skip/public inventory and invalid handoff link
are first-return history only; the corrected material below supersedes those
claims for review. No canonical plan, ledger, source file or index was changed.

### F1–F10 correction walk

- **F1 — corrected in handoff §Sentinel C.** Finite POST explicitly uses
  ordinary-request `sse.releaseOn:end`, sends one unnamed HTML fragment while
  the stream stays open, then `event: hx:release` with empty `data:` and a
  terminating blank line; it observes `htmx:finally:request`, indicator and
  control/queue release before EOF, sends a second fragment on the same open
  response, then closes. It does not use `htmx:after:request` as the release
  signal. The separate persistent GET uses Fetch/ReadableStream, not
  EventSource. Source/test citations are explicit and are not outcomes.
- **F2 — corrected in candidate S02 plan and ledger.** The living candidate
  has only HF-01–HF-04, all `open`, with v4 scope and v2-lineage references.
  It does not introduce parallel `V4-HF-*` IDs or let historical accepted v2
  rows close v4 work. The immutable v2 planning input is commit
  `de2887e21e4e5aac691347bd1ec2e509fea11df4`.
- **F3 — corrected and checked.** The plan and prepared prompt point to
  `../slice01-upstream-contract/artifacts/v4-feasibility-handoff.md`. That
  exact target exists in the canonical planning tree. Other new relative
  links in the candidate plan resolve to the full Slice01 manifest and matrix;
  the historical v2 path is plain provenance at the immutable commit, not a
  false sibling link. CDC/CRC should repeat the direct path check on import.
- **F4 — corrected in handoff, plan and prompt.** The handoff pins all three
  control asset paths and hashes, attributes cold ESM/browser.js/IIFE guidance
  to the Lykn README at source commit `c12e0da7373079be16b7f06a6cf45687a486242c`,
  and separates unmodified upstream behavior control from Lykn marker-package
  compiler/module/graph evidence. The build recipe uses an owned archived
  source snapshot and fixture-local `CARGO_TARGET_DIR`, gives exact Cargo,
  build/dist and consumer outputs, cached-offline then locked normal retrieval
  behavior, actual resolver/runtime/bundle commands, a broken-sibling control,
  and Arc05 minimum acceptance cells. The real browser/build steps remain
  proposed, not executed.
- **F5 — corrected in `v4-contract-matrix.md`.** Public attributes, request and
  response headers, typed event names/details, configuration members, APIs,
  HxLive declaration surface, docs and 45 test-referenced source-only symbol
  names resolve to stable `V4-*` rows. Named source/type/documentation
  differences are preserved as differences rather than silently normalized.
  HxLive runtime ownership remains Arc10; only required core hooks remain in
  Arc09. This is an attested mapping for CRC's semantic audit, not an independent
  closure.
- **F6 — corrected in this record.** The indexes are direct native Git/tar/
  `rg`/`sort`/`uniq`/`cmp`/hash query outputs. Markdown and Lykn artifacts were
  authored with `apply_patch`; no reusable script or helper was created. A
  failed patch-context match wrote nothing. One initial skip comparison ran
  `rg` with an absolute search root and therefore emitted absolute prefixes;
  the root-relative direct query was rerun from the pinned checkout and then
  compared successfully. An earlier query started from the wrong working
  directory and left two empty scratch query outputs; both were regenerated
  from the pinned checkout before use. The initial faulty iteration01 query
  that missed runtime skip calls is superseded by the recorded corrected
  eight-site query. None of these scratch query errors touched canonical or
  source paths.
- **F7 — corrected.** `v4-runtime-skip-sites.md` identifies each of eight
  `this.skip()` sites, enclosing case/title, line, reason/condition and owner/
  re-entry. There are six conditional and two unconditional runtime calls,
  distinct from two declaration-level `it.skip` sites and from 1,846 lexical
  declaration starts. The two known two-alternative trigger loops are separate
  possible expansions. A no-match registration query found no `.only`, `.todo`
  or `.each` forms in its declared patterns; dynamic/unknown execution and
  registration are not inferred closed. These are census facts, not test
  outcomes.
- **F8 — corrected.** The exact eight-file remainder after 88 configured,
  27 manual and three support paths is retained and classified. The hx-live
  benchmark is Arc10 non-conformance provenance; the web runner config is a
  selector; test/test.html, test/debug.html and four test/scratch HTML files
  are demo/manual inputs outside the runner/manual sets.
- **F9 — corrected.** `v4-reference-paths.txt` contains all 128 Git-root-relative
  `www/src/content/reference/...` paths. Direct `cmp` against pinned-tree
  `git ls-files` succeeded, so the index self-resolves from repository root.
  The 30 docs/extension/navigation inputs remain distinct from 28 content pages
  plus docs.md and docs-nav.html.
- **F10 — corrected.** There are 17 source extension basenames and 51 shipped
  registry extension files (each `.js`, `.min.js`, `.min.js.map`); direct tar
  listing counted 51. Brotli `.br` files are checkout assets and are not
  registry members. The 73-file registry denominator and first CRC archive/hash
  reproduction remain the applicable historical evidence; no rebuild occurred.

### Actual correction checks and intake readback

The upstream input remained detached at
`b3ad39a947fe6ee48dd5e9958959e24964dac430`, with empty status. The Lykn source
input remained at clean commit `c12e0da7373079be16b7f06a6cf45687a486242c`
and `rust-toolchain.toml` specifies 1.97.0. Repeated direct checks from the
upstream checkout gave:

```text
git ls-files 'www/src/content/reference/**' | cmp - /private/tmp/lykn-p09-v4-contract-cc.iteration02.20261215/v4-reference-paths.txt -> 0
rg -n '^[[:space:]]*(it|test)(\.[[:alpha:]]+)?[[:space:]]*\(' test/tests -g '*.js' | wc -l -> 1846
rg -n '\bit\.skip\s*\(' test/tests -g '*.js'                                   -> 2 declarations
rg -n '\bthis\.skip\s*\(' test/tests -g '*.js' | cmp - /private/tmp/lykn-p09-v4-contract-cc.iteration02.20261215/v4-runtime-skip-query.txt -> 0
rg -o --no-filename 'htmx\.__[[:alnum:]_]+' test/tests -g '*.js' | sort | uniq -c | sort -k2 | cmp - /private/tmp/lykn-p09-v4-contract-cc.iteration02.20261215/v4-private-symbol-frequency.txt -> 0
comm -23 <(git ls-files 'test/**') <(cat /private/tmp/lykn-p09-v4-contract-cc.iteration02.20261215/v4-runner-paths.txt /private/tmp/lykn-p09-v4-contract-cc.iteration02.20261215/v4-manual-paths.txt /private/tmp/lykn-p09-v4-contract-cc.iteration02.20261215/v4-test-support-paths.txt | sort) | cmp - /private/tmp/lykn-p09-v4-contract-cc.iteration02.20261215/v4-test-out-of-scope-paths.txt -> 0
rg -n '\.(only|todo|each)\b|\b(it|test)\s*\.\s*(only|todo|each)\b' test/tests -g '*.js' -> exit 1, no matches
git ls-files 'test/**' | wc -l                                               -> 126
git ls-files 'test/tests/**/*.js' | wc -l                                    -> 88
git ls-files 'test/manual/**' | wc -l                                        -> 27
git ls-files 'test/lib/**' | wc -l                                           -> 3
git ls-files 'src/ext/**' | wc -l                                              -> 17
tar -tzf registry.tgz | rg '^package/dist/ext/' | wc -l                        -> 51
git ls-files docs/extensions/navigation population | wc -l                     -> 30 (28 pages)
shasum -a 256 dist/htmx.js                                                     -> 2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3
shasum -a 256 dist/htmx.esm.js                                                 -> de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83
shasum -a 256 dist/ext/hx-sse.js                                               -> e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39
shasum -a 256 registry.tgz                                                     -> 4364721f369c5addcd305bb74f3ae48147e688cdcb02b004e0f9289abce5d1ae
```

The exact source request/header, extension takeover/release, declaration,
documentation, hx-sync race, runtime skip bodies and complete SSE release tests
were read back against the frozen tree. The first CRC completion record at
`slice01-upstream-contract/crc-verification.md` independently reproduced the
tag/tree/archive, all 73 registry checksums and path/byte correspondence, and
counts including the 88 configured paths, 126 tracked test paths and all 128
reference paths; its dated F5–F10 and qualification sections are the prior
review evidence, not a new review of this correction. The v2 record at commit
`de2887e...` remains historical, not a v4 run.

Intake coverage: the full issued `cc-prompt-iteration02.md`, current Slice01
`slice-plan.md` and `ledger.md`, CDC directive01, first iteration01 prompt,
current S02 plan/ledger and the complete applicable v2 close/review/prompt
sections were read. The complete 520-line Slice01 `crc-verification.md` was
read, including first review, completion pass, all F1–F10 findings, six-HC
walks, updated verdict and factual qualification. Project plan package and
engineering direction plus compatibility decisions, Arc01 source build/dist
gate, and the live source pin/README/package metadata were included. The full
frozen release tree and registry input identities were rechecked; source reads
covered exact core request/header/finalization and hx-sync paths, full SSE
parser/release/reconnect/cleanup, declaration fields and interfaces, request/
header/history/SSE references, the eight skip case bodies, and complete
`test/tests/ext/hx-sse.js:1639–1765`. Closure intake followed the collaboration
framework project-management README and closing-slices guide, work-verification
evidence/row-closure/silent-drop/independent-review guidance, testing validation
guidance, repository `AGENTS.md`, and Lykn source philosophy/module guidance.
No opaque “all history” claim is made. Planning tree status was clean when
checked. The active source
worktree contained four pre-existing untracked `candidate-build.*` and
`candidate-dist.*` files; they were neither read as evidence nor modified.

### HC-01–HC-06 candidate disposition

- **HC-01:** proposed attested done for static identity/archive/file accounting
  after the F10 correction. Earlier CRC independently reproduced the exact
  tag/tree/archive, 73 hashes and byte/path correspondence; source-to-dist
  rebuild, browser/CDN and package execution remain absent. Fresh CRC must verify
  the correction and record the prior evidence pin.
- **HC-02:** proposed attested done for the corrected finite static inventory,
  exact 126-path partition, 1,846 lexical declarations, distinct skip/loop
  accounting, full 128-reference denominator, stable public/type/doc rows and
  source-only seam names. Independent semantic/case reverse review remains for
  CRC. No execution result is claimed.
- **HC-03:** no-op; downstream application identity/migration remains Operator
  owned and was not inspected.
- **HC-04:** proposed attested done for a concrete bounded static handoff with
  four sentinel families, exact assets, source-backed discriminators, real
  build/dist/consumer route, Arc05 minimum cells and failure/re-entry ownership.
  Per CRC factual qualification, future Slice02 runtime/build execution is not
  itself a missing S01 proof once this handoff is independently accepted.
- **HC-05:** retained-v2 mapping is present, with accepted v2 history anchored
  to the immutable old records and no promotion into v4. The broad Arc02/Arc03
  ownership/follow-up reconciliation was not newly re-executed; keep this
  proposed and require CRC/CDC to confirm the crosswalk and current owners.
- **HC-06:** proposed attested done for matrix-linked upstream assets, four
  bounded sentinel plans, exact observation/failure signals, fixture layout and
  Arc05 ownership. Static only; CRC's prior qualification says runtime is not
  an S01 blocker once the recipe and oracles are sound.

All six canonical HC rows remain **open** pending fresh CRC and CDC disposition.
All four candidate Slice02 HF-01–HF-04 rows remain **open**. The candidate is
prepared/unissued; Slice02 actions have not run.

### Exact frozen candidate file set and remaining limits

The freeze contains exactly these 25 authored/retained files:

- `artifacts/v4-contract-matrix.md`, `artifacts/v4-feasibility-handoff.md`,
  `artifacts/v4-release-manifest.md`
- `candidate-slice02/cc-prompt-iteration01.md` (prepared, unissued),
  `candidate-slice02/ledger.md`, `candidate-slice02/slice-plan.md`
- `closing-report-v4-candidate.md` (v2 and first v4 prefixes preserved; this
  correction appended)
- `v4-all-test-paths.txt`, `v4-case-file-counts.txt`,
  `v4-hidden-source-seams.txt`, `v4-manual-paths.txt`,
  `v4-private-symbol-frequency.txt`, `v4-reference-paths.txt`,
  `v4-registry-files.sha256`, `v4-registry-tar-list.txt`,
  `v4-release-tree.tsv`, `v4-relevant-test-paths.txt`, `v4-runner-paths.txt`,
  `v4-runtime-skip-query.txt`, `v4-runtime-skip-sites.md`,
  `v4-skip-and-generation-query.txt`, `v4-static-case-census.txt`,
  `v4-test-out-of-scope-paths.txt`, `v4-test-support-paths.txt`,
  `v4-versioned-doc-paths.txt`

The four native HTTP/browser/compiler/package sentinel families, actual v4
runtime, Deno graph/runtime/bundle, current build/dist output, generated
consumer, complete behavior parity, all-browser delivery, full useful typing,
docs/book, maintainer and Operator acceptance remain future work under their
named owners. There is no source helper/index logic, no Slice02 execution, and
no full rebuild. No claim rests on an unavailable fake substrate. Candidate is
**frozen for the same independent CRC, not accepted or canonically imported**;
CDC owns import/commit and any numbered re-entry.

## Corrective pass 2 — append-only disposition (2026-12-16)

This addendum preserves the complete v2 close and first v4 correction above.
It records the second bounded correction against the issued iteration03
assignment. No source, canonical planning, upstream, or prior scratch file was
modified. The owned candidate is
`/private/tmp/lykn-p09-v4-contract-cc.iteration03.20261216`; the first two
frozen candidates remain intact.

### C1–C3 and source-precision walk

- **C1 — native interop oracle completed in the handoff and prepared S02
  prompt.** HF-02 now has four real native specimens: mutation and identity of
  actual `Headers`/`FormData` values with a server POST receipt; DOM callback
  `currentTarget`/`target` and exact handler-reference removal; pending Fetch
  abort while the server has not returned response headers, asserting
  `reject:AbortError` → `finally` → `after-await`; and ack-gated C3/A9
  `ReadableStream` consumption through a Lykn async generator, incremental
  `TextDecoder`, final flush and actual reader-lock release. Each has ordered
  actions, wrong outcomes, timeout, receipt fields and cleanup. These are
  specifications; none was executed. No fabricated host or mock is proposed.
- **C2 — exact fixture layout and cwd/config completed.** The handoff, S02
  plan and prompt share one `/absolute/probe` tree: exact compiler-source
  snapshot, source workspace plus separate broken-sibling control, and good
  and broken sibling consumers with their own `deno.json`, staged package,
  compile outputs and commands. The future CLI uses owned
  `CARGO_TARGET_DIR`; cached `--offline` is first, with ordinary `--locked`
  dependency retrieval only if the offline cache is unavailable. No command
  was run. The compiler/source and runtime evidence remain distinct from the
  unmodified upstream behavior control.
- **C3 — bounded intake and evidence precision completed.** The skip query is
  regenerated as a locale-stable, path-sorted eight-line result; it does not
  represent execution outcomes. The seam map and prepared prompt explicitly
  retain the private `__buildIdentifier` source seam while assigning public
  observation to `HX-Source` and `HX-Target`. The prompt's authority requires
  accepted iteration03 close and CRC verdict at issuance; prior rejected
  iteration01/02 reviews are reference-only. The four untracked candidate
  build/dist files are correctly attributed to the unrelated desktop checkout;
  their contents remain unread and they are not evidence. The newly needed
  `try/catch/finally` source guidance is bounded to error-handling ID-11 and
  the surface-forms guide section.

### Six-HC walk and current ledger state

- **HC-01:** prior identity/archive/checksum evidence remains pinned to the
  exact upstream release/archive; this correction did not rebuild it. Prior
  independent CRC evidence is retained as historical input, not represented as
  fresh verification.
- **HC-02:** the finite test/reference/public surface inventory and earlier
  source seam map are retained. This correction addresses the omitted named
  build identifier, but no behavioral execution or new independent census was
  performed.
- **HC-03:** no-op; application-specific downstream identity remains Operator
  owned and outside this assignment.
- **HC-04:** the concrete handoff now records C1 native specimens, C2
  reproducible layout/cwd/config and exact compiler retrieval conditions, and
  C3 source/query authority. It remains a proposal until fresh CRC review.
- **HC-05:** v2-to-v4 lineage and HF-01–04 IDs remain intact; v2 outcomes are
  historical and do not close current v4 rows. CDC/CRC retain cross-arc owner
  reconciliation.
- **HC-06:** four native upstream sentinel families and the separate native
  interop/compiler/package fixture remain concretely specified. Arc05 minimum
  cells and future browser/runtime/build gates remain open and unexecuted.

The canonical Slice01 ledger still has five HC rows **open** and HC-03 **no-op**;
there is no new closure attestation in this candidate. Current S02 HF-01–HF-04
are all **open** in the prepared ledger. The S02 prompt remains unissued and no
Slice02 action was performed.

**F1–F10 dispositions:** all ten first-correction findings remain corrected as
documented individually in the preserved “Corrective pass 1 — append-only
disposition” walk above. This pass adds no contrary change: F1–F4 source/event,
ID/link and evidence-separation corrections remain in force; F5–F10 static
inventory, intake and HC qualifications remain as recorded. The fresh C1–C3
findings are addressed above and await CRC confirmation.

### Intake, direct checks and limits

Read in full: issued `cc-prompt-iteration03.md`; current S01 plan/ledger and
the complete latest CRC review/completion/qualification material; current v4
handoff, manifest and matrix; prepared S02 plan, ledger and prompt; the exact
local source README/config/build/interop specimens used for this correction;
and the source sections cited in C1–C3, including error handling and surface
forms. Prior prompts and review records were consulted only for bounded
lineage, correction history and applicable dispositions. The exact source
authority remains local `release/0.6.x` checkout at
`c12e0da7373079be16b7f06a6cf45687a486242c`; no current GitHub tracking ref
contains that commit. An external maintainer needs an accessible immutable
source artifact/ref or CDC/Operator-approved re-pin plus comparison before
compiler proof; no push or re-pin is authorized. The upstream behavior
authority remains the pinned v4.0.2 release/archive described above.

Direct read-only checks on the candidate:

```text
wc -l /private/tmp/lykn-p09-v4-contract-cc.iteration03.20261216/v4-runtime-skip-query.txt -> 8
LC_ALL=C sort -c /private/tmp/lykn-p09-v4-contract-cc.iteration03.20261216/v4-runtime-skip-query.txt -> exit 0
find /private/tmp/lykn-p09-v4-contract-cc.iteration03.20261216 -type f | wc -l -> 25
find /private/tmp/lykn-p09-v4-contract-cc.iteration03.20261216 -type f -exec sh -c 'test -s "$1"' sh {} \; -> exit 0
relative planning link targets (manifest, matrix, handoff) -> all exist at canonical paths
rg '[[:blank:]]+$' over edited Markdown -> no matches (rg exit 1)
last byte of handoff, prompt, plan and close -> 0a (newline)
```

The C1–C3 terms and source pin occur in their intended handoff/plan/prompt
locations. The corrected prompt also directly names the added Lykn
error-handling and surface-form sections. Earlier S01 native checksum, source
readback, matrix, and corpus evidence is not repeated as a new check. No tests,
compiler, build, dist, browser, runtime, Deno execution, install, or source
mutation was performed. The planning `make check-cited-paths` gate cannot
validate this packet; CRC should directly inspect changed relative planning
links and anchors. Remaining behavior, output/package validity and all Arc05
acceptance obligations stay open with their named future owners.

### Frozen candidate file set

Exactly these 25 files are frozen in this scratch:

- `artifacts/v4-contract-matrix.md`
- `artifacts/v4-feasibility-handoff.md`
- `artifacts/v4-release-manifest.md`
- `candidate-slice02/cc-prompt-iteration01.md` (prepared and unissued)
- `candidate-slice02/ledger.md`
- `candidate-slice02/slice-plan.md`
- `closing-report-v4-candidate.md`
- `v4-all-test-paths.txt`
- `v4-case-file-counts.txt`
- `v4-hidden-source-seams.txt`
- `v4-manual-paths.txt`
- `v4-private-symbol-frequency.txt`
- `v4-reference-paths.txt`
- `v4-registry-files.sha256`
- `v4-registry-tar-list.txt`
- `v4-release-tree.tsv`
- `v4-relevant-test-paths.txt`
- `v4-runner-paths.txt`
- `v4-runtime-skip-query.txt`
- `v4-runtime-skip-sites.md`
- `v4-skip-and-generation-query.txt`
- `v4-static-case-census.txt`
- `v4-test-out-of-scope-paths.txt`
- `v4-test-support-paths.txt`
- `v4-versioned-doc-paths.txt`

This candidate is frozen for the same independent CRC, not accepted or
canonically imported. CDC owns import/commit and any further numbered
re-entry.

### CDC import qualification — 2026-12-16

The iteration03 scratch remains frozen. On import CDC removed three extra EOF
blank lines from handoff/S02 plan/prompt and corrected S02's reading-category
metadata: whole binding artifacts are required-full, whereas current accepted
S01 close/readback/HC and CRC verdict sections use explicit Slice01 relative
paths and are required-section. No specimen or acceptance semantics changed;
these CDC edits are included in the exact candidate for independent CRC review.

The CC record above preserves its `find -exec sh -c 'test -s'` attempt. CDC does
not rely on that command's exit zero to prove every predicate succeeded: find's
aggregate exit does not establish that property. A fresh direct native
`find <iteration03-scratch> -type f | wc -l` returned25, and
`find <iteration03-scratch> -type f -empty` printed no paths. These are the
actual metadata checks; no shell predicate or helper establishes acceptance.
No runtime/compiler/browser/build/dist/install action occurred.

## Accepted v4 iteration03 close — 2026-12-16

**Current disposition: closed at static-contract strength.** Independent CRC
`/root/htmx_v4_cdc/v4_contract_crc` accepted exact candidate
`3cc9f5569aa200d1dbd4f98f5f4f504cbc23f010` (tree
`30238e4750b2c19ce0a713a81186f3e50bfca004`) in the appended
[iteration03 review](crc-verification.md). CDC imported that verdict and closed
five completion rows; HC-03 retains its Operator-owned application no-op.
The rejected first/correction candidates and reviews above remain history.

| Row | Final disposition | Evidence strength and limit |
| --- | --- | --- |
| HC-01 | done | Retained-reproduced release/archive/input identity and all 73 package bytes/modes; no rebuild/runtime. |
| HC-02 | done | Retained-reproduced complete static population plus fresh sorted skip/45-symbol checks and semantic map; no executed case claim. |
| HC-03 | no-op | Recorded Operator transfer of application migration; no application audit performed. |
| HC-04 | done | Fresh independent static review of accountable tool/browser/package questions, isolated recipes and re-entry. |
| HC-05 | done | Retained-reproduced v2 lineage/applicability/owners; no v2 result promoted to v4. |
| HC-06 | done | Fresh independent static review of real upstream/native/package oracles and Arc05 cells; all actual probes remain future. |

The artifact inventory is the 21 `artifacts/v4-*` files: manifest, matrix,
handoff and their lossless release/package/case/reference/skip/seam indexes.
First-class prompts/directives, close/review/retrospective and S02's three
prepared documents are separate. All original v2 prompts, close/review records
and artifacts remain preserved. The v4 input is upstream
b3ad39a947fe6ee48dd5e9958959e24964dac430; registry SHA-256 is
4364721f369c5addcd305bb74f3ae48147e688cdcb02b004e0f9289abce5d1ae.

The static populations are 973 tracked release paths, 73 registry files,
17 extension basenames/51 shipped extension files, 88 configured files and
1,846 lexical declarations, two declaration skips, eight runtime skip sites
(six conditional/two unconditional), two two-alternative declaration loops,
126 test paths partitioned 88/27/3/8, 128 references and 30 guide/extension/
navigation inputs. Assertions, registrations, executed skips and passing cases
are different populations and have no execution count here.

### Bubble-up and stop

Slice01 delivered its assigned frozen core/SSE contract, live inventory, v2
crosswalk and independently reviewed S02 handoff. The current S02 HF-01–04
rows are open; its iteration01 prompt is prepared, unissued and unexecuted.
Arc01/project status now reflects this input without inheriting runtime or
higher-scale composition acceptance. No structural roadmap change or scope
reduction was needed; explicit stream-release/native-interop/consumer recipes
and runtime-skip accounting repaired the incomplete handoffs.

The silent-drop walk accounts for all six HC IDs. Source translation, actual
compiler/browser/HTTP/build/dist/generated package proof, full parity, broader
browser support, useful full typing, Arc05, book/docs and human/project gates
remain with their existing owners. c12e0da is a clean locally available source
candidate, not a built/current-public compiler; external source availability or
approved re-pin/comparison has explicit re-entry. No product source changed.
No runtime, compiler/build, install, upstream suite, source make gate, CI or
Slice02 action ran. Planning has no Makefile; changed links and query inputs
were checked directly. Initial EOF warnings and discarded method attempts
remain disclosed rather than counted as successful verification.

The updated 4.0.2 plan was published at d8327bb2. This closure is local only;
concurrent unrelated Project03 remote commits create a publication/sync state,
not a proof blocker. No push, rebase, merge or release is authorized or performed.
The required [CDC retrospective](cdc-retrospective.md) completes this bounded
Autonomous assignment. Stop at the prepared Slice02 handoff.

CDC final metadata checks: `git diff --check` passed; the seven reviewed
substantive artifact/S02 paths have zero diff from accepted `3cc9f556`. The v2
S01 close/CRC/retrospective prefixes compare byte-for-byte (1,579/1,437/840
bytes, each cmp exit 0), and the original S01/S02 prompts plus S02 v2 close/CRC
have zero diff from published planning `d8327bb2`. Ledger counts are six HC IDs,
five done and one no-op; four S02 HF rows remain open; 21 v4 supporting files
are tracked. The clean local source candidate remains release/0.6.x at `c12e0da`.
No merge commits were added in the local post-d832 history; the tracking remote
still contains d832; its remote-side changes since the common base contain no
Project09 paths. Publication remains held.
