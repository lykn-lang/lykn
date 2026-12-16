---
project: project08-cli-plugins
status: active
version: "1.59"
planned-release: null
implementation-source: release/0.6.x
depends-on: []
blocks: []
related:
  - project02-language-toolchain-alignment
  - project03-language-evolution
  - project07-core-library-research
  - project08-maintenance
  - bitwig/project01-foundations
  - project02-language-toolchain-alignment/arc16-book-0.6.0-edition
---

# Project 08 — CLI plugins

## Generated-provider feedback owner — 2026-12-16

D-2612-PTST now has the bounded [Project12 Arc04 S01 owner](../project12-language-workflow-hardening/arc04-verified-adopter-recipes/arc-plan.md).
It verifies the generated provider's actual four tests and intended testing
support before retaining/changing the pin, with a paired Lykn Book update.
The fresh audit create/build passed but dependency loading blocked test execution;
no compatibility defect or version bump is claimed. Generator architecture,
conversion work and held human UAT remain in this project; coordinate shared
template/Book edits before dispatch. This new intake authorizes no source work
or restart of the stopped Arc08 execution.

Enable independently authored developer tools to provide `lykn <command>`
entrypoints without modifying Lykn's core command list or conflicting with
core commands. Bitwig controller tooling is the first motivating consumer;
the extension contract should serve unrelated domains too.

Expanded 2026-12-14: make the language toolchain itself use shipped command
plugins, retaining an explicitly agreed compiler-bound core. The book and
ordinary user-authored commands must teach and exercise that same architecture.

## Authorization and current status

### Arc08 closed and delivered — 2026-12-14

CURRENT: [Arc08 CLOSED9/9, children24/24](arc08-developer-command-plugins/closing-report.md),
accepted/integrated/normally pushed c6593d20/tree42864c7a. Genuine native Rust
lint/New/Test compose with fmt/core check/compile/run; seven legacy roots remain.
Sole fresh final technical/delivery PASS, current independent27/public controls,
exact-head normal Ubuntu6/6 and actual canonical fresh-artifacts/own-bin consumer
workflow complete. Full-at-d3/fixture-only applicability and capture limits are
explicit. P08-A08 done: project12done21open33. CLI03 consumes actual repair proof;
its original cleanup batch remains open. STOP atArc08; P08-18/Arcs09–12/book,
unrelated Arc04 and Arc06/P08-11 human UAT stay held/open. No new assignment or
registry publication. Root owns remaining normal planning transport.

### Arc08 all slices locally accepted — 2026-12-14

CURRENT: lint/New/Test each CLOSED8/8; children24/24, composition ledger3done/
6open9. [S03 CDC proof](arc08-developer-command-plugins/slice03-native-test/cdc-verification.md)
accepts c6593d20/tree42864c7a after27 current tests/native0 plus original public
controls, correction2/5. Actual d3 product full0 is retained with explicit
fixture-only applicability; capture misses are disclosed, not reconstructed.
CLI03 staging follow-on is accepted locally against actual proof. Exact-head
Linux/fresh final composition/canonical delivery remain root gates, so P08-A08
and P08-18 remain OPEN; project11done22open33. Endpoint Arc08 only.

### Arc08 authorized and opened — 2026-12-14

CURRENT: S02 native New CLOSED8/8 atrebaseda7b63596/tree454cec0c,0/5;
old-base full0 plus current independent42/native0, actual upstream1f538
preserved. S03 native Test initial prompt now issued, same9paths plus Duncan's
explicit “Include the staging fix in Arc08”: bounded inside/outside/traversal
output mapping and pre-wipe collision/error checks, unchanged compiler identity.
Actual maintenance CLI03 record109eeadc now routes to this repair and remains
OPEN pending proof. Arc2done7open9; children16done8open24; project11done22open33.
Final current full/Linux/composition/canonical delivery remain open.

Current execution: [S01 native lint closes8/8](arc08-developer-command-plugins/slice01-native-lint/cdc-verification.md)
at3c4c0922/treeffdbfbe7 after1/5 fixture correction; product host review and
initial21 controls, corrected forced-colour7/native0, fmt/clippy0 accepted with
explicit retained-fullgatefbef applicability. Arc1done8open9; final current
full/Linux/composition/canonical delivery remain open. [S02 native new](arc08-developer-command-plugins/slice02-native-new/slice-plan.md)
and its initial prompt now open8/8 for same CC/readback/lease. Exact task source
remains local, root release atd5 at last receipt; no integration/publication or
human UAT claim. Project remains11done22open33.

Duncan: “Let's plan Arc08 down to its first slice, then work through the whole
arc in Autonomous Mode with the same models :-D Refresh from GH and rebase
onto the latest release/0.6.x first.” Root refreshed GitHub and explicitly
rebased the clean existing task checkout at accepted af817 before creating
`codex/cli-developer-commands`. Pre-issue refresh then fetched d5dba507, FF'd
clean local release621→d5 and explicitly clean-rebased taskaf→d5/native0;
current source d5dba507541ceca8a9615d9040c53ef8338bbe6b/
tree6ee599195ce1355c85f7a61de9d009eeab7f037a. Incoming three commits change14
type-boundary/emitter/JS-classifier/helper/match-warning/test paths; root's
complete S01-contract-path delta is zero. af817 acceptance stays historical;
no validation inheritance for the new tree. Concurrent planningae77cec6's
Project11 S10 record/tar is preserved.
[Arc08](arc08-developer-command-plugins/arc-plan.md)
now opens three useful native migrations: lint, new, test. Its first detailed
[S01 packet](arc08-developer-command-plugins/slice01-native-lint/cc-prompt.md)
has root first-packet review PASS and is ISSUED on root planning-commit handoff;
explicit post-commit root GO/lease precedes execution. Open arc9/9 and S01 8/8; no acceptance or source
change follows from planning. Project remains11done22open33.

Same explicit models: OpenAI gpt-6.1-sol/high CDC/independent review and final
composition, gpt-6-luna/high CC, no fallback. CDC is new bounded context
`/root/cdc_arc08`, not the unavailable historical doer/reviewer; root supplies
one fresh final context. Arc08 only; Arcs09–12/book/Bitwig/human UAT stay held.
Root owns fresh release facts/overlap before every source commit and eventual
linear transport/concrete normal-release CI authority review. No old Arc06
witness limits transfer. Current Arc08 authority supersedes the preceding
Arc07 stop only for Arc08; prior scope/acceptance records remain historical.

**Current scope change, 2026-12-14:** Duncan explicitly expanded this project
from third-party extensions to migration of Lykn's own CLI commands and
subcommands. He now explicitly retains `check`, `compile`, `run` in core and
selects native Rust providers for shipped plugins. Alphabetical help
and `lykn mdify input.md [ -o output.html ]` are concrete usability requirements.
The whole CLI book section needs rewriting, with related mdify material aligned.
**Hands-on Arc06 UAT is held until conversion and revised guidance are ready.**
Previous forty technical criteria and delivered CI remain accepted for their
original scope, without satisfying the new requirements by inheritance.

### Accepted Arc07 decision and execution scope

Duncan: “Let's keep check, compile and run in core, and use native Rust
providers for shipped plugins. Plan Arc07 down to its first slice, then work
through the whole arc in Autonomous Mode with the same models.” The
[proposal](artifacts/research/cli-core-and-shipped-plugins.md) remains historical;
its unresolved core/native alternatives are superseded by this explicit choice.
Host help/version/selection remain host facilities. Reusable engines stay Rust;
no new runtime/dynamic ABI/dependencies or public SDK is selected.

[Arc07](arc07-command-catalogue/arc-plan.md) is CLOSED with two useful slices:
S01 common catalogue/static alphabetic help and protected ownership; S02 genuine
registered native fmt with typed return/cold installed behavior. The other ten
non-core roots retain explicit temporary legacy adapters for Arcs08–10. Later
arcs stay roadmap-only; own-project setup/permissions remain Arc11 decisions,
book rewrite Arc12 and UAT resumption held. No book modification in Arc07.

[S01](arc07-command-catalogue/slice01-unified-command-catalogue/slice-plan.md) and
[S02](arc07-command-catalogue/slice02-native-fmt/slice-plan.md) each close8/8/use1of5;
Arc07 closes9/9, children16/16. Final sourceaf817e59f5b04f3d7eb35d8da866ac5ff46b3009/
tree84a01a9881e323b6284004a676557cbb6a612e9c has actual Macfullmake0/CDC12native0,
normal Ubuntu6/6/native_fmt5 physicalcase and sole unconditional composition/
delivery PASS. Same Luna6/high CC and Sol6.1/high CDC/final-verifier contexts
were retained. Exact task/canonical/GitHub release is af817: root observed fresh
7a5→af817 ff-only/nonforcepush, canonical fresh-artifacts0/all5packages and
emptyPATHhelp/nativefmt0. No source adaptation, new workflow or book change.
See [final verification](arc07-command-catalogue/cdc-verification.md) and root's
actual delivery/CI record. All leases returned. Future remote effects need
their own applicable scope; no old Arc06 witness authority was reused.

[Maintenance CLI cleanup](../project08-maintenance/arc03-cli-cleanup/arc-plan.md)
records review intake and consumes the actual alphabetical-help proof without
a second refactor. P08-16/P08-17/P08-A07 are now DONE: project11done22open33.
Remaining expanded conversion/bootstrap/mdify/book rows stay open.
Arc06 stays7 done/2 open with its original40/40 children.
P08-11 human acceptance and Arc04 adoption stay open.

### Delivered baseline before the scope expansion

**Current2026-12-14:** [Arc06 exact7d/book2f technical PASS](arc06-uat/artifacts/initial-batch-composition-review.md#final-exact-product-platform-disposition--pass)
closes S01–03's28 remaining technical rows, retaining accepted S04/S05:
children40/40, arc7done2open. Exact7d Ubuntu49233551524 full proof,
fresh independent30 and explicit prior-input applicability support acceptance;
Mac author numeric-exit qualification remains visible. Root's clean native0
FFs deliver local source release7d and bookmain2f. Bookmain2f is now pushed and
published by [run49308447248](https://github.com/cnbbooks/lykn/actions/runs/49308447248);
source is normally pushed to GitHub release/0.6.x at
fc7b5277f0467d64f69f670f91fac3276b95eece/tree0e9ab400f83f4e106d3e1f20b5690456e650c8e2.
Fourteen unchanged rebased task patches retain validatede974/fullMac/book431/
sole4 applicability. The separate [bounded08](arc06-uat/artifacts/final-integration-cc-prompt-iteration08.md)
fixture-only17-insertion correction preserves all15 assertions/parallel gates
and passes author forced-colour15/native0 plus sole2/native0. Replacement normal
[CI49337164376](arc06-uat/artifacts/final-integration-execution.md#replacement-normal-release-ci--success66)
is SUCCESS6/6 at exactfc7: all three repaired jobs show15/0; main1662/76/docs482
and complete official evidence pass. Source promotion is complete and pure
hands-on UAT is ready. The [first3/6 failure/history](arc06-uat/artifacts/final-integration-execution.md#first-normal-release-run--failed-fixture-boundary)
remains preserved without relabelling it green.
[Delivery](arc06-uat/artifacts/final-integration-execution.md#release-build-and-ordinary-uat-handoff)
now includes normal release fresh-artifacts0 and12 actual release-bin commands0
in a new UAT workspace: publicv1 add/repeat/invoke and generated-localv2
build/test4/0/dist/add/invoke without manual host JSON. P08-15 is done;
project8done13open. A06-08/09, P08-11 human acceptance and
Arc04 adoption stay open. Earlier checkpoints below retain their original input.

Current shared release345 advanced during evidence review. Root clean-rebased
unchanged13 task patches onto it as v3 candidate0c2ee500/tree014dd5e2;
[validation03](arc06-uat/artifacts/final-integration-cc-prompt-iteration03.md)
is focused build/test only, book2f unchanged. Verified Ubuntu run49186786470
passes old3d/2f through893 with actual official full log; it does not establish
new0c composition. Discovery occurred after current approval with no new root
push/trigger; prior publisher unknown, no retroactive authority claim. All28/
latest-candidate gates/ff/human statuses stay held; no new-product CI authority.

Current: [rebased source3d/book2f LOCAL composition PASS](arc06-uat/artifacts/initial-batch-composition-review.md#rebased-local-composition--pass-new-linux-witness-pending)
has fresh full Mac/book431/changed HTML-EPUB/own16 proof and explicit earlier
51/public-input applicability. Exact local-only893 Ubuntu payload is technically
reviewed for Duncan's reserved concrete external decision; old147 proposal
cancelled. No push/job/current Linux/local source-book integration/human close.
All28 rows and counts12done28open40/arc1done8open/project7done14open remain held.
Earlier rebase/assignment checkpoints follow as history.

Current rebase: explicit user authority rewrote own task range onto new
releaseead939c3; root clean3d8d9c9c/treeb27 retains all13 task patches and
new upstream native semantic preparation. Old141 proof is historical/
applicability only; obsolete147 CI proposal is cancelled, not approved/pushed.
[Revalidation02](arc06-uat/artifacts/final-integration-cc-prompt-iteration02.md)
uses same CC/reviewer, fresh full Mac/book, only one book current-help row,
normal changed HTML/EPUB and16 fresh affected tests with earlier proof retained
explicitly. New local-only893 payload/fresh Linux/external decision/integration/
human gates remain open; all existing denominators/statuses unchanged.

Current: [sole fresh LOCAL composition PASS141](arc06-uat/artifacts/initial-batch-composition-review.md#final-integrated-local-composition--pass-latest-linux-pending)
reconciles all28 rows with51 selected native tests and actual public-v1/local-v2
same-consumer/repeat/refusal/integrity proof; code/help/reference/book agree.
Root's exact local-only147 Ubuntu payload is technically reviewed for Duncan's
reserved external decision. No push/job/latest-Linux proof/local integration or
human close; children12done28open40/arc1done8open/project7done14open unchanged.
Earlier assignment/author checkpoints follow as history.

Final sequence authorized2026-12-13: [Arc06 final assignment](arc06-uat/artifacts/final-integration-cc-prompt.md)
composes feature362 with current release8a9 on a dedicated candidate, then fresh
combined Mac/Linux/source-help-guide-book gates before root's local integrations
and hands-on UAT. This is existing28-row proof, no new feature/slice/publication/
rolling close. Children12done28open40/arc1done8open/project7done14open unchanged;
S04/S05 accepted, DWRT/human gates separate. Below is the preceding checkpoint.
Author [composed141 handoff](arc06-uat/artifacts/final-integration-execution.md)
now supplies actual Mac full0 and c29 whole-book431/0/19skips. Sole affected
review/current Linux/concrete external-action decision and local integrations
remain pending; these doer receipts close no canonical row.

**Current:** [S05's three fixes are reviewed and merged](arc06-uat/slice05-registry-capability-validation/closing-report.md)
ff-only into the feature parent at36279014/tree5b1755c1. S04's corrected bookc29c39c0
closed9/9 with sole final PASS/root actual reader and actual-bookcwd docs431/0/
19skips. D-2612-BDOC was our copied-binary setup error, resolved without source
repair; separate D-2612-DWRT stays open. No release integration or remote action.
C02 history is preserved, affected S03
local status restored through S05. Children12done/28open/40total; arc A06-04done/
other8open, source/Linux/composition/human and project7done/14open remain held.
Earlier checkpoints are historical.

### Historical checkpoints

CURRENT C02 combined114+66 readback accepted; same Luna/high source/index/build
from dc121515, S03 executed2/5. F01 shared bounded-validator/F02 approved source
reference repair, book frozen0/5 with complete retained intake.37child/ninearc
OPEN/project7done14open, actual platform/fresh/human endpoints unchanged.

CURRENT2026-12-13: fresh composition F01 holds source dc121515 for registry
capability consumer-FS root-validation omission, original-contract correction02
approved (S03used1/5→2/5 after readback). [Fresh report](arc06-uat/artifacts/initial-batch-composition-review.md)
retains exact source/control limits; prior32d localpass preserved as history.
S04 completed full intake/readback only; book frozen, source build lease returned
CDC.37child/ninearc OPEN/project7done14open and platform/fresh/human pending.

S04 initial174-line prompt ready at clean bookee850eab/tree13c84184, source local
PASSdc121515 at32d41d16, copied binary65e405...0abc. Same Luna/high, S040/5;
readback/book lease pending. Source build-only fresh review separate from book
authorship; all canonical/platform/fresh/human states and counts unchanged.

Current2026-12-13: S03 independent LOCAL PASSdc121515/tree81254a23 after1/5,
own full Mac0/current saved-cold public-v1/generated-v2/policy/old-host proof;
[exact verification/retro](arc06-uat/slice03-provider-installation-metadata/cdc-verification.md)
records no unresolved local finding. S04 local predecessor met under retained
sequence. Canonical37child/ninearc OPEN and project7done/14open unchanged;
latest-source Linux/fresh final composition and explicit human endpoints pending.

S03 first correction8aba41e1 readback accepted; same Luna/high implementing
from593, executed1/5, source/index/build lease explicitly transferred. All
canonical/platform/fresh/human gates and seven-done/fourteen-open counts retained.

Current2026-12-13: S03 initial593a0a1d is independently HELD for four bounded
original-contract findings, own controls/source review and attested-only full-
gate record retained in [review](arc06-uat/slice03-provider-installation-metadata/artifacts/cdc-593a-review.md).
Preserved correction01 ready pending readback (S030/5 then1/5); CDC owns source/
index/build. No new product/external decision, no S04 assignment or canonical
close. All37 child/nine arc and project7done/14open remain, including latest
actual Linux/fresh composition and explicit human endpoints.

**Current 2026-12-12 — initial Arc06 implementation batch authorized.**
Duncan: “AMAZING! Okay, let's do it! (implementation) Same Autonomous Mode :-D”.
This authorizes the four initially planned Arc06 slices through implementation,
bounded corrections, local commits, independent slice verification and fresh
independent batch composition. The rolling arc stays open for further feedback;
A06-08 and final project acceptance P08-11 remain human gates. No Arc04,
arbitrary new slice, merge, push, publication, release or remote CI follows.
The unchanged explicit role choices are OpenAI `gpt-6.1-sol`/high CDC and
independent review, OpenAI `gpt-6-luna`/high CC, no fallback. Two contributors:
CDC `/root/cdc_arc06` owns planning/design/independent slice review; one Luna CC
at a time owns the assigned source/index/build lease; root owns task checkout
transport, external authorization and actual in-app reader review. Fresh Sol
context gates batch composition. [Arc06's current preflight](arc06-uat/arc-plan.md#execution-preflight)
records dedicated clean task inputs and serial ownership. All 36 child/nine arc
rows were initially open; the later parity steering below adds one child row,
so current child denominator is37 open, with nine arc rows open and project
seven done/fourteen open. The planning-only checkpoint
below is retained as dated history and superseded for this bounded batch.

**Current local checkpoint / bounded sequencing:** S01 source6bf3831 has
independent local Mac/source/public-process PASS, including actual canonical
provider runtime emission by current JS/native frontends through the same Rust
host. Actual Linux/final affected review and canonical closure remain held;
all37 child/nine arc rows stay open. The
[conditional sequencing amendment](arc06-uat/artifacts/initial-batch-sequencing.md)
now permits S02 and then equivalently locally reviewed S03 work while retaining
every original platform/criterion. It selects no S03 schema/consent and grants
no external action. Final book follows actual code contracts; fresh batch/human
endpoints remain. Earlier prerequisite findings below retain their history.

**S03 contract readiness:** root approved the exact v2 schema/consent design
after reading30deef29, with five refinements preserved in the
[accepted contract](arc06-uat/slice03-provider-installation-metadata/schema-contract.md).
This is design acceptance only; source remains v1 and S03 still requires an
independently locally reviewed S02 predecessor. New limits apply only to v2
metadata; --command injects no argv/context ID; --grant is explicit declaration
acknowledgment with no matching-profile bypass or coverage-inference engine.
No external/publication authority or row closure follows.

S01 candidate b76773e5 is locally committed but unaccepted: the full native gate
exposed a file-URL decoding failure on the mandated spaced checkout, reproduced
on the same generated specimen with both current and immutable accepted08 hosts.
Root authorized the narrow standard-API conversion prerequisite and focused
regressions, including its exact required dependency metadata/locks. See
[the recorded scope](arc06-uat/slice01-local-plugin-onboarding/slice-plan.md#post-candidate-bounded-prerequisite-correction02).
No row closes or dependent implementation/remote action is authorized by this
observation; original platform and independent gates remain.

Further actual S01 prerequisites: owned old compiler metadata still selects a
stale frozen graph, and consumer `lykn test` selects published @lykn/lang0.5.2
rather than current-host compiler bytes. Root authorized a bounded metadata-byte
readiness repair and private Lykn resolver bridge: compilation stays JS using
current embedded compiler/owned frozen inputs; the original selected consumer
Deno config retains macro resolution and normal user-graph lock semantics.
No generic resolver, grammar/SDK, source publication or separate JS CLI host.

Duncan asked whether extensions work with both compilers. The extension host,
dispatch/add/preparation are Rust CLI features; JS mod.js is a compiler API,
with no separate extension host. A new originated A06-S01-10 requires actual
canonical-provider CLI/library emission by each current frontend and normal
same-host registration/invocation, separately from JS test compilation. Until
that witness passed, complete provider frontend compatibility was unestablished.
The current local witness above now supplies this bounded canonical runtime
evidence; final affected/platform proof remains held.

**Current 2026-12-12 — UAT planning:** Duncan endorsed automatic consumer setup
and requested detailed slice plans plus an open-ended UAT home. There was a
human project-acceptance row, P08-11, but no dedicated UAT arc. The new
[Arc06 — UAT](arc06-uat/arc-plan.md) plans local `plugin add`, exact JSR
installation/preparation, versioned provider installation defaults, and the
book's normal consumer workflow. Four detailed slice plans/ledgers are prepared;
all 36 child/nine arc rows are open. No implementation prompts are issued or
new Autonomous execution authorized. P08-15/P08-A06 add two open parent rows:
**seven done/fourteen open, twenty-one total**. Arc05 remains historically closed;
this follow-on does not reopen accepted evidence or freeze future design.
Local release08 and bookee850e are planning inputs; remote99 divergence and
unmerged book main remain explicit handoff checks. Earlier status paragraphs
below preserve chronology and are superseded by this current planning checkpoint.

**Final Arc05 checkpoint2026-12-12:** [Arc05](arc05-book-tooling-plugins/closing-report.md)
closes eighteen child/eight arc rows at bookee850e after actual final normal
HTML/EPUB/ZIP, real reader/navigation review and [fresh independent unconditional
PASS](arc05-book-tooling-plugins/cdc-verification.md). Both canonical slice closes
and slice/arc CDC retrospectives are complete. The approved private native tool
at988 replaces both Python programs without executing them; selected Lisp429/
0/19 and native15 retain explicit unchanged-input evidence. Close only P08-14/
P08-A05: project seven done/twelve open. Local task branch remains unintegrated,
book mainf55da/frozen language08 unchanged; remote99a09c7f unvalidated. No next
arc/project close/publication/future implementation or design freeze follows.
Earlier current-status paragraphs below retain historical decisions and gates.

**Current2026-12-12:** S02's exact book-local Rust/Make port is independently
closed9/9 at98827dd, one correction, native15 and actual normal HTML/EPUB/ZIP0
with exact cover/path/content boundary, complete close/retro. Python programs
and active hooks retired without executing them; source08 frozen. S01's first
preserved correction now resumes from988 for four teaching findings and final
reader workflow/whole-book/rendered review. Arc05 has A05-08done/seven open;
project5done/14open. No design freeze or later-arc/external authority.

**Architecture resolved2026-12-12:** Duncan explicitly selected “Book-local
Rust tool and Make targets”. [S02's native-port open set](arc05-book-tooling-plugins/slice02-python-free-book-build/slice-plan.md)
is ready for the same approved Luna6/high CC; source remains book task18f,
language08 frozen, no Python exception or remote action. S01's independent
initial review was5/9; supplementary executable-provider coverage finding
reopens S01-02, now4done/5open with real CLI/429/0/19 evidence retained;
specific chapter corrections resume after accepted port. Arc05 now eight
composition/child rows, including this real prerequisite. Project counts remain
5done/14open and no design freeze follows current documentation acceptance.

**Current update2026-12-12: no Python exception; port prerequisite.** Duncan
instructed porting the two existing scripts to Bash/Make or Rust testing
features. Initial chapter CC stopped and returned the source/build lease;
single-page draft and attested429/0/19skipped docs gate remain preserved, no
independent acceptance. [Arc05v1.1](arc05-book-tooling-plugins/arc-plan.md)
records a real S02 Python-free build prerequisite before S01 rendered acceptance,
held until the exact architecture is resolved. The specific port language
selection does not relax all-other-helpers Lykn policy. No Python execution,
builder bypass or premature new language CLI surface.

**Current2026-12-12: Arc05 is authorized before Arc04.** Duncan requested the
whole general book arc in Autonomous Mode with the same CDC/CC models and no
specific motivating-product mention added to book prose. The [Arc05 plan](arc05-book-tooling-plugins/arc-plan.md)
and [first-slice open set](arc05-book-tooling-plugins/slice01-plugin-authoring-chapter/slice-plan.md)
govern current execution. Requested OpenAI CDC/reviewer gpt-6.1-sol/high and CC
gpt-6-luna/high remain, no fallback. Dedicated book `codex/book-cli-plugins`
starts cleanf55da in `/Users/oubiwann/lab/lykn/.worktrees/book-cli-plugins`;
planning intake5902025. Source local release/0.6.x is now accepted integrated
08a20a1a (root completed the already authorized local Arc03 integration).
The distinct fetched remote maintenance lineage99a09c7f is not this arc's
baseline and is not integrated. Root owns book Git-metadata transport; CDC owns
planning and independent slice review; CC owns book source during assignments;
a fresh approved CDC context independently gates final arc composition.

The exact existing Python builder/test execution remains unapproved after
Operator asked for its add-versus-prohibition chronology; root found both
predate the November6 strict prohibition. [Arc05 policy section](arc05-book-tooling-plugins/arc-plan.md)
records hashes, commits, question and held gates. No Python/build bypass.
Permissible planning, authoring and actual CLI checks can proceed. No new source
implementation/Arc04/other-project resumption, merge/push/publication/release/
remote CI/propagation/project close authorized. Project counts remain5done/14open.

Duncan explicitly wants to keep small or large plugin-system follow-on open
after reviewing the chapter. Arc05 accepts documentation of the recorded
current contract, not a design freeze or project completion; future design and
implementation require a new scoped decision. Earlier current-status paragraphs
below are historical checkpoints, superseded within this Arc05 authorization.

**Current status2026-12-10 Chicago: Arc03 closed18/18child and7/7arc** at
08a20a1aa6da782d01c17244377a4d8a60f3e698 on clean codex/cli-plugins-scaffolder
in .worktrees/0.6.x. [Final verification](arc03-plugin-create-reference/cdc-verification.md),
[close](arc03-plugin-create-reference/closing-report.md) and
[retrospective](arc03-plugin-create-reference/cdc-retrospective.md) reconcile
current independent Mac/full Ubuntu/fresh unconditional composition evidence.
P08-A03/12/13 now done: project remains active5done/14open. Arc04/05 unassigned;
no whole-project acceptance or Arc03 release propagation.

**Arc03 authority recorded2026-12-10 UTC (December9 Chicago).** Verbatim
Operator: “let's get all of the latest code merged to the release/0.6.x branch,
and then let's dive into arc03!” Root completed the authorized clean local
fast-forward release82f1b65b→accepted Arc02 product
6884d0a65aa9f72877a3fb3047ac13cad48f7542, including Arc01; no remote effect.
Whole `arc03-plugin-create-reference` continues in Autonomous Mode through all
slices/corrections (five-pass caps), independent reviews, local commits,
composition, closure and CDC retrospectives. No Arc04 or project closure.

Requested OpenAI roles remain CDC/reviewer `gpt-6.1-sol`/high and CC
`gpt-6-luna`/high, no substitution. CDC `/root/cdc_arc01` owns planning and
final verification; CC `/root/cdc_arc01/cc_arc01` owned source/index during explicit
assignments. Fresh same-approved-model no-edit review checks arc composition;
`cdc-verification.md` records actual independent reviewer attribution.
Implementation home remains `.worktrees/0.6.x`, exclusively reassigned to
dedicated `codex/cli-plugins-scaffolder` created directly from clean6884.
Planning began clean64a1ca21; release6884/Arc02packages6884/Arc01dacb preserved.
Source guides load before dependent edits; authored tooling is Lykn, with no
Python execution. S01 closes9 after1/5 correction; S02 closes9 after2/5.
Fresh assembly found a mandatory independent-read application gap despite prior
guide reading; actual08 Promise:all/pre-acquisition negative resolves it. Earlier
c4/78fe evidence and late named-guide/network-route/format/summary timing retain
their chronology. Current Mac and Ubuntu pass49Rust records/1891cases, creator8,
combined1578/67, docs482/15nonselected, cites64/601 and package16.

Operator explicitly replied “I approve!” to the exact reviewed671/-v2 push and
up to3CI-only Ubuntu attempts on fixed08/gate/tools/permissions. [Verbatim authority](arc03-plugin-create-reference/artifacts/ubuntu-witness-authority.md)
and [primary receipt](arc03-plugin-create-reference/slice02-staged-reference/artifacts/evidence/ubuntu-attempt01/receipt.md)
record root's sole push/run48566784981 success:1/3used,2unused. Complete REST
primary preserves the full gate; initial formatted capture is partial and kept
separately. Expected compile_fail annotations, provisioning WARN and Linux DD53
external-body absence are retained. CDC now owns final planning/source verification
after root returned clean08; no further builds/tests/CI needed. Release/Arc02
stay6884; Arc03 remains unmerged. Only the approved validation ref was pushed.
Unused attempts do not transfer; no publication/PR/release/Arc04 action follows.
Historical checkpoints below retain their original authority/source chronology.

**Completed Arc02 authority — 2026-12-09.** Verbatim Operator instruction:

> Excellent! Let's plan Arc02 down to its first slice, then work through the whole arc in Autonomous Mode with the same CDC/CC models :-D

This authorized `arc02-packaged-plugin-dependencies` through whole-arc planning,
near-slice preparation, implementation/corrections, independent reviews,
local commits, composition, closure and CDC retrospectives. Requested models
remain CDC/reviewer OpenAI `gpt-6.1-sol`/high and CC `gpt-6-luna`/high, with
no substitution. CDC is sole planning owner; CC owns source during explicit
assignments, with serial evidence handoffs. Fresh same-approved-model no-edit
review covers final composition and actual external conditions.

Arc02 consumes accepted Arc01 product
`dacb3a7968c367995a6ed15f0cfff75694019cb8`, not release82. Its dedicated task
branch is `codex/cli-plugins-packages` in the exclusively reassigned existing
`.worktrees/0.6.x` checkout, established from that exact clean product before
source editing. Arc01 branch/ref and release/0.6.x82f1b65b remain preserved.
Planning intake was clean0127eeff. Applicable guide wayfinder/full09 and routed
guides must be read before dependent Lykn authoring, with actual extents kept.

**Current checkpoint: Arc02 closed**,27/27child and7/7arc independently done at
6884d0a65aa9f72877a3fb3047ac13cad48f7542. S01 acceptedbcffe4ce/S02e170a791/
S036884 each close9rows with retrospectives. Actual approved public0.1.0,
separate consumer, final Mac/public/admission and Ubuntu48469837571 at reviewed
validation7edd5141 plus unconditional fresh assembly PASS complete the scope.
See [final verification](arc02-packaged-plugin-dependencies/cdc-verification.md),
[report](arc02-packaged-plugin-dependencies/closing-report.md) and
[retrospective](arc02-packaged-plugin-dependencies/cdc-retrospective.md).
Task6884/release82/Arc01dacb remain unchanged; CDC owns final planning/source
verification after root's lease return. Project P08-A02 closes alongside A01,
17other rows stay open. Arc03 is unassigned. Published sourcebb and later
provider-README-only divergence, process deviations and residual owners remain
explicit; no whole-project closure or source propagation.

Operator subsequently explicitly instructed: “create @lykn/plugin-fixture and
publish 0.1.0 under Apache-2.0 using the reviewed payload, then carry on through
Arc02”. This authorizes only the exact fixture creation/publication in the
[reviewed proposal](arc02-packaged-plugin-dependencies/slice02-pinned-package-command/artifacts/jsr-publication-proposal.md#recorded-publication-authority).
Operator subsequently approved the reviewed7edd validation push and up to3
CI-only Ubuntu attempts on immutable6884 with unchanged full gate/tools/
permissions; root executed the exact push and successful job,1/3 used,2unused.
Exact verbatim authority/ref/counter/history live in arc02 artifacts/linux-witness-proposal.md.
No release, PR, merge, VM or source propagation is authorized.
Arc01's unused CI attempts are immutable-
product/arc-scoped and did not transfer. No further run/upload is needed.
No Arc03 or whole-project closure. Historical authority/checkpoints below
remain provenance, superseded only within this completed Arc02 scope.

**Arc01 closed2026-12-09:** immutable productdacb3a79 now has all27child/7arc
rows independently done, actual Ubuntu48240604239 canonical gate/final diff
passing at reviewed validation322bc701, in addition to local macOS/PTY and
fresh assembly review. [Final arc verification](arc01-local-plugins/cdc-verification.md),
[closing report](arc01-local-plugins/closing-report.md) and complete slice/arc
retrospectives reconcile actual evidence and remaining qualifications. Project
P08-A01 is done;18other criteria remain open. At that close later arcs were
unstarted; Arc02's later closure is recorded above. Historical checkpoints below retain
authority/failure chronology rather than competing current-state claims.

Operator's [verbatim bounded continuation](arc01-local-plugins/artifacts/ubuntu-witness-iteration03.md#bounded-continuation-authority--2026-12-09)
allowed up to3additional immutable-product CI-only attempts.1consumed succeeds,
2unused and no further run. Arc01's codex/cli-plugins-local ref stays atdacb;
the checkout is now reassigned above. Release82 is unchanged; only the named
validation ref was pushed. Ordinary CI
prerequisites remain open as D-2612-M6CI in maintenance. The late mandatory
guide09 audit preserves original intake timing limits. Unused managed checkout
retention/archive refusal remains explicit. No merge/release/publication or
Arc02 work follows from closure.

**Historical Arc01 authority, 2026-12-08:** Duncan said “Let's dive in” in Autonomous
Mode with CDC “6.1 Sol High” and CC “6 Luna High”, and authorized the whole
first arc in one go. This adopts the scoped local-provider contract for
implementation and supersedes the planning-only current-state statements
below, which describe original preparation. The endpoint is Arc01's three
slices including corrections (five-pass cap), independent review, local commits,
closure and CDC retrospectives. No Arc02 advancement, merge, push, release,
publication, remote CI or source propagation is authorized.

**Narrow supplement, 2026-12-08:** the Operator subsequently explicitly
approved the prepared validation push ata0e0e559498f12d0d125e7184d320553e53a837f
and its single Ubuntu make check run on lykn-lang/lykn. The [exact authority
record](arc01-local-plugins/artifacts/ubuntu-witness-proposal.md#operator-authority--2026-12-08)
preserves the submitted question/answer. This supersedes only that specific
external restriction; all other ref/remote writes, repeated runs, merges,
publication/releases, VM setup and later arcs remain unauthorized. Revalidate
identities/ref absence before the exact push, then monitor its actual result.

The one approved operation executed and run48233617883 failed in an unchanged
M6 cached-only dependency prerequisite before plugin/JS/docs Linux populations.
[Original evidence and precise CI amendment](arc01-local-plugins/artifacts/ubuntu-witness-iteration02.md)
retain actual failure and bounded local control. No source/lock/test change or
second push/run is authorized; Linux and final Arc01 closure remain open.

Fresh delta review now passed; local CI-only forward amendment3037433b is
prepared with source/tree equality and task branch restored clean. The linked
iteration02 packet records the exact next refspec/effects for explicit second
approval. No product change, source-suite replay or second external run.

Operator subsequently explicitly approved that exact3037433b forward push
and one additional Ubuntu job. The [verbatim second authority](arc01-local-plugins/artifacts/ubuntu-witness-iteration02.md#second-operator-authority--2026-12-08)
is recorded before action. This supersedes only the second operation's earlier
absence of authority; no other external action or Linux acceptance is inferred.

| Role / actual context | Requested configuration | Scope / ownership |
|---|---|---|
| CDC `/root/cdc_arc01` | OpenAI `gpt-6.1-sol`, high | Planning, design and independent slice review; sole planning mutation owner except explicit serial handoffs |
| CC `/root/cdc_arc01/cc_arc01` | OpenAI `gpt-6-luna`, high | Arc01 implementation and doer evidence; sole task-source mutation owner during assignments |
| Fresh `/root/cdc_arc01/fresh_arc01_review` | OpenAI `gpt-6.1-sol`, high | Independent no-edit arc composition/workflow review completed; Linux/final closure still pending |

These are requested configurations, not an assertion about unreported backend
identity. No substitution is approved. Dedicated task branch
`codex/cli-plugins-local` uses `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`,
reassigned exclusively from a clean checkout at the selected release baseline
`82f1b65b92529979afd6c624183912ca31453927`. The release branch ref is unchanged.
Managed create_worktree was attempted once and stalled; root CDC supervision
authorized suitable existing-checkout reuse after reviewing exact policy. It
later returned a clean unused detached checkout under the host's managed
worktrees/cli-plugins-local/lang directory. Root's managed archive request was
refused with “Could not verify the task’s primary checkout”; it remains unused
and no native deletion fallback was attempted. It is not an implementation
home. Planning remains `.worktrees/planning` on `planning`, preflight `0fb8c379`.

Root subsequently attached the active task checkout to this chat for review
discoverability and retried archival of the unused managed checkout. The app
gave the same primary-checkout-verification refusal. No deletion or active
checkout mutation occurred; retained unused checkout cleanup remains a known
limitation, with no further retry planned.

Two-Contributor arrangements apply. CC returns attested evidence; CDC inspects
actual diffs and reproduces substantive slice claims in cdc-verification.md.
A fresh approved context checks arc composition. Required make check, focused
tests, committed-HEAD citations, all ledger rows and existing Operator gates
remain binding. Existing research is not renewed. S01 is independently accepted
at3d3a9feb and S02 atc8251a68, each with nine done rows, one correction and a
completed retrospective. S03 local candidate dacb3a79 now passes independent
focused/full/citation gates and both actual macOS PTY witnesses. Fresh
composition/workflow review found no actionable issue; local validation branch
a0e0e559 is prepared and the task checkout restored clean. Next action is
explicit Operator approval for the exact proposed GitHub validation push/run.
Linux and final child/arc closure remain open; later arcs
remain unstarted. Prior planning-only narratives below are historical.

Duncan requested research into CLI extensibility on 2026-12-08, naming rebar3
as an inspiration. He then explicitly approved `project08-cli-plugins/` and
the initial `artifacts/research/` home, and requested the project entrypoint
and ledger. He directed that we work through the design before opening arcs
or slices. After the design discussion he requested the project roadmap,
first arc and first slice, selected `release/0.6.x` for the Bitwig-compatible
first implementation, and added a dedicated book arc. This amended plan is
the proposed implementation roadmap for that handoff; it does not dispatch CC.

Planning lives on branch `planning` in `.worktrees/planning`. See the local
[project instructions](AGENTS.md) for the confirmed artifact-home override.
[Initial research](artifacts/research/initial-assessment.md) is saved, including
the existing CLI assessment, external models, candidate architecture, runtime
observations and unresolved decisions. Evidence is doer-attested.

Implementation source is `release/0.6.x`; publication/release remains unassigned.
Arc01 and its first slice have their planning open sets. No source implementation,
implementer assignment or independent acceptance is claimed.

Duncan subsequently endorsed the outlined core principles and developer
experience, including independent tooling integrated through a public contract.
The [Rust mechanisms assessment](artifacts/research/rust-mechanisms.md) answers
his follow-up about host-language facilities. That endorsement establishes
design direction. The [contract candidate](artifacts/plugin-contract.md) now
resolves discovery/execution/context choices needed for the first slice;
later adapters are detailed near their implementation assignments.

At Duncan's request, the [workflow thought experiments](artifacts/research/workflow-thought-experiments.md)
trace an independent tool author and consumer through dependency declaration,
published compilation, invocation, local development and adversarial cases.
They distinguish proposed behavior from source-attested primitives and record
packaging, graph ownership and preparation gaps. These are thought experiments,
not runtime witnesses or accepted implementation contracts.

Duncan also requested canonical plugin/reference precedents and identified the
need for a Lykn counterpart. The [canonical examples assessment](artifacts/research/canonical-examples.md)
recommends a small public-contract reference plugin with a separate consumer,
authoring walkthrough and CI witnesses. P08-12 tracks that delivery; Arc03
details its source home, bundling and exact coverage near assignment.

Duncan endorsed the generic-reference plus Bitwig approach, then proposed
`lykn plugin create test-plugin` and an integration test that runs the generated
child as `lykn test-plugin test-command`. The [recursive scaffold discussion](artifacts/research/canonical-examples.md#duncans-follow-up--a-scaffold-that-creates-a-runnable-plugin)
records this desired experience and its bounded generation/consumption witness.
P08-13 tracks it. The proposed scaffolder fills the generic reference role;
`project-report` is not an additional deliverable. The core owns `plugin`;
Arc03 resolves its bundled Lykn generator's bootstrap and template delivery.

## Requirements and proposed definition of done

The original two operator requirements remain:

1. User/developer-provided tools can integrate as arbitrary Lykn CLI commands.
   Adding such a tool must not require a core change for each provider.
2. Plugin commands must not conflict with core Lykn commands.

The proposed delivery turns these into a public contract with these outcomes:

1. Explicit project registrations expose executable and first-class Lykn
   project providers, predictable catalogue/help and protected core ownership.
   Providers own their command tails and need no provider-specific core patch.
2. A consumer can use a separately authored tool through a declared pinned
   package dependency, with intact metadata/assets/exports, its own prepared
   tool graph and a reversible explicit local development override.
3. Root/config/lock ownership, argv/context, permissions, I/O and supported
   lifecycle/platform behavior have real process/consumer witnesses. Broken
   consumer product builds do not block independent tools or catalogue help.
4. `lykn plugin create` supplies a canonical Lykn-authored reference and
   generates an ordinary plugin. A bounded test builds/tests/stages the child,
   activates it normally in a separate consumer and runs
   `lykn test-plugin test-command` through the public mechanism.
5. Bitwig adopts the public contract for a useful agreed tool without a
   privileged plugin pathway. Host behavior is witnessed in its owning project.
6. The book's tooling chapter explains the capability, mechanics, inspirations,
   worked reference and third-party authoring, with executed examples and
   rendered-book checks. It explains Lykn's unified language/tooling CLI.
7. Children and project composition receive independent review, findings are
   dispositioned, public guidance matches delivery, and Duncan accepts the
   demonstrated result. Child completion alone does not close the project.
8. A consumer adds a local or exact JSR plugin through a public command that
   derives registration, host resource paths and dependency/preparation data
   from project/provider metadata. Meaningful ambiguity and capability choices
   remain explicit; hand-writing nested JSON is advanced configuration, not the
   normal installation workflow. Provider defaults and book guidance agree with
   the actual accepted installer. Arc06 carries this follow-on requirement.

The explicit 2026-12-14 expansion adds these outcomes, verified by P08-16–21:

9. Agree a finite retained compiler/language core and account for every command,
   subcommand and alias; migrate every remaining command through the plugin host.
10. One catalogue governs core/shipped/project command ownership, dispatch and
    alphabetically ordered help, preserving static discovery and provider tails.
11. Shipped plugins retain native engines where appropriate, existing public
    behavior and useful per-command code boundaries; no parallel shadow dispatcher
    may make a command a plugin in name alone.
12. Compiler operations, provider preparation and new-project installation remain
    usable without a project-plugin bootstrap cycle or missing shipped resources.
13. A project's own mdify command has generated, explicit setup and scoped
    permissions, then supports both requested invocations without hand-edited
    nested host JSON. Preserve independent local and exact-registry providers.
14. Rewrite the CLI narrative and align the mdify project chapter with actual
    delivery, then independently verify the converted system before resuming
    rolling UAT. Historical book acceptance does not close the new rewrite.

JSR is the proposed first registry route; npm plugin-export support remains a
separate decision. Preserve existing npm behavior. Global installation, ambient
PATH discovery, build hooks/provider DAGs, native dynamic libraries, an embedded
VM and a rich compiler SDK are later-scope decisions with consumer-driven
re-entry conditions in the contract. No release/publication is authorized.

## Design agenda

| Decision | Concrete question | Current state |
|---|---|---|
| Discovery and activation | How does a provider opt in? | Delivered explicit consumer registrations; proposed host also registers shipped providers statically. No ambient PATH discovery or implicit activation of library dependencies |
| Provider contract | Which execution and compatibility boundary? | Delivered external providers retain child processes and v1 context/exits; user selects statically linked native Rust shipped providers through the shared host, beginning with fmt in Arc07 S02 |
| Naming and dispatch | Ownership, duplicates, help and parser escapes | Accepted core check/compile/run; common core/shipped/project catalogue, alphabetic static help, protected aliases and opaque external tails. External `help NAME` remains unsupported usage2 |
| Host services | Which build/project services must providers use, and through which stable public interface? | External tools retain public CLI orchestration; core and proposed native shipped plugins share existing internal engines without a new public compiler SDK |
| Project/provider boundaries | Which config/graph owns compilation and execution? | Delivered separate-provider graphs and consumer-owned grants remain; proposed own-project commands need an explicit admission/build/cwd decision |
| Distribution | Pins/offline behavior, metadata/exports and local overrides | Exact JSR route and overrides delivered in Arc02/06; retain locks/integrity. npm plugin parity remains a separate decision |
| Delivery scope | Source/release home and checks | Arc07 local Autonomous work uses dedicated codex/cli-command-catalogue from current7a5; release transport and concrete remote effects remain root-owned/held. Arc06 human UAT stays held; later arcs remain unassigned |
| Scaffold and bootstrap | How does create obtain its generator? | Delivered bundled Lykn reference remains; proposed shipped management/build providers must work before optional project loading and survive binary copying |
| Consumer onboarding | How are dependency, registration and permissions generated? | Arc06 delivered local/JSR add from static metadata; proposed Arc11 extends actual setup to project-owned commands with explicit scoped consent |

Use illustrative `lykn bitwig build` / `lykn bitwig deploy` commands and an
unrelated command to walk through these decisions. The names do not assert
existing commands or accepted Bitwig host behavior; the first-slice manifest
candidate is specified separately in the contract.

## Arc roadmap

| Arc | Delivered capability | Inputs and boundary | Planning state |
|---|---|---|---|
| [Arc01 — local plugins](arc01-local-plugins/arc-plan.md) | Explicit registration, static catalogue, executable and Lykn-project providers, local lifecycle and public guidance | Existing 0.6.x facilities; no consumer build dependency for independent tools | Closed2026-12-09:27/27child and7/7arc done atdacb3a79, fresh review/macOS/PTys/actual Ubuntu48240604239 full gate/final diff |
| [Arc02 — packaged plugin dependencies](arc02-packaged-plugin-dependencies/arc-plan.md) | Pinned consumer tool dependencies, metadata/exports/assets, graph/lock preparation and reversible local overrides | Accepted Arc01 dacb | Closed27child/7arc at6884, actual JSR/Mac/Ubuntu/fresh assembly; now locally integrated release/0.6.x |
| [Arc03 — create/reference](arc03-plugin-create-reference/arc-plan.md) | Bundled Lykn scaffolder/reference, ordinary generated plugin and separate consumer, bounded staged-child invocation test | Accepted6884 lineage; original source08/validation671 evidence | Closed18child/7arc, independent Mac/Ubuntu48566784981 and fresh03; subsequently integrated into release/0.6.x |
| `arc04-bitwig-plugin-adoption` | A useful Bitwig tool consumes the public extension contract | Accepted host contract plus an agreed Bitwig operation and available owning-project substrate | Roadmap only; no invented host readiness |
| [Arc05 — book tooling plugins](arc05-book-tooling-plugins/arc-plan.md) | General tooling chapter teaches the capability through the reference and third-party authoring | Original accepted08 API/reference; coordinate closed Arc16 edition; no specific consumer claims | Closed2026-12-12: eighteen child/eight arc at bookee850e, native988, formats/reader/fresh PASS; subsequently published, with expanded rewrite now owned by proposed Arc12 |
| [Arc06 — UAT and follow-on changes](arc06-uat/arc-plan.md) | Rolling code/docs feedback home; local/JSR onboarding, installation defaults and updated book walkthrough | Initial five accepted slices and actual public v1 fixture; source/book delivery evidence retains exact revisions | Initial40child done/arc7done2open; hands-on UAT held2026-12-14 for proposed07–12 conversion/rewrite and Duncan's resumption decision |
| [Arc07 — command catalogue](arc07-command-catalogue/arc-plan.md) | One catalogue with alphabetic root/nested help and real native Rust fmt; core check/compile/run retained | Accepted sourceaf817/core3-nativefmt1-legacy10 and external contracts | CLOSED9/9/children16of16; actualMac0/CDC12native0/Ubuntu6of6/physicalnative5/solefinalPASS, delivered usable releaseaf817 |
| [`arc08-developer-command-plugins`](arc08-developer-command-plugins/arc-plan.md) | `test`, `lint`, `new` are shipped plugins with their existing modes and generated-project runway | Arc07 host, reusable native engines and affected test/docs/compiler consumers | Active authorized Autonomous Mode; lint → new → test, reviewed first prompt issued on commit handoff at currentd5 |
| `arc09-workspace-command-plugins` | `build`, `dist`, `add`, `link`, `unlink`, `publish` use the shared host | Arc07; coordinate maintenance dependency/staging owners, preserve install/preparation and package gates | Proposed roadmap; decompose near execution |
| `arc10-plugin-management-plugins` | Six `plugin` children use one shipped management provider and the normal host | Arc09 protected build/preparation plus existing installer/package/scaffolder; no shadow dispatcher | Proposed roadmap; decompose near execution |
| `arc11-project-owned-commands` | A project's own tool becomes `lykn mdify`, with generated setup and explicit scoped access | Arc10; agree own-project admission/build/cwd and permission UX, retaining separate providers | Proposed roadmap; current `plugin add .` is unsupported |
| `arc12-plugin-cli-book-and-composition` | Rewritten CLI/book examples and complete converted-command composition make renewed UAT useful | Accepted07–11, actual mdify workflow, book-edition owner, current platform/package proof | Proposed roadmap; Arc06 resumption remains Duncan's decision |

Only near implementation slices are planned deeply. Each implementation
increment includes relevant tests and user/developer guidance; Arc05 is the
additional book narrative and walkthrough, not a reason to delay those docs.
Later arcs are decomposed near assignment. The [project ledger](ledger.md)
tracks each arc plus project-scale composition independently.

Duncan specifically requested detailed initial UAT plans, so Arc06 documents
all four selected slices now. Their implementation prompts wait for exact
accepted predecessor inputs. Arc06 stays open for concrete further feedback;
finishing its initial batch does not automatically close UAT, start Arc04 or
fulfil final human project acceptance.

**2026-12-14 ordering amendment:** Arc06's initial batch has since been accepted
40/40 and delivered. Duncan now holds hands-on UAT for the conversion above.
Proposed delivery order is07 →08/09 →10 →11 →12 → renewed06; Arc04 remains a
separately selected adoption arc. Arcs08 and09 need the accepted host, not each
other's entire scope; only run parallel mutations with separately owned stable
worktrees. Plan late/deep after the design choices are agreed. Do not materialize
six speculative implementation packets or infer execution from roadmap entries.

## Book arc requirements

**Current expansion:** the closed Arc05 below remains historical delivery.
Proposed Arc12 owns the complete CLI-section rewrite plus Chapter36 mdify
setup/entrypoint/workflow, relevant Chapter31 deployment wording and tooling
cross-references. Teach the selected core/plugin split, alphabetical catalogue,
shipped and user-authored providers, actual generated setup and permissions.
Use `lykn mdify` as a working example rather than replacing only two shell lines.
Keep the book general, credit relevant inspirations and avoid implying a current
REPL or a dependency-free compiler/runtime. Existing Rust/Make book validation,
whole-book fence checks, HTML/EPUB and visible navigation checks remain required.

Arc05 adds sections to the existing tooling chapter, principally
`src/part6/chapter30/4-lykn-cli.md`, with chapter introduction/navigation updates
where needed. The book remains in its separate repository (`book/` resolves to
`/Users/oubiwann/lab/cnbb/lykn`), inspected on `main` at
`f55da0e86068ce1aa27581fe1199b68258e64f3f`. Select its authoring branch when
the arc is prepared. Coordinate the existing
[0.6.0 book-edition arc](../project02-language-toolchain-alignment/arc16-book-0.6.0-edition/arc-plan.md)
and preserve its edition gates; do not create a parallel book project.

The narrative covers discovery/activation and process execution, context and
provider/consumer ownership, the Cargo/Rebar3/GitHub CLI inspirations, the
canonical generated example, and how readers build/test/share their own plugin.
Explain which features are borrowed from each project, not just their names.

Give special attention to `lykn` as the language's primary executable and plugin
host: users invoke language and third-party tooling through the same command,
rather than a separate Cargo- or Rebar3-style front door. Explain this as a
user-facing interface distinction. Do not assert zero compiler/runtime
dependencies, uniqueness across all languages, or a presently implemented REPL.
The architectural narrative may explain the shared language entrypoint without
adding REPL implementation to this project's scope.

Execute the walkthrough through supported Lykn commands and normal activation;
reconcile snippets with the actual accepted interface. Run changed-example
checks, the existing whole-book documentation gate, navigation and rendered-book
checks required by the book's own instructions. Retain and route pre-existing
failures. Historical preparation identified existing Python components and
required an explicit policy/substrate disposition before execution. Duncan
subsequently directed and selected the book-local Rust/Make port; Arc05 S02
delivered it and retired both Python programs/hooks without executing Python.
That narrow product authority did not broaden generic helper policy. The
initial planning step itself made no book-source/tooling change.

## Relationships and source context

- Bitwig's separate `project01-foundations` is the motivating consumer, with
  a proposed later development loop. Its host, bundle and deployment decisions
  remain owned by that repository. This project is not declared a blocker for
  early Bitwig experiments; explicit `lykn run` tooling can precede integration.
- Projects 02/03 own adjacent toolchain and language work. Project 07 contains
  related authoring and core-library research. No whole-project dependency on
  their completion has been established here.
- Source evidence is from `release/0.6.x` at
  `82f1b65b92529979afd6c624183912ca31453927`, worktree `.worktrees/0.6.x`.
  The assessment identifies the separate 0.7.x/0.8.x and Bitwig revisions.
  Do not infer branch parity, integration authority or an implemented future
  standard library from these relationships.

## Workflow, evidence and next action

**Current endpoint:** Arc07 and its two slices are closed, reviewed and delivered.
The 2026-12-14 Arc08 authorization above supersedes the previous stop-at07 for
Arc08 only. First S01 packet has root review PASS, issued on commit handoff;
explicit post-commit root GO remains before execution. No source implementation
yet. Preserve exact source/platform/delivery evidence and all earlier failed/
proposed records. No Arc09–12/UAT advancement or book writes.
Project-owned setup/cwd/grants stay a later decision; no longer a blocker to
the selected Arc07 core/native design. Arc07's concrete root receipts resolve
its platform/integration gates; future effects retain their own scope. Older issued assignments
and acceptance evidence retain their original scope and limits.

The following planning-phase narrative is historical and superseded for Arc01/02
by the current authority/preflight above. It does not revoke the subsequent
implementation authorization.

This chat acts as CDC for research framing and design with Duncan. No CC or
CRC is assigned. The framework's default for future implementation is the
Two-Contributor Workflow, subject to the eventual plan and assignment. Neither
Autonomous nor Expedited Mode is selected. Self-checks cannot independently
accept their author's implementation or close project composition criteria.

The initial investigation is bounded to the CLI/planning inspection, named
Rebar3/Cargo comparison, relevant Deno/Clap contracts and a design assessment.
It has reached its reporting point. This setup preserves that work; it does
not renew or expand the investigation into a prototype, ecosystem census or
Bitwig host trial. Additional investigations need an agreed question, consumer,
scope/resource bound and stopping condition.

Duncan's subsequent questions authorized two bounded design follow-ups: the
available Rust mechanisms, and author/consumer workflow thought experiments.
Both stop at a source/documentation-backed assessment and recommendations;
they commission no prototype, publication, full packaging audit or host trial.
No additional time/cost budget was supplied or inferred. Findings requiring
implementation or broader investigation return to the design discussion.

The subsequent canonical-example question authorized a bounded comparison of
official examples/templates and a Lykn reference-delivery recommendation. It
does not commission implementation of those examples or a wider ecosystem audit.

The later planning request authorizes the roadmap, first arc and first slice;
the book follow-up adds Arc05 and its explicit teaching obligations. The
[first-slice plan](arc01-local-plugins/slice01-executable-command/slice-plan.md)
and `cc-prompt.md` form a concrete candidate assignment. The first slice proves
explicit executable registration with a real separately compiled Lykn provider;
first-class automatic source preparation follows in Slice02.

Next action is Operator review/handoff of this planning package to CC. No
implementer has been dispatched and no source files changed. Implementation,
independent review, composition and human acceptance remain future work.

## Version history

- v1.59 — 2026-12-14: Arc08 CLOSED9/9/child24/24 atdeliveredc659, fresh endpoint
  PASS and exact-head Ubuntu6/6/canonical workflow. P08-A08 done raises project
  to12done21open33; remaining conversions/book/UAT stay open, stop at08.

- v1.58 — 2026-12-14: S03 locally closes8/8 atc659/current independent27/
  native0; all child24done, arc3done6open9. CLI03 actual repair accepted locally;
  final platform/composition/delivery pending, project totals unchanged.

- v1.57 — 2026-12-14: S02 closes/currenta7 after clean upstream reconciliation;
  issue S03 with explicit user staging expansion/root-approved bounded policy,
  same9sourcepaths, real CLI03 route; no extra arc or compiler rewrite.

- v1.56 — 2026-12-14: Arc08 S01 closes8/8 at3c4c after one bounded fixture
  correction; open S02 native new with precise owned-helper/bootstrap contract.
  Arc1done8open, project statuses unchanged; final current arc gates retained.

- v1.55 — 2026-12-14: explicit whole-Arc08 authorization and refreshed/rebased
  af817 dependency/currentd5 execution baseline; open lint/new/test arc and
  reviewed first lint packet issued on root commit handoff. Same
  selected models, new bounded contexts, all33 project statuses unchanged.

- v1.54 — 2026-12-14: Arc07 CLOSED9/9/children16of16 at publishedaf817,
  actual current Mac/Ubuntu/physical native paths/sole final PASS and canonical
  fresh binary/help/fmt delivery. P08-16/17/A07 done, project11done22open33;
  maintenance help finding reconciles actual evidence; stop07/laterbookUATheld.

- v1.53 — 2026-12-14: S02local6done2open8 ataf817/currentfullmake0 and CDC12native0;
  solepretransportcompositionPASS, actualLinux native filesystem case/formal
  close/delivery remain open. No project row closes; user UAT/later arcs held.

- v1.52 — 2026-12-14: root reads/passes the detailed S02 plan/prompt;
  initial8row assignment issued from9ff, samecontexts/models. No source edit or
  implementation acceptance follows planning; final arc/remote effects open.

- v1.51 — 2026-12-14: S01 closes8/8 locally at9ff after correction1/5,
  actualfullmake0 and independent9/native0; arc1done8open9, S02 detail next.
  Project8done25open33 and final platform/delivery/human holds unchanged.

- v1.50 — 2026-12-14: user selects core check/compile/run and shipped native
  Rust; authorizes whole Arc07 Autonomous/same models. Root approves two useful
  slices/static help policy; root reads/passes complete current7a5 first S01
  packet and the initial prompt is issued for intake/readback before source lease.
  Project33 rows8done25open and held human/UAT/later-arc boundaries unchanged.

- v1.49 — 2026-12-14: Duncan's explicit conversion scope, qualified by a retained
  compiler-bound subset, adds six capability/six arc rows (33 total,8 done25open).
  Recorded source-grounded core/shipped-provider proposal and07–12 roadmap,
  alphabetical help/mdify requirements, maintenance intake and UAT hold. Prior
  forty-row acceptance retained; new design/execution and human gates stay open.

- v1.48 — 2026-12-14: fixture-onlyfc7 preserves all15 assertions; forced-
  colour15+sole2, normal source FF/push0 and replacement49337164376 SUCCESS6/6
  complete promotion. Product/book acceptance and human-open/counts unchanged.

- v1.47 — 2026-12-14: source normal push reachesa6db/exacte974 tree. Normal
  49334924259 fails3/6 at two fixture boundaries; preserved one-file08 repairs
  harness only. Acceptance/counts/rolling/human endpoints unchanged.

- v1.46 — 2026-12-14: actual release-resident fresh build and ordinary UAT
  smoke complete P08-15; project8done13open. Source7d/book2f unchanged,
  children40/40/arc7done2open, rolling/human/publication boundaries retained.

- v1.45 — 2026-12-14: Arc06 exact7d/book2f final platform acceptance closes
  remaining28 children;40done0open, arc7done2open. Root local FFs are actual;
  release artifacts/UAT smoke precede P08-15 completion. Rolling/human and
  publication boundaries, prior evidence identities and scalar limits retained.

- v1.44 — 2026-12-13: release345 advance requires focused0c revalidation;
  preserve actual3d Ubuntu PASS and exact approval/observation attribution.
  No implementation, row closure or permission expansion follows.

- v1.43 — 2026-12-13: Arc06 new3d/2f LOCAL PASS after required fresh gates and
  sole16; replacement893 payload ready for reserved external decision. Old
  results retained, platform/integration/human obligations remain open.

- v1.42 — 2026-12-13: Arc06 own-branch rebase authorized onto rewrittenead,
  new3d tree requires appropriate fresh proof; old141/147 retained as history,
  obsolete CI proposal cancelled. Narrow revalidation02 adds no feature/slice.

- v1.41 — 2026-12-13: Arc06 sole independent local PASS141; exact local-only147
  Ubuntu payload ready for reserved concrete decision. All platform, integration
  and human holds remain; no canonical row closes from local readiness.

- v1.40 — 2026-12-13: Arc06 final composition uses current release8a9 plus
  onboarding362; record authorized validation/local-integration/UAT sequence,
  preserved12-commit transport and unchanged acceptance denominators.

- v1.37 — 2026-12-13: Arc06 S05 three-row repair independently accepted/merged
  to feature parent, then S04 resumption with retained intake. No release merge
  or project-row closure; original feature/platform/human obligations remain.

- v1.36 — 2026-12-13: Operator directed S05 to finish the paused two-file
  registry validation/regression/reference repair and merge it ff-only to the
  parent feature before returning to S04. Prior C02 history and all original
  feature/platform/human gates remain; no release integration is authorized.

- **v1.30 — 2026-12-12:** record root-reviewed concrete S03 v2 contract/examples/
  refinements before coding. Preserve proposal history, source-v1 current state,
  S02 predecessor gate and all37/nine canonical/platform/human requirements.

- **v1.29 — 2026-12-12:** record S01 independent local6bf3831 PASS and the
  root-authorized conditional sequence while current Linux/canonical closure
  remain held. All37 child/nine arc rows and final affected/gate/composition/
  human requirements retained; no source/remote/publication scope expansion.

- **v1.28 — 2026-12-12:** record proven stale-cache/published-compiler route
  prerequisites and root's bounded private Lykn bridge choice before coding;
  add Duncan-originated provider compiler-compatibility row. Child denominator
  rises36→37; all remain open, arc nine open, parent seven done/fourteen open.
  Preserve actual inline-JS process deviation and message-only trailer repair;
  no retroactive compliance or acceptance claim.

- **v1.27 — 2026-12-12:** bubble up root-authorized S01 file-URL gate prerequisite
  at candidate b76773e5 before coding. Preserve full-gate failures and every row;
  no sequencing amendment, platform acceptance or external action.

- **v1.26 — 2026-12-12:** record the explicit four-slice Arc06 Autonomous
  implementation authorization, unchanged selected models, dedicated task homes,
  serial leases and independent batch endpoint; rolling UAT/project human gates
  and all external-action restrictions remain open.

- **v1.25 — 2026-12-12:** add rolling Arc06 UAT and four detailed local/JSR/
  metadata/book slice plans after consumer-onboarding feedback. Add P08-15 and
  P08-A06 open: seven done/fourteen open. Planning only; preserve closed arcs,
  separate source/book baselines and human project/UAT acceptance.

- **v1.24 —2026-12-12:** Arc05 closes eighteen child/eight arc at bookee850e,
  accepted native988, actual final normal formats/visible reader and fresh
  independent unconditional PASS, complete closes/retrospectives. Close only
  P08-14/P08-A05: project seven done/twelve open. Preserve source/main/history,
  no integration/publication/next arc/design freeze; Operator follow-on remains open.

- **v1.23 —2026-12-12:** S02's native prerequisite closes9/9 at988 on actual
  formats/native15, all failures/history and retrospective retained. Resume S01
  correction01; final general chapter/fresh composition still gate Arc05.

- **v1.22 —2026-12-12:** supplementary S01 review reopens overbroad
  provider-kind disposition for missing executable-adapter teaching; preserve
  original five/four tally and actual proof, current four/five. S02 unaffected.

- **v1.21 —2026-12-12:** exact book-local Rust/Make choice resolves S02
  architecture. Open complete substantive port packet; retain S01 independent
  five-done/four-open result, findings/history, frozen language08 and all final
  rendered/composition/retrospective gates.

- **v1.20 —2026-12-12:** Arc05 surfaces original builder policy and Operator
  directs port of both Python programs. Preserve S01 draft/tests/timing evidence,
  hold dependent work, add real build prerequisite with architecture disposition
  before implementation. No scope/evidence loss or Python exception.

- **v1.19 —2026-12-12:** Duncan opens Arc05 before Arc04 in Autonomous Mode,
  keeping unchanged selected models and future design flexibility. Record book
  task branch/frozen local08 baseline versus fetched remote maintenance, complete
  first-slice open set and existing-builder policy blocker. All prior evidence
  retained; no source implementation or external action authorized.

- **v1.17 —2026-12-10 UTC:** record Operator's local release integration and
  whole Arc03 Autonomous authority; dedicated scaffolder branch starts6884.
  Correct stale Arc02 roadmap status; no external authority or Arc04 start.

- **v1.16 —2026-12-09:** close only Arc02/P08-A02 at6884 after27child/7arc,
  actual JSR, final Mac/direct admission, Ubuntu48469837571 and unconditional
  fresh assembly. All reports/retrospectives retain failures, deviations/debt;
  17other project rows remain open, no Arc03/source propagation.

- **v1.15 —2026-12-09:** S03's full open set is issued from accepted e170,
  with nine rows, explicit local source/permission/ignored-state/Git/atomic
  integration and actual point-of-use composition. Linux/final fresh gate
  remains held for concrete separate external approval; no Arc03 advancement.

- **v1.14 —2026-12-09:** Arc02 S02 independently closes9/9 at e170a791 after
  actual approved JSR publication and separate consumer/lock/graph/grant/lifecycle
  controls. Retain exact publishedbb provenance versus later README divergence,
  four corrections, gate applicability and retrospective. Arc02 now3done/4open;
  S03 follows, with real Linux/fresh assembly and no further external authority.

- **v1.13 —2026-12-09:** S02 issued at planning c9b6192f from acceptedbcffe4ce,
  with fresh packet review and corrected pre-edit intake provenance. Actual
  source/registry/platform acceptance remains pending; same whole-arc endpoint.

- **v1.12 —2026-12-09:** S01 publisher increment independently accepted9/9 at
  bcffe4ce, A02-01 done/six open. Preserved all corrections, actual local gate
  and author controls, retrospective and residual owners. S02 is next from
  accepted input; registry/platform/Operator gates and whole-arc endpoint stay.

- **v1.11 — 2026-12-09:** Operator opens whole Arc02 Autonomous Mode from
  accepted Arc01 dacb on dedicated package task branch. Resolve descriptor/
  pin/lock/offline/override direction, three-slice arc and first publishable-
  provider assignment. Exact selected fixture is local preparation only;
  public upload/platform effects remain separately gated. No Arc03.

- **v1.10 — 2026-12-09:** Close Arc01 with all 27 child and seven arc rows,
  actual macOS/fresh assembly/Ubuntu full gate and final tracked diff. Only
  P08-A01 closes at project scale; eighteen criteria remain open. Preserve
  failed runs, guide audit, ordinary-CI debt and unused-checkout limitation.

- **v1.9 — 2026-12-08:** Recorded exact submitted approval of3037433b and
  one additional Ubuntu job before action; all other boundaries remain.

- **v1.8 — 2026-12-08:** Exact minimal CI-only amendment3037433b passed
  independent delta review and local proof; awaits explicit second push/job
  approval. No product or canonical-gate change and no Linux closure.

- **v1.7 — 2026-12-08:** First approved Ubuntu run failed an unchanged M6
  external-cache prerequisite. Preserved original logs and targeted diagnosis;
  minimal workflow amendment awaits fresh review/exact second approval.

- **v1.6 — 2026-12-08:** Recorded explicit Operator approval of the exact
  prepared validation push/single Ubuntu job before external action. Retained
  verbatim authority and all remaining boundaries; Linux is not yet witnessed.

- **v1.5 — 2026-12-08:** Fresh arc/workflow review completed without actionable
  finding; prepared exact local CI-only branch/commit a0e0e559 and restored task
  checkout.25/27 child and5/7 arc rows done. Linux and final closure remain
  open pending Operator's concrete external approval; no remote/future arc work.

- **v1.4 — 2026-12-08:** S03 final local candidate dacb3a79 independently
  passes focused/full/citations and both PTY witnesses; Ubuntu proposal and
  fresh composition/workflow review are prepared. Linux/arc closure stay open;
  no remote authority or later arc is inferred.

- **v1.3 — 2026-12-08:** S02 independently accepted atc8251a68 after one
  correction, with nine done rows and retrospective; S03 issued from that exact
  baseline. Kept Linux runtime/fresh composition and later-arc/Operator gates.
  Recorded active attachment and repeated unused-worktree archive refusal;
  no remote action or source propagation.

- **v1.2 — 2026-12-08:** Arc01/S01 delivered the executable increment after
  one correction, with nine independently reproduced rows and retrospective;
  S02's exact local adapter is issued. Retained higher-scale composition and
  all later-arc/Operator gates; no roadmap change or external action.

- **v1.1 — 2026-12-08:** Applied Duncan's whole-Arc01 Autonomous Mode and
  explicit role/model/settings; recorded dedicated task branch, exclusive
  ownership, independent review/composition gates and retrospectives. Preserved
  prior planning-only history; no future arc or external action authorized.

- **v0.1 — 2026-12-08:** Opened the operator-approved project home, preserved
  initial research, established the entrypoint and open ledger, and recorded
  design-before-decomposition. No architecture, release or implementation
  authority is inferred from the setup approval.
- **v0.2 — 2026-12-08:** Recorded Duncan's endorsement of the core principles
  and developer experience, and added the requested Rust-mechanism assessment.
  Kept mechanism selection, release assignment and decomposition open.
- **v0.3 — 2026-12-08:** Added Duncan's requested author/consumer workflow
  analysis, including compilation ownership, explicit activation, executable
  graph/lock preparation, local overrides and counterexamples. Recorded
  cross-project staging candidate D-2612-TPKG without authorizing a repair.
- **v0.4 — 2026-12-08:** Added official reference/scaffolding precedents and
  proposed canonical plugin/consumer delivery, tracked as P08-12. Detailed
  behavior and implementation scope remain for design; no arcs opened.
- **v0.5 — 2026-12-08:** Recorded Duncan's `lykn plugin create` direction,
  generated-child invocation test and generic-reference plus Bitwig endorsement.
  Added P08-13, preserved bootstrap/namespace/activation decisions, and kept
  the witness explicitly bounded to generation plus normal consumption.
- **v1.0 — 2026-12-08:** Under Duncan's planning request, selected 0.6.x source,
  recorded the proposed contract and five-arc roadmap, opened Arc01 and its
  first slice, and added the requested book arc. Release stays unassigned;
  no source implementation, dispatch or independent acceptance is claimed.
