# Arc06 S01 — local plugin onboarding

Status: technically closed10/10, 2026-12-14; [final CDC acceptance](cdc-verification.md#final-technical-closure), exact7d/book2f. Original assignments/checkpoints below remain history; rolling/human acceptance stays separate.
[Arc](../arc-plan.md), [ledger](ledger.md). Exact source input is clean task
`codex/cli-plugin-onboarding` at `08a20a1a`; historical planning-only scope is
superseded by current arc authorization. No acceptance is implied.
Artifacts: implementation/review logs and retained failure evidence in this
slice's `artifacts/`, created when produced; shipped guides stay in source.

## Current execution and resolved readiness decision

Authorized 2026-12-12 under the current arc preflight. Task source is attached
`codex/cli-plugin-onboarding` at08a20a1a; CDC owns planning and independent
review. Initial prompt is complete; assignment history below records issue/lease.

Source inspection found `plugins.rs::launch_lykn_project` always invokes
provider `build`, contrary to this new workflow's author-build/unbuilt-failure
oracle. Root explicitly dispositioned this as an engineering mechanism within
the approved contract: generated `lykn-project` registrations carry optional
`buildPolicy:"existing"`; omission preserves legacy manual auto-build. Catalogue
namespace remains1, old hosts reject this unknown provider field for the entry
while preserving unrelated entries. Package/source metadata and descriptor v1
remain unchanged. New hosts validate the policy exactly, never ignore it.

Existing-build invocation statically re-admits the authored export/assets and
requires canonically confined regular built entrypoint/assets, with built asset
bytes matching declared source assets. No build/source evaluation occurs; missing
or invalid output gives an actionable author `lykn build` instruction. Current
build outputs carry no source freshness manifest: do not claim that these checks
prove compiled code corresponds to subsequently edited source. Authors rebuild
after source edits. Source removal/retargeting, missing/escaped assets and outputs
are checked before spawn. Explicitly preserve old manual registration controls.

## Assignment history

| Prompt | Date / predecessor | Reason and disposition |
|---|---|---|
| `arc06-uat/slice01-local-plugin-onboarding/cc-prompt.md` | 2026-12-12; none | Issued at planning925f02a9 to `/root/cdc_arc06/cc_arc06_s01`, requested OpenAI gpt-6-luna/high, fork none. Superseded before source edits by refinement01; preserved original assignment. |
| `arc06-uat/slice01-local-plugin-onboarding/cc-prompt-iteration01.md` | 2026-12-12; initial prompt | Issued at planningbb4c6de8 to same CC, acknowledged. Active pre-edit refinement: exact ordered integer JSON/unsupported-numeric refusal and corrected CC close-record ownership. Initial superseded before source edits; executed corrections0/5. |
| `arc06-uat/slice01-local-plugin-onboarding/cc-prompt-iteration02.md` | 2026-12-12; b76773e5/refinement01 | Issued at planning75620f51 to the same Luna/high CC and acknowledged. Root-authorized file-URL prerequisite plus retained runtime-denial/broken-consumer/core controls and older-host wording. Intake/readback precedes edits; becomes executed correction1/5 when begun, no reset of pre-edit history. |
| `arc06-uat/slice01-local-plugin-onboarding/cc-prompt-iteration03.md` | 2026-12-12; returned02/317ea same tree as archived8bc | Issued at planning69830be8 to same Luna/high CC, acknowledged. Approved normal cache/current-host JS workflow bridge, original policy/summary/sort/missing controls and user-originated canonical-provider frontend witness. Intake/readback complete; active executed pass2/5, original history retained. |
| `arc06-uat/slice01-local-plugin-onboarding/cc-prompt-iteration04.md` | 2026-12-12; returned03/5083dad | Issued2345e356/readback411648dd; addenda01/02 preserved48b1dd76/590e3f2d. Returned clean6bf3831 with doer full gate0; independently locally verified with own full gate/public controls. Used pass3/5, no reset; CC lease returned to CDC. Canonical platform/closure held. |

Current: clean6bf3831deb9915df566fc5cdbc17f96b4f73d0fe has independent local
source/Mac/public-process PASS; no unresolved local correctness/policy finding.
Source/index/build returned to CDC. See cdc-verification.md and retrospective.md
for exact own gate, first red/type-cache prerequisite, pristine-old scaffold,
compiler-provider/CLI/negative/package receipts. All ten rows stay canonically
open for final actual Linux/affected review/close. The Arc06 v0.6 conditional
sequencing amendment now permits S02 preparation/assignment from these locally
accepted primitives, not retroactive platform or full-slice acceptance.

Earlier correction03 return checkpoint: correction03 returned clean5083dadb7013223286f503fbeef32e02cb570818
with unchanged make check0. CDC independently read all13 deltas and reproduced
real external map/scope/conflicting-alias compilation, invalid-map no-output,
alias-summary defect and unbuilt-add/build-recovery public workflows. Four
bounded findings are mapped in cdc-verification.md and preserved04; source/index/
build lease returned to CC after04 source-cited readback at2345e356. All ten rows remain open,
including independent completion and actual Linux. No S02 execution yet.

Earlier correction02 checkpoint, preserved history: correction02 returned8bc241889a667b2ef81713251a91c9415b927ace; root
archived original at codex/archive-arc06-s01-uri-8bc24188 and repaired only the
noncontiguous trailer paragraph to317ea793ee1f41eb1b0ddada005693be7753e00e.
Both share product treee70a0251de45bf29d704ce0e3db1180068fb665c. Source was clean
at03 dispatch; CDC received02 lease then returned source/index/build to CC on
03 issue at69830be8. Native independent4-case success plus
old-cache1-case failure are partial evidence, not acceptance. Next assignment
is preserved03, now the current authorized handoff; executed correction count
is now2/5 after actual assigned intake/readback began. No acceptance follows.
Original9 rows remain and new user-originated10 is open, so current S01 total10.

Earlier b767 return/handoff, preserved history: candidate `b76773e5f0f8adf1b13ca68b7107362362904d75` was returned clean after
refinement01, with focused tests passing and full `make check` failed at the
macro file-URL scaffold boundary. It is proposed-done only. CDC received the
source/index/build lease and then dispatched correction02, acknowledged by CC;
CC now owns source/index/build for that bounded assignment. CDC owns all
canonical planning; only `artifacts/cc-execution.md` is delegated serially to CC
for intake/process evidence, plus doer-authored closing-report.md, committed by
CDC after return. Plans/ledgers/prompts/independent records remain CDC-owned.

## Explicit supported-input boundary (refinement01)

Root identified numeric loss in the initial suggested Value editor before any
source edit. CDC inspected pinned serde_json1.0.150's actual number/Value parser:
default i64/u64/f64 and feature-sensitive private-marker interpretation. Root
explicitly accepted local truthful unchanged-file refusal instead of broad new
input support/parser/feature/discovery work, then accepted the concrete method:
ordered recursive duplicate-aware node with exact i64/u64, no new serde features,
f64/decimal/exponent/negative-zero/out-of-range refusal before mutation. Ordinary
marker-like keys remain data. This limitation must be visible in help/guide and
S01-04 evidence; no claim of arbitrary-JSON preservation. A06-UAT-01 below owns
the consumer UX debt; no further slice authority is inferred.

The full required intake completed before edits. Refinement01 retains actual
reading extents but requires an updated source-cited readback of this settled
method; CC reports source still clean08. No executed implementation correction
has occurred. Root decision and discriminating native tests govern S01-04.

## Author intake coverage and readiness

### Correction03 readiness and resolved prerequisite choices

Root approved the now-proven narrow cache remedy: compare only cached owned
deno.json/deno.lock bytes with embedded metadata; missing/mismatch uses existing
owned materialization. No new cache key/hash/race redesign or remote99 import.
Owned old→normal recovery/current metadata and fresh controls precede full gate.
Actual current317ea embedded JS payload stays unchanged by the planned bridge:
static relative imports use existing materialized-root bootstrap, not new hooks
or alias markers. Existing std-bearing317ea caches already have that payload;
old astring-only caches need metadata-driven normal recovery.

Fresh-cache scaffold still selects immutable published0.5.2 via
main.rs1226–1325. Root chose current-host embedded JS fallback while preserving
toolchain-local JS route. A typed-imports-only projection would drop possible
external Deno importMap context; root rejected that compatibility reduction and
selected a small private Lykn bridge using unchanged selected user Deno config.
Deno, not a new Rust map parser, owns external maps/scopes and user lock behavior.
No native-codegen migration, generic resolver/graph framework or promised SDK.

CDC source reconnaissance: complete test compile function/main test caller,
dev_config and config read/effective overlay APIs, existing registry_fetch.lykn
native bootstrap, source mod/expander/private expandWithMacroImports2514–2550
and pass0ImportMacros380–443 contracts. Deno2.9.6 native eval help confirms only
CODE argument (no request argv); JSON goes through child-only env values. New
helpers are surface Lykn compiled by existing compile_source without macros;
driver uses static relative imports under materialized cwd. The pipeline callback
is synchronous, so resolver uses outputSync/status+JSON/error checks, not Promise.
Compiler modules bootstrap before driver chdir to consumer; resolver then inherits
that cwd and exact selected absolute config path with normal user lock semantics.

Newly triggered CDC domain reads completed fully before this design: source
01-core-idioms1–1372,03-error-handling1–958,16-testing1–613. Existing full Lykn
skill/anti-patterns/philosophy and full Rust/JS guidance remain applicable;
completed unchanged material is retained rather than ritual re-reading. Applied
rules: typed func/fn, immutable bindings/Map, contextual Error objects, no swallowed
child/JSON failures, no authored JS helper logic, native tests/Lykn fixtures.

Settled original-policy correction: permit explicit consumer directory including
`.`; reject lexical filesystem roots and existing-target canonical roots, keep
genuinely scoped explicit outside/parent dirs, retain/display user choice and
consumer-root interpretation. No general confinement or later-FS-change defense
claim. Fix chosen-alias summary fallback and sorted ambiguity choices. Complete
actual runtime denials, explicit bounded success, broken consumer build/core
matrix, README older-host wording and all original tests/gates.

New A06-S01-10 is Duncan-originated compiler compatibility verification: actual
canonical provider CLI/library emission by current JS mod.js and native Rust,
same-source/assets/output provenance and normal Rust-host invocation. It does
not create a JS extension host or let JS test-DSL compilation stand in for
provider compilation. Book claims wait for actual results. Child total rises
36→37 across the initial batch; original criteria/history are not erased.

Root's within03 provenance clarification: assert generated buildPolicy existing
and compare every selected runtime-closure module's complete JS bytes before
add/invoke and afterwards. Prove invocation did not rebuild with Rust and erase
the JS lane, and attribute assets/types/layout preparation separately. This is
the existing row10 oracle, not a separate host or general compiler parity project.

### Post-candidate bounded prerequisite (correction02)

The unchanged full gate failed in `scaffold_runway` after successful clippy/fmt
and 239 native units: generated test compilation looked for
`Application%20Support/.../packages/testing`. CC retained both full-gate attempts,
then reproduced the same error on the same generated specimen/config/path with
current and immutable accepted08 binaries; this establishes that comparison,
not a green gate or a general regression clearance. Root explicitly authorized
repairing only file-URL conversion in env bootstrap, primary/embedded macro
imports and pass0, with focused regressions and exact required dependency locks.

CDC read env1–205, deno1–210, pass0 file branch/existing ASCII test, both mirrored
macro conversion sites, compiler-owned manifests/locks and root lock population.
JavaScript/Deno entrypoint and anti-patterns were read fully (767/1166 lines,
truncated entrypoint range recovered); error rules ID01–05, runtime ID11/12/17/18,
and No-Node ID24/25 apply: use standard native conversion, contextual ordinary
errors and no new compatibility import. Rust full anti-pattern/error obligations
remain. Failed guessed guide paths and curl denied-network attempt contributed
no design evidence; corrected file paths/escalated primary-source read succeeded.

Selected API: Deno `fromFileUrl` from pinned `@std/path@1.1.4/from-file-url`,
already in root lock's package population with internal1.0.12; source+embedded
compiler configs/locks must own this dependency and remain synchronized. Native
`url2.5.9` with explicit std, no optional serde, parses file URLs then verifies
scheme and calls `to_file_path`, mapping parse/conversion errors to LyknError.
Actual downloaded Cargo metadata/source confirms default=std, Rust minimum1.63,
dependencies form_urlencoded1.2.3, idna1.1.0 (compiled_data) and percent-encoding
2.3.2; capture the actual resolved transitive/ICU footprint and permit no unrelated
updates. No existing native sound conversion was found. This sole product crate
exception and exact required Deno/Cargo metadata/locks implement root's bounded
repair; no handwritten decoder, node:url, grammar/SDK/resolver redesign or helper
language exception. Source freshness/cache redesign is not authorized.

Correction02 also completes original S01-06/07 actual runtime denial and broken
consumer-build controls candidly missing from CC's report; these are retained
criteria, not new scope. All nine rows remain open. Correction02 has now begun
actual assigned intake/native dry-run probes: active executed refinement pass1/5.
After the source-cited readback reported no remaining API/test prerequisite,
CC confirmed first source edits in the approved URL/Deno-helper/dependency sites;
native locks/tests and review remain pending. Initial refinement01 was pre-edit replacement0;
numbered files preserve history without resetting the executed budget.
No S02 sequencing amendment or Linux/close acceptance is made here.

CDC complete reads before issue (initial truncation recovered with bounded
ranges): framework SKILL1–574/posture01–03; methodology1–677 (390–445 recovered);
PM README/01–03 (03 lines280–335 recovered); prompt authoring1–524; ledger
discipline/independent verification; agent-coordination01–03; testing entrypoint/
guides01/03. Source AGENTS fully read and byte-compared with planning AGENTS;
project AGENTS1–181, plan1–659, ledger1–160, all Arc06 plans/ledgers whole.
Current mutations add authority without changing historical evidence.

Domain reads: Rust SKILL1–611/anti-patterns1–2188 (2100–2145 recovered);
complete EH-01–04/EH-12/EH-28, TD-02–06, CLI README and argument-parsing
CLI-05/06/09/10/11. Source08 Lykn SKILL1–868/full09 1–1117/philosophy whole
(320–353 recovered), CLI plugin-create/04f–j and examples README whole. New-fixture core/
DSL/error guides remain conditional before actual authoring. No structured
dataset semantic read is claimed.

Source query coverage: actual PluginCommands/dispatch/core-name handoff, all
plugin module function/type declarations and test homes; complete CommandName/
Discovery parsing/local provider parsing/runtime normalizer and serializer/
launch_lykn_project; dist workspace identity/source admission/plugin validation/
build_project; local atomic writer; selected generated/test harness inputs at08.
Truncated main/dist reads recovered. Guessed missing build.rs/example README/
template paths were corrected to actual dist/example-index/nested template paths;
no finding relies on a failed read. Queries and semantic text reads are distinct.

Contract readback: static add cannot build; legacy invocation does, so generated
policy explicitly selects existing admitted outputs. Old manual behavior stays;
older hosts reject new entry safely. Correct editing needs recursive duplicate
checking, whole-manifest planning, snapshot ownership and accurate commit-phase
errors, not textual splice. Exact derived asset/context grants and explicit bounded
extras are inspectable. Actual generated-child/separate-consumer proof and byte/
failure/denial controls distinguish a usable installer from parser-only delivery.

Prompt Source reconnaissance/Binding decisions, Concrete recipe, Applied guidance
and Test oracles discharge all six author readiness checks: actual source seams,
resolved interacting public/build/policy/editor/error choices, applied rules,
viable file-level recipe/ownership and discriminating native process/failure
oracles, coherent bounded reading/intake. Private helper names remain CC discretion.
No sketch is called compiled/tested. Native full gate/current Linux evidence stay
required, with external authority separate. This is author self-review only.

## User outcome

From an ordinary consumer, `lykn plugin add ../greeter` inspects a separate
provider, writes a valid explicit registration and reports how to invoke it.
After the author's ordinary provider build, `lykn greeter Ada` works. The user
does not hand-write the nested provider structure or calculate asset directories.
Existing v1 providers work; S03's future metadata is not a prerequisite.

## Proposed public contract

- Introduce core `plugin add SOURCE`; this slice accepts a local project path.
  A JSR source reports that route is not yet supported until S02, without edits.
- Proposed selectors: `--package PACKAGE`, `--entrypoint EXPORT`, `--as COMMAND`.
  Infer the sole eligible plugin package and sole advertised CLI export; a
  package basename supplies a valid default command when unambiguous. Never
  derive an unstable name from a checkout directory. Otherwise require the
  explicit selector with available choices. Invalid/core/alias/occupied names
  fail; no silent overwrite or automatic suffixing.
- `--dry-run` reports selections, manifest diff and capabilities without writes,
  source evaluation, build or execution. Exact wording/flag grammar is proposed
  for review at handoff; retain its behavioral obligations if naming changes.
- Resolve SOURCE from invocation cwd, discover consumer root normally, persist
  a project-root-relative path where representable, and preserve space/Unicode
  paths. Workspaces with no eligible package, multiple choices, missing files or
  self-reference get actionable diagnostics and unchanged configuration.
- Static inspection reuses dist's validated source-export/asset admission.
  Reject missing/invalid metadata; do not import CLI code or run provider hooks.
  Add may inspect unbuilt source, but explains that the author must build before
  invocation. It never disguises an unbuilt provider as runnable.
- Generate the existing lykn-project registration, summary fallback and exact
  host-managed asset/context grants. Use no-prompt and env limited to LYKN and
  LYKN_PLUGIN_CONTEXT. No net/write/run grant by default. An explicit bounded
  runtime-grant option must use existing argument validation; policy expansion
  is visible in preview and never inferred from source code.
- An identical repeated add is a byte no-op; a different provider or policy under
  an occupied name fails unchanged. Existing manual registrations continue to
  work. This slice does not add remove/prune/update or change link/unlink meaning;
  show the edited command entry so rollback remains inspectable.

## Implementation seams and edit contract

Add the native command parser in `main.rs`, with a small private onboarding
module rather than more dispatch logic in main. Reuse validated command names,
catalogue/core ownership and static local admission. Keep inspect/plan/write
separate so S02 can reuse the manifest editor without invoking current cmd_add.
Use typed selections and ordinary error propagation, not permissive JSON guesses.

Read project.json once as bytes; parse/validate expected root and plugin schema,
including duplicate keys instead of silently accepting a lossy last value.
Build a proposed complete manifest in memory. Preserve all unrelated values,
registrations and imports; retain existing indentation/order where practical,
and show any necessary formatting change. Do not reuse add.rs's first-text-match
splice without proving it selects the actual root member (nested/string decoys
and an absent imports/plugins key are controls). An identical desired state must
not rewrite bytes. No new dependencies unless justified by the actual editor.

Before writing, compare the original snapshot and reject a changed file. Write
a same-directory temporary regular file and atomically replace only the owned
manifest; handle symlinks/read-only destinations consistently with repo policy.
If final rename succeeded but parent durability sync failed, report committed
state accurately. Failure before activation leaves original bytes and existing
commands intact; don't claim OS-level race guarantees beyond the implementation.
No new tool lock or dependency pin is needed for this local provider kind.

## Verification and acceptance recipe

1. Use the actual installed/test binary to create an ordinary plugin in an
   independent temp project, build/test/dist via public wrappers, then enter a
   separately initialized consumer. Invoke only public `plugin add`, list/help
   and the new root command. Assert distinctive output, context root/cwd/native
   argv, asset access and original child exit behavior. No private JSON seeding
   for the happy path; normal `lykn new` creates the consumer.
2. Repeat from nested consumer cwd and provider path with spaces/Unicode. Test
   unbuilt-source add followed by truthful invocation failure and author build
   recovery. Retain known comma-path limitation with no wider permission grant.
3. Cover multi-package/export selectors, missing/malformed/unsupported metadata,
   invalid/core/alias/duplicate names and wrong source. A harmless provider
   top-level marker must remain absent after inspect/add/preview; do not use
   arbitrary third-party code for the nonexecution control.
4. Assert unchanged bytes on dry run, identical add and rejected edits; preserve
   unrelated config including existing plugin kinds. Exercise malformed and
   duplicate JSON keys, decoy text, missing blocks, observed concurrent edit,
   read-only/temp/rename failures with meaningful native unit/process checks.
5. Verify exact resource/env grants and deny undeclared read/env/write/net;
   preserve consumer-build independence and existing command/link behavior.
   Run focused onboarding/dispatch tests and unchanged applicable full gate.
   Record actual platform/version denominators; obtain new Linux witness before
   claiming parity, without reusing prior CI permissions.

Update `docs/guides/15-lykn-cli.md` and the maintained
local consumer example with the new command, overrides, inspectable result and
build/permission boundaries. Existing manual JSON stays supported. Independent
review must reproduce the public workflow, not just accept parser/unit tests.

## Completion and next slice

All ten current ledger criteria still require final exact supported-platform
evidence and independent disposition, close and retrospective. Under the explicit
Arc06 v0.6 amendment S02 starts from the independently locally accepted6bf3831
primitives while canonical closure remains held; unresolved correctness or
policy findings cannot be postponed into it.
