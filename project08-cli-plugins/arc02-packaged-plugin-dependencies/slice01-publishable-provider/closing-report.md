# Arc02 S01 CC return

**Current state:** independently accepted2026-12-09 at sourcebcffe4ce, all nine
rows done. Earlier returns preserve their original pending status below.
[Final verification](cdc-verification.md#final-acceptance--bcffe4ce) and
[CDC retrospective](cdc-retrospective.md) govern current acceptance.
Local authoring/staging only; no registry/publication acceptance.

Correction02 planning return: `d4d80a189ca7762a81b66eb8f7b15f909fe97f5a`;
correction03 evidence is recorded in the four-path planning update below.

## Candidate and validation — initial return (superseded by correction02 below)

- Source candidate: `eba21f654ebf20e468fe8864b1fc4faa743363f1`.
- Narrow Clippy repair and current source HEAD:
  `3586d7ae89dc00a24d23dcb4622601775940c992`.
- Source branch: `codex/cli-plugins-packages`; clean at handoff.
- Release ref preserved: `release/0.6.x` at
  `82f1b65b92529979afd6c624183912ca31453927`.
- Focused tests: CLI library 102 passed; `plugins_package_dist` 6 passed.
- Canonical `make check`: first run failed at two Clippy lints; after the
  narrow repair the captured run exited 0. Full totals: JS/Lykn 1,578 across
  67 steps; docs 482; Rust test binaries passed, including 102 library, 207
  main and 6 package-dist tests. No warnings were observed in the successful
  run.
- Committed-HEAD `make check-cited-paths`: exit 0, 64 documents / 601
  historical citations.
- Detailed commands, initial failure, correction readback, run limits and
  nine-row attestation: [execution notes](artifacts/execution-notes.md).

## Open review finding

CDC's post-return read-only check found the copied example's `.js` staging
template export cannot build: actual `lykn build` exits 1 with missing
`./mod.js`. This leaves the `.js`-template portion of S01-02 and the
independent follow-along criterion S01-06 open. CC has made no repair; issue a
numbered correction before any source change. This report does not claim the
example positively completes that path.

CDC's subsequent review also reports that inherited `rewrite_imports` alters
an unrelated literal between source and staged runs:
`marker from 'sentinel/nothing.js'` becomes
`marker from '@lykn/sentinel/nothing.js'`. This leaves S01-04/05 open pending
the planned numbered iteration02. CDC reports candidate-range `git diff
--check` also identifies trailing whitespace in `greeting.txt`; no source
hygiene edit was made outside a correction.

CDC also reproduced the same mapping gap for a root bare alias:
`tool-library: ./target/lykn/build/plugin-fixture/mod.js` source-runs and dist
both exit 0, but staged execution exits 1 because the alias is missing from
the generated import map. This remains within the same planned correction.
CDC separately verified a declared binary asset byte-identical between build
and dist with `cmp` and `SHA256`, supplementing CC's text-asset test.

## Ownership and disposition — initial return (superseded by correction02 below)

CC returns source/index ownership to CDC at `3586d7ae`. Planning evidence was
committed in the four-path return listed above. No S02 work, publication,
push, merge, release action or other external action was performed. CDC
independently determines acceptance and records the retrospective; this CC
attestation is not self-acceptance.

## Correction02 return — 2026-12-09

Correction02/5 candidate: `1f2a84f3ad79afbd329124da1f3ba4ed50a3b1f1`,
branch `codex/cli-plugins-packages`; source tree was clean when returned to CDC.
The candidate-range whitespace check, 102 library tests, 7 package-dist
tests, one root two-member publisher dry-run, Clippy, captured canonical
`NO_COLOR=1 make check`, and committed-HEAD citations all exited 0. The full
gate captured 1,578 JS/Lykn tests across 67 steps, 482 generated documentation
blocks (15 skipped), and passing Rust suites including 207 main tests. The
citation result was 64 documents / 601 citations. See the correction02
execution-notes section for the exact first focused failure, preserved fixture
roots, limitations, and captured log path.

CDC reproduced the repaired `.js` template, bare-alias, staged-literal, and
whitespace controls, then identified another public-key case: `.` and
`./mod.js` may both validly designate the same `mod.lykn`, but staged execution
currently fails to map that alias although source run and dist succeed. This
remains a new review finding for a numbered correction. The `.js` template
backing in the ordinary helper uses a live `.lykn` source; this return does not
claim generic normalization of raw non-plugin `.lykn` exports. All nine rows
remain open. Source/index ownership is returned to CDC at the candidate above;
this closing report is part of the scoped planning evidence handback. No S02
or external action was performed; CDC determines acceptance independently.

## Correction03 return — 2026-12-09

Candidate `bcffe4ce05eee54ef253f9d0e0cb818747633629` on
`codex/cli-plugins-packages` is the clean returned source/index HEAD. Its exact
five-path scope and real-LF coauthor trailers are recorded in execution notes;
release/0.6.x remains unchanged. Correction03 makes equivalent public keys
for one JS output choose an existing root key first and otherwise the lexical
key; existing true live-source collision rejection is unchanged. The owned
graph control uses prefix and bare aliases, actual source/staged execution and
the wrapper dry-run. The published example tracks its actual provider root
lock; an untouched-provider case starts with clean Git and verifies lock bytes
and status stay unchanged through build/run/dist/dry-run.

Focused results are CLI library 103/103 and package-dist 8/8. The first
captured canonical `NO_COLOR=1 make check` exited 0: JS/Lykn 1,578/67, docs
482 generated blocks (15 skipped; 482 executed passed), and Rust included
lib 103/main 207/package-dist 8. Committed-HEAD citations passed
64 documents/601 citations. The focused process output contains the actual
slow-types warning; exact wording, three early fixture failures, preserved
roots and captured log paths are in execution notes. Local DD-53 `render.lykn`
compilation passed; no full Mycelium, cross-platform, registry-consumption or
publication claim is made. Earlier CDC review's 15 nonselected doc blocks
across 9 no-Lykn files are distinct from this gate's 15 skipped blocks.

All nine rows remain open pending independent CDC reproduction. Source/index
ownership returns to CDC at `bcffe4ce`; this report is part of the scoped
planning evidence return. No S02 or external action was performed.

## Final CDC acceptance and row walk

Sourcebcffe4ce and planning return1736ad5e were independently inspected and
reproduced. CDC's exact-source canonical gate exits0; original log and complete
counts/limits are in cdc-verification. All9rows done, none deferred/no-op.

| Row | Final status | Evidence |
| --- | --- | --- |
| S01-01 | done | Actual descriptor equality, strict metadata and identity controls. |
| S01-02 | done | Live/template/.lyk/JS positives, stale/deleted/ambiguous negatives. |
| S01-03 | done | Scoped text asset, native binary cmp/hash and path controls. |
| S01-04 | done | Root-owned actual prefix/bare/helper/equivalent-key graph and poison controls. |
| S01-05 | done | Compiled staged graph/descriptor/assets, preserved bytes and actual execution. |
| S01-06 | done | Normal standalone source recipe, committed provider lock, clean Git/dry-run. |
| S01-07 | done | Same-predicate named negatives and restored positive, no stale success. |
| S01-08 | done | Independent full gate/citations, original logs and exact population qualifications. |
| S01-09 | done | Intakes/scope/commits/ownership/returns, independent review and retrospective. |

Each basis is expanded in the final verification's nine-row table. Current
docs qualification is15skipped blocks AND nine files without Lykn blocks;
earlier 'across9files' wording was inaccurate, not a second15-block population.
Slow-types warning remains real; local DD53 is a single-file compile, not full
Mycelium. No actual registry/Linux/Windows witness or publication occurred.

## Artifact inventory

Durable slice support: artifacts/execution-notes.md. Original large local
logs stay in the source's authorized ignored target/lykn/arc02-s01 and
target/lykn/arc02-cdc-s01 homes. Product source/examples are the17reviewed
paths in source commits. First-class plans/ledger/verification/retrospective,
this report and four issued prompts are excluded from this support inventory.
Arc-level S02 readiness remains an arc artifact, not extra S01 delivery.

## Bubble-up to the arc

The slice delivered its assigned publishable-author increment atbcffe4ce.
All nine original obligations are accounted for; S02 registry consumption and
S03 overrides/platform composition were never S01 delivery. Discoveries required
root-only authority correction, faithful maps/template compatibility and normal
committed provider lock; arc-planv1.1 records them without re-slicing. A02-01
closes; six arc rows and P08-A02 remain open. Generic no-plugin/npm/rewrite and
guide-clarification obligations retain their backlog owners. No source push,
merge, package creation/publication, next arc or whole-project closure.
