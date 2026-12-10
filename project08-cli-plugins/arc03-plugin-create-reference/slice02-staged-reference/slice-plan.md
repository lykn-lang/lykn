# Arc03 S02 — staged public reference

Status: closed9/9 at08a20a1a,2026-12-10 Chicago, after correction02/5,
independent current Mac/full Ubuntu gate and final fresh composition PASS.
[Verification](cdc-verification.md), [close](closing-report.md) and
[retrospective](cdc-retrospective.md) retain all earlier identities and timing.
Approved671 v2/run48566784981 succeeded on attempt1/3;2unused, no further CI.
Initial assignment began from independently accepted S01
edc54b6d141a5989a4a95a3fe8226579a1e7224c (close planningf15380b6).
Latest completed assignment [cc-prompt-iteration02.md](cc-prompt-iteration02.md),
predecessors immutable initial/correction01, count2/5.
Same whole-Arc03 Autonomous authority and
requested models in [arc plan](../arc-plan.md). No new external action.

## Outcome and boundary

Complete P08-12/13 with two distinct bounded specimens: the ordinary canonical
generator runs through an explicit public `lykn-project` registration and creates
one child; separately the core facade creates one child which normal build/test/
dist stages and a separate consumer runs through public package registration plus
`plugin link`. No specimen generates grandchildren. Do not replace either route
with private registration/cache injection or claim new registry publication.

The actual owning APIs have been inspected at first S01 candidate2f1f4ffb:
main PluginCommands::Link, plugins::launch_lykn_project, local::link_inner_with,
dist::plugin_source_entrypoint/write_dist_project_json and existing native local
override tests. Link admits matching public plugin metadata and .js exports.
Invocation intentionally runs normal build on the selected staged project and
then executes its target/lykn/build output. Dist emits workspace members without
root imports/lock; this child's runtime uses relative imports only. This proves
this scaffold's relocatability, not dependency-bearing workspaces in general.

## Concrete implementation recipe

1. Reuse S01's real-binary owned fixture helpers where practical. Permanent
   coverage may extend plugin_create.rs rather than duplicate its copied-binary,
   fresh-cache/copy-tree/run machinery. Native Rust harness stays Rust; any
   authored fixture/helper logic is Lykn. No Python execution, including version
   queries, or unrelated probes. No native product changes are anticipated;
   source-grounded contrary evidence returns to CDC before broadening scope.
2. **Ordinary reference specimen.** Copy the actual canonical provider to an
   owned location with its original manifest/template filenames. A separate
   consumer explicitly registers a noncore command such as scaffold-tool with
   kind lykn-project, exact @lykn/plugin-create package and public ./cli export.
   Explicit read grant selects that provider's built template directory; write
   grant selects only the intended new child subtree. These are consumer-owned
   capabilities, distinct from the bundled facade's fixed grants. Top-level
   `lykn --help` and `lykn plugin list` must leave provider target and child absent
   before invocation. Provider tail help is an ordinary invocation and may build
   its selected provider; it is not this catalogue-only control. Invoke the public
   command once to create ordinary-child; assert actual generated identity,
   source-only inventory and next steps. Do not call core create for this specimen.
3. **Core-created staged-child specimen.** Actual copied binary creates
   test-plugin. Normal Lykn build, test and dist succeed using the generated
   root's real pins/config. Assert actual four named DSL cases and denominator;
   do not equate an empty selected suite with success. Inspect staged descriptor,
   .js public exports, module-relative imports and retained greeting asset.
4. Relocate the entire normal dist workspace to a separate owned staged root.
   Remove the entire original generated project, including its source, test,
   config and build directory, **before first link/invoke**. Assert original root
   absent and stage contains only actual dist bytes, no .lykn source or runtime
   original-root backpath. Do not rebuild from a retained original source fixture.
5. Create a separate ordinary consumer root/nested invocation directory. Root
   imports bind the exact explicitly unpublished jsr:@your-scope/test-plugin@0.1.0
   placeholder. Public command test-plugin uses kind package, that dependency,
   entrypoint ./cli. Do not prepare or fabricate its lock. Normal `plugin link`
   selects matching STAGED_ROOT and stores its canonical path in ignored local
   state. Supply explicit replacement runtime arguments: scoped read of the
   staged root's ensuing target/lykn/build/test-plugin/templates and environment
   LYKN,LYKN_PLUGIN_CONTEXT. Relative grants resolve from consumer root; invoke
   from nested cwd to exercise that boundary. Link itself must not build/evaluate.
6. Actual invocation prints `test-plugin: Hello, Ada!`, with distinct default,
   empty and Unicode inputs. Inspect parses binding JSON: packageName
   @your-scope/test-plugin, exact args [inspect,"","two words","λ","--frozen=false"],
   and exactly five context fields/version1, command test-plugin, canonical
   consumer root, original nested cwd and actual copied executable. Literal tail
   flags remain provider arguments. Assert unknown command2, help0 and library
   import silence as applicable without adding test-only provider features.
7. **Separate negative controls.** Relink with an explicit replacement containing
   only the context environment grant; asset-backed greeting must fail for lack
   of read permission and emit no greeting. Restore correct replacement. Remove
   the declared asset in the staged package itself, not merely its built copy:
   invocation normally rebuilds and can restore built copies. Require selected-
   local diagnostic/path and no greeting, not generic nonzero which an accidental
   remote fallback could also produce. Restore the captured original asset bytes
   and prove normal recovery. No stale original source or registry fallback.
8. Unlink removes only local selection. Consumer root imports/registration bytes
   remain unchanged; no prepared tool lock/cache fiction appears. Invoking the
   unprepared unpublished pin fails honestly with its owning not-prepared error,
   without claiming registry availability. Top-level help/plugin list before/after
   selection remain metadata-only, with no generation/build/provider effects.
   Provider tail help0 in step6 still uses ordinary invocation. Ordinary non-Git
   roots are supported; do not impose Git merely to run this walkthrough.
9. Add a maintained separate consumer under examples/plugins/create-consumer,
   plus a focused walkthrough pointing to the single canonical provider inside
   the CLI crate. Public docs must distinguish ordinary generator registration,
   core-created greeting child, source placeholders, actual staged .js selection,
   normal rebuild inside staged root, explicit grants, ignored local state and
   honest unlink/unprepared outcome. Use owned ignored target paths for sample
   outputs; no committed fabricated lock/overlay/build or duplicated generator.
   Guide15 and examples index link the walkthrough. Retain runtime Deno and known
   comma-resource/destination limits; no compiler-network-free test promise.
   Explicit minor wording carryover from S01 candidateedc54b6d: guide15's opening
   still calls the generated output a bundled executable-plugin reference, while
   its heading/body correctly describe a source-only greeting starter. Correct
   that opening. The generated README says inspect reads LYKN and context;
   actual CLI reads only LYKN_PLUGIN_CONTEXT (LYKN remains a host-supplied value).
   Correct that distinction in the template README. These are recorded guidance
   precision findings, not new behavior defects or an assertion that current
   wording is already exact; arc guidance row remains open through S02.

## Verification, ownership and gate

All nine rows in [ledger](ledger.md) remain open. The issued initial prompt names
the accepted S01 SHA, explicit source allowlist and required domain application;
CC receives exclusive source/index at explicit dispatch. CDC owns planning until any serial evidence
return. Five correction passes apply independently to this slice. Source remains
on the same dedicated arc branch; release6884/Arc02/Arc01 refs are preserved.

Focused real process tests plus unchanged canonical `NO_COLOR=1 make check` on
the committed candidate are required. Capture original output on first invocation,
use the normal narrow network route for known pinned compiler/test prerequisites,
and do not duplicate docs/full gate for exports. Record actual populations,
warnings/failures/exclusions, clean tracked tree and package inclusion as affected.
CDC reproduces substantive evidence and conducts independent review. Fresh
approved CDC-model composition review must consume actual final Mac/Linux receipts
and the same product, not only a conditional pre-Linux verdict.

Actual Linux remains held for a concrete immutable-product, workflow-only proposal
and new Operator approval. No push, remote job, publication/version, source
propagation, Arc04 or project closure is authorized. Slice close/report/CDC
verification/retrospective and arc-level composition/closure are required; do not
claim the whole project complete when this reference arc closes.

## Assignment history

Initial packet issued planning24288443 from accepted S01edc. CC returned clean
fc0c0f05 with focused7/7 and canonical gate0. CDC independently reproduced7/7
but did not accept missing public guidance/state-oracle details. Four preceding
fixture/oracle self-check failures retain initial timing and original filenames;
none was a formal CDC correction.

Completed correction01/5 repairs public ordinary registration/discoverability,
original-versus-selected-stage/unlink/development wording, and canonical linked
state plus stale-built-asset controls. Source baselinefc0; exact allowed paths
and gates in the issued iteration packet. Returned cleanc4; CDC independently
reproduced focused7, full Mac gate0 and literal README configuration. Seven rows
done,07/09open. CDC owns source/planning for local Linux workflow preparation.
No native
product defect or architecture change is asserted; no remote authority follows.

Fresh assembly followup: actual09-ID18 MUST-AVOID/07-ID13 MUST prohibits the
nine independent sequential reads. Correction02 authorizes cli.lykn in addition
to native test file: one awaited Promise:all read barrier before any rendering/
acquisition, dependent writes serial, deterministic missing-template/no-destination
control. This repairs a missed applied rule, not an unread09 claim or waived floor.
S01-01/09 and S02-01/07/09 are open until applicable correction/review; old receipts
remain at executed identities. New validation will use a unique v2 ref;78fe stays
unpublished historical preparation, no budget authorized/used.

Correction02 returned08; CDC independently reproduced8/full Mac gate and fresh02
confirms mandatory source finding resolved and exact671 v2 ready. Reopened S01
and S02 conformance rows reclose; actual Linux/final records remain. ID14 late
read, default-sandbox failure and tool-only format output remain explicit. No
counter reset or retroactive claim; root owns approval/remote transport next.
