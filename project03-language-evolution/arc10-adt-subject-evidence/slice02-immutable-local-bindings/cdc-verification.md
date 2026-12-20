# S02 independent CDC verification

2026-12-20. CDC `/root/evidence_cdc`, separate from compiler and Book CCs.
**Accepted locally on corrected compiler c63d5f8b and Book 2070462c.**
The final reproduced evidence supports IB-01–05; canonical close, integration
and the next-slice transition remain arbiter-owned. No push or promotion.

## Exact inputs and independence

- Governing opening: planning ea7f1cd3, immutable-local-bindings S02, Arc10 v1.3,
  S01 evidence model and S01a close. The approved conservative capture/escape
  rule was clarified with the arbiter and kept fixed during implementation.
- Compiler c63d5f8bbccd21be502a674738a712ef936c2a0b, tree
  aae7085a802fa331a039ccdfa9c9e6c59a3ec07e. It follows 85599f0e, whose parent
  is repaired 4c39dd12b4c6644abed9cb35ad0199713c5024ce. Both S02 commits have
  the required adjacent Codex and Billo trailers.
- Book 2070462cf7d5d9321889fc7aa6af8a7667883bd2, based on repaired 948f2436.
  Only chapter 4 bind and chapter 10 match/exhaustiveness pages changed.
  Its required trailers are adjacent.
- Independent clean clones, locked/offline Cargo build, Cargo target, actual
  Deno 2.9.6 executable and independent Deno/XDG caches live under this CDC
  scratch root. Final own CLI SHA-256:
  11b535b82331348dd965efe45a46138f3a0664512ebbe99558335e283bc8df73.
- All authored research/orchestration helpers are Lykn. Native tools and real
  compiler/runtime routes supplied the observations. No Python, Node,
  substitute scripts, fake services/CLIs, mocks, generated-JS edits, Git
  identity changes or shared candidate writes were used. Both final clones
  remain Git-clean.

## Independent baseline and migration inventory

The repaired source and Book were independently enumerated through Git and
the actual repository documentation extractor. A separate native observer was
built from the retained S01 test-only patch on an isolated repaired clone.
The 430 source inputs and 976 extracted documentation inputs yield 145 unique
unit/root/path match identities. Source stages: 412 complete, one classify
exclusion and 17 expand exclusions. Documentation stages: 969 complete, one
read, five classify and one expand exclusion. All exclusions are retained.

Eight constructor-binding inventory sites split into five qualified fielded
sites and three explicitly excluded legacy Book sites. The three qualified
source sites have wildcards; the Guide and repaired Book sites list complete
families. This inventory is not a manufactured future diagnostic count.
The old observer's span correlation remains an inventory heuristic; production
S02 uses occurrence metadata and lexical owner facts instead.

The main 65-case oracle passes on repaired 4c39dd12. Running the same repaired
CLI against its prospective S02 contract gives exactly 81 expected failures
across 27 intended native diagnostic changes. The final 18 boundary controls
and retained 23 repair controls also pass their repaired-baseline oracles.
Original quasiquote keyword-object phase-gap evidence is separately preserved
and reported; the failed setup is not used as a runnable S02 control.

## Final independent execution

| Evidence | Corrected c63d5f8b result |
| --- | --- |
| Main immutable-origin matrix | 65 cases, zero failed assertions |
| Escape/capture/lexical boundaries | 18 cases, zero failed assertions |
| S01a dispatch/scope/annotation backstop | 23 cases, zero failed assertions |
| Exact Book Delivery blocks and exercise | 7 cases, zero failed assertions |
| Macro/identity controls read from arbiter fixtures | 8 cases, zero failed assertions |
| Match-subject Rust unit selector | 26 passed |
| Real native semantic-preparation integration file | 9 passed |
| Exact Book chapter wrapper gates | 7/7, 2/2, 2/2 |

The first four matrices use real native check, checked and stripped emission,
accepted native execution and the real strict Public lykn(source) route.
The Public package remains the repaired baseline control through S02; its
incomplete alias behavior is measured, not assumed. Intended native rejections
check the exact missing-family witness, explicit-any policy or authoritative
wrong-owner diagnostic. Runtime error phases and exact outputs are asserted.

The main matrix covers simple/transitive/grouped/scoped aliases in initializer,
call-argument and implicit function-result positions. It preserves whole-family
coverage even when the selected case's arm is present. It checks both omitted
siblings, namespace/value separation, same-spelled cases in different owners,
scope restoration, parameter/loop/catch/pattern/destructuring shadows, guards,
literal payload partiality, singleton/annotation/result/join/legacy negatives,
root compatibility and direct-any policy.

Effects are tested at their actual evaluation boundary. Constructor argument
effects precede installation of the fresh result. A completed nested escape
expires its origin before a later argument; merely supplying x as an earlier
argument does not expose it to the call body before later arguments finish.
Unrelated calls/getters preserve inaccessible origins. Passing or storing x
expires its alias group while independently constructed y survives. Payload
reads/writes preserve protected membership without establishing payload types.

The boundary matrix distinguishes genuine existing, forward, uninvoked and
qualified-member captures from unrelated parameter/local/forward-local
shadows. A same-name initializer still reads its outer binding. Function-local
completed origins are captured correctly after the final correction.

The macro replay independently checks the arbiter's declared, local, colliding,
repeated, parameter, sibling, foreign and shadow controls. Repeated synthetic
spans produce exactly one missing-Fault diagnostic for the genuine origin;
foreign/shadow controls retain their expected defensive runtime behavior in
both native assertion modes. No span-based production identity is credited.

Raw final reports are target/accepted-matrix.json, accepted-escapes.json,
repair-accepted-matrix.json, accepted-book.json and accepted-identities.json.
The corresponding source helpers retain all fixtures and actual command data.

## Final diff and representation review

The call-marker pass only assigns per-unit occurrence identity after expansion.
It reserves all existing IDs before adding new ones, so a mixed cloned/new
input cannot reuse an existing call ID. Nested classification retains cloned
metadata. Actual qualified owner/case and arity validation supplies CaseRef;
syntax spelling, source span and arm names do not manufacture that fact.

Binding identity is root/path/slot in the active lexical scope. Alias facts
share a constructor-origin identity; invalidation is origin-wide rather than
global across unrelated values. Unsupported binders clear facts. Recognized
completed binders survive the old post-visit shadow sweep without suppressing
shadowing for other declarations. Pending capture descriptors are local to
their declaring region; callable entry preserves completed origins and masks
only pending shadows.

The existing SubjectProof, coverage_facts, admitted rows and Maranget engine
remain the authority for coverage. There is no second coverage classifier.
The owner family is the domain; selected-case identity does not narrow it.
Payload pattern admission remains conservative and establishes no mutable
field fact. Existing direct-eval, producer-write, explicit-any and root-policy
boundaries are retained.

Native dsymutil/dwarfdump on the actual independent binaries measures SExpr
at 80 bytes/alignment 8 before and after. Compact NonZeroU64 pattern/call IDs
avoid AST enum growth. ProducerScope grows from 136 to 344 bytes, reflecting
its additional maps/descriptors. RUST_MIN_STACK is unset; the focused Rust
and native integration tests passed without a stack increase. This is actual
layout/default-stack regression evidence, not a performance or arbitrary-depth
guarantee. Receipts: target/accepted-layout-dwarf.txt and baseline debug reports.

One real blocker was found during exact frozen-source review after the broad
matrices were green: 85599f0e removed already-completed function-local origins
when entering a nested callable. A new real control reproduced the missed
capture in all three native routes. The arbiter held close/S03 acceptance;
c63d5f8b distinguishes pending declarations from completed origins and adds
the exact durable regression. The independently rebuilt corrected head passes
that control and every earlier positive. Historical red receipts and snapshot
provenance remain in prospective-replays.md and target/frozen-local-escapes.json.
No blocking finding remains in the reviewed final diff.

## Paired teaching and rendering

Guide 05 states the qualified-fielded local origin, immutable alias, conservative
escape/capture and payload boundaries. The Book demonstrates grouped bind →
alias → local let, then initializer/call/function-result matches. Its chosen
Shipped incomplete example explains why the unselected Collected sibling still
matters. The runnable complete fix names the selected case and parcel payload.

The final Book explicitly distinguishes native static alias checking from
lykn(source) and retains the defensive runtime throw. Zero-field values are
excluded as starting origins, while zero-field siblings remain part of a
proved fielded family's coverage. The two native-only diagnostic specimens
are labelled text because the real documentation runner currently delegates
compile-fail fences to Public. They were directly checked and compiled with
the native CLI here; their negative checks are not hidden by the passing fence
gate. S06 must convert them when Public gains the matching coverage check.

The actual repository extractor selected six exact Delivery blocks plus the
documented constructor-only exercise. Their seven independent route oracles
pass on c63d5f8b; the three real chapter wrappers pass 7+2+2. A real native
package build in the own candidate clone produced lang/browser/testing/htmx/
consl for those gates.

HTML and EPUB were independently built from exact Book 2070462c with the real
mdbook/mermaid/EPUB tools. A genuine previously cached Creative Commons badge
was copied before rendering. Both backends completed; EPUB unzip validation
passes; HTML and EPUB retain the exact examples, outputs, native/Public caveat,
exercise and zero-field clarification. The existing mermaid version warning
is nonblocking. This is rendered-content/archive inspection, not a new visual
design audit. Detailed receipt: book-review.md and target/book-render.log.

## Arbiter-owned full gate and corpus reconciliation

I read the corrected actual make-check log at
s02/target/s02-corrected-check.log: it records the real macro gate, 1818 tests
(121 steps), 491 documentation tests and All checks passed. The arbiter also
owns build/dist, staged htmx deno check, built/staged route equality, the complete
cold corpus and package probes; I did not claim to duplicate those broad gates.

Corrected-census/source-cli.json records exact c63d5f8b, 430 source inputs and
387/43 acceptance. Corrected-census/changes.json is empty. The arbiter's paired
976 prior documentation inputs have zero material changes; 78 diagnostic
groups reorder only, retaining messages, locations, suggestions and multiplicity.
Paired-final/delta.json separately accounts for 975 retained examples, one
replaced old example and three successful added/replacement entries: 978 after.
Thus new teaching is not silently mixed into the frozen migration population.

I reviewed the actual reader, expansion, package, route and flow TSVs under
s02/target/final. Route and flow tables contain 80 and 151 passing observations;
the arbiter reports 12 reader, 21 expansion and five package checks passing,
with corrected-head receipts byte-identical to the earlier built/staged set.
These are reconciled independent-arbiter evidence, distinct from my own
reproduced matrices above. No nonempty migration delta is approved implicitly.

## Row walk, handoff and retention

| Row | Independent disposition |
| --- | --- |
| IB-01 | Reproduced repaired census, unique identities, exclusions and qualified/legacy split; reconciled cold CLI baseline |
| IB-02 | Reproduced exact corrected-head immutable-origin/alias/position/full-family behavior and inspected production identity bridge |
| IB-03 | Reproduced defensive/effect/lexical boundaries; reconciled zero material corpus delta and corrected full gate |
| IB-04 | Reviewed guide/Book exact commits; reproduced native/Public examples, chapter gates and HTML/EPUB build |
| IB-05 | Independent source/build/review, late red/green correction, this receipt and CDC retrospective complete |

S03 should start from corrected c63d5f8b with Book 2070462c and preserve these
controls. Qualified zero-field origins, helper results, imports, joins and
other deferred flows need their own slice proofs. Do not promote runtime
dispatch into static evidence. Public alias policy remains unchanged until
S06; keep the native-only negative Book fence follow-up explicit.

Retain this receipt, cdc-retrospective.md, baseline.md, book-review.md,
prospective-replays.md and the Lykn sources for census preparation/summary,
immutable, boundary, repair, Book and expansion replays. Retain compact final
JSON/log/layout receipts and the late frozen-head red fixture. Bulk caches,
binaries, DSYMs and generated output can remain scratch. Canonical transfer
must place cited sources/reports in tracked homes and align references before
landing; canonical planning edits remain with the arbiter.

Replay uses an independent built CLI L, real Deno D, own scratch R, and the
built repaired Public workspace W. Compile the retained Lykn helpers with a
real CLI, then execute with Deno cached-only, W/project.json, read access to R,
write access to R/fixtures and R/target, and allow-run restricted to L and D.
The immutable/boundary/Book helpers take R L D W PHASE; the repair helper takes
R L D repair-PHASE W. Use before for repaired behavior and accepted for the
S02 contract. The actual full command arguments are retained in the reports;
verify-expansion takes R L D W INPUTS. Keep DENO_DIR and XDG_CACHE_HOME under R.
