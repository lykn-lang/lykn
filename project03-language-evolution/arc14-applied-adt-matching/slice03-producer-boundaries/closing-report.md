# L3.3 · producer boundaries and composition

**Closed December 22, 2026** after [iteration 11](cc-prompt-iteration11.md)
and [independent CDC verification](cdc-verification.md).
Compiler `5b895dcd23c02cd6c585ded44525483c4b51ed63`
is integrated on `release/0.6.x`. Book `9c769baf9405f0ae01360d013f4afa51acae874e`
is on the paired local task branch. The prior compiler-only integration
and hosted CI are recorded separately. This iteration performs no
publication, promotion or push. The Book commit changes
`src/part2/chapter10/8-option-result.md` and
`src/part3/chapter14/4-interop-spectrum.md`. The planning commit is
pending until this report is committed. Its [file list](artifacts/closure/paths.txt)
includes that list itself.

## Ledger walk

| Ledger row | Disposition and evidence |
| --- | --- |
| Entry | Done. The [slice plan](slice-plan.md) pins promoted compiler `36da0b14` and Book `92919b4`, both producer profiles and the approved task branches. |
| Producer boundaries | Done. [Checkpoint](artifacts/producer-boundary-checkpoint.md), [corrected replay](artifacts/restart-boundary-replay.log) and [native wrapper repair](artifacts/native-wrapper/README.md) cover writable and frozen own slots, aliases, opaque effects, mutable children and copied-tag fallback. The original frozen wrapper failed and remains recorded. |
| Writable wrapper aliases | Done. [Repair and independent review](artifacts/ordinary-alias/independent/verification.md) accepted `11a59fa8` after the first drafts missed alias and nested-unproved controls. Both profiles reject stale typed use while dynamic reads and fresh aliases remain usable. |
| Validation and reconstruction | Done. [Original preflight](artifacts/witnesses/preflight-restore-number.lykn), [reconstruction replay](artifacts/restart-reconstruction/README.md) and [type test](artifacts/typeof/README.md) establish capture, explicit numeric and NaN checks, and fresh construction. Stripping assertions preserves source guards. Standalone generic macro calls retain their L2 restriction. |
| Book | Done. [Teaching close](artifacts/teaching-close/README.md) records the §10.8 expected-result match and §14.4 post-capture mutation, with §10.7 reviewed alongside Guides 00 and 05. 38 enabled fences passed, four skipped, 24 native replay rows passed, Book tools passed, and HTML/EPUB links and IDs were checked. The [coordinator](artifacts/closure/README.md) followed both links at the new Book revision. Earlier paired navigation and 48 observations remain in [the prior receipt](artifacts/composition/book/README.md). |
| Retention | Done within the explicitly recorded replacement scope. [Retention close](artifacts/retention-close/README.md) records the named Slice 02 behavioral comparison. The original exact 31-source packet remains unavailable. CC compared 28 sources × 10 observations per build and dist stage against both pins, with ten intended applied-result changes per stage and 56 classic observations per version. Four exact retained guard programs × 10 plus four depth checks give 44 per stage. The coordinator adds eight position/control sources × 10 × four identical comparisons and 56 in-app classic checks. No claim of exact historical packet recovery follows. |
| Erasure and packages | Done. [Consumer receipts](artifacts/composition/abi/README.md) verify supported local applications, actual monomorphic JavaScript and declaration consumers, readonly and wrong-owner controls. The [pinned size](artifacts/typed-match/size.log) is 104,049 gzip bytes, 6,543 below 108 KiB. The hosted Linux result is 104,043 bytes. |
| Applied results | Done. [Typed match](artifacts/typed-match/README.md) and [independent review](artifacts/typed-match/REVIEW.md) establish contextual applications across normal arms, incompatible payload diagnostics and stale rejections on native, Public and browser. The independent packet passed 360 expectations. |
| Composition | Done within scope. [Closure receipts](artifacts/closure/README.md) reconcile build/dist, browser, classic and position controls. The full check and paired teaching gates passed. The first hold, subsequent [native repair](artifacts/cross-arm/README.md) and [final replay](artifacts/typed-match/README.md) remain available. |
| Compiler integration | Done for the previously authorized compiler integration. [Receipt](artifacts/compiler-integration/README.md) records ten linear commits from `36da0b14` to `5b895dcd`, full local checks and all six [exact-SHA CI jobs](https://github.com/lykn-lang/lykn/actions/runs/51205750379) passing. Book and planning were outside that push. |

All ten ledger rows are accounted for. The [independent review](artifacts/closure/independent/final-review.md)
accepts the close, including the historical disposition.

## Attempts and limits

The [work log](work-log.md) retains the initial producer and alias
failures, reconstruction corrections, composition hold, native
cross-arm repair and typed-result correction. The first typed-result
preview emitted an invalid native throw and inferred a Public result
from unreachable code. The final independent packet checked the
repaired behavior. The [teaching receipt](artifacts/teaching-close/README.md)
records the first failed fence and incorrect replay oracle. The
[retention](artifacts/retention-close/README.md) and
[closure](artifacts/closure/README.md) records retain failed extraction,
permission, comparator and browser setup attempts alongside successful
retries. The direct-throw guard emission defect and native guarded-formal
limit remain explicit. Depth-32 checks establish completion and the
missing-case diagnostic, with no deep emission or timing claim.
The first indirect choice initializer exposed a pre-existing Public
restriction when a generic declaration is present. A separate probe
found a sign discrepancy for unary minus. Both are recorded for
compiler follow-up in the [discovery register](../../../backlog/discoveries.md)
as `D-2612-MCON` and `D-2612-UMIN`. Neither is an accepted use of
the new match-result proof.

## Supporting artifact inventory

The slice owns the following durable material under `artifacts/`.
The slice plan, ledger, work log and all issued prompts remain at the
slice root and are excluded from this supporting inventory.

| Folder or files | Contents and purpose |
| --- | --- |
| `witnesses/` | Original boundary and validation preflight programs and controls. |
| `producer-boundary-checkpoint.md`, `producer-boundary-replay.log`, `restart-boundary-replay.log`, `native-frozen-wrapper.md`, `browser-size.log` | Initial and corrected producer observations, frozen-wrapper failure and early size evidence. |
| `native-wrapper/` | Native frozen-wrapper repair, alias finding and verification. |
| `ordinary-alias/` | Native, Public and browser alias repair, failed attempts, independent review and bundled controls. |
| `restart-reconstruction/`, `restart-s01/`, `typeof/` | Reconstruction attempts, Slice 01 reconciliation and type-test repair receipts. |
| `book-restart.md`, `book-restart-fences.log`, `book-restart-runtime.log` | Earlier paired Book runs and runtime observations. |
| `composition/` | Matrix, retention, ABI, Book and independent hold evidence. The original comparison failure is retained. |
| `cross-arm/` | Named-tail native repair, review and replay. |
| `typed-match/` | Applied-result repair, independent review, attempted corrections, checks and size log. |
| `compiler-integration/` | Compiler release-only fast-forward, local and hosted receipts, initial failures and retries. |
| `teaching-close/` | Current Book checks, Lykn replay, observations, render logs and failed attempts. |
| `retention-close/` | Named replacement source comparison and its reproducible evidence. |
| `closure/` | Coordinator position and browser controls, independent attempts and receipts. |

## Bubble-up to the arc

The [arc plan](../arc-plan.md) assigns Slice 03 producer boundaries,
validation, applied-result composition, teaching and real package
composition. The integrated compiler and local paired Book deliver
that bounded behavior with the checks above. A checked local result
can carry both type slots across normal match arms, and a captured
number can establish a fresh case after a host boundary. Existing
release integration was verified separately from the unpushed Book.

The slice exposed two implementation dependencies. A named recursive
tail required path-local proof state, and applied match results needed
context from the expected complete application. Both were repaired
before the final compiler integration. No additional slice or wider
syntax contract is proposed. The missing historical packet required
an explicit behavioral disposition. The original exact evidence
remains unavailable and the replacement cannot establish its identity.

The silent-drop comparison retains the assigned producer, validation,
coverage, composition, Book, browser and package controls. The
historical exact 31-source comparison is unavailable and is disclosed
as such. CDC independently accepted the named behavioral replacement.
Imported and generic package guarantees remain with
their separate milestones. No wider producer transition, release
publication, Book promotion or later project acceptance is claimed.
The [retrospective](cdc-retrospective.md) records what to retain at
the next machine handoff.
