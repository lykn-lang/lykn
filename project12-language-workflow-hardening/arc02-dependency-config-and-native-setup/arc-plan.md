# Arc02 — Dependency configuration and native setup

Status: active, S01 detailed for read-first assignment; version1.1. Governing [project plan](../project-plan.md),
[assessment/design](../artifacts/assessment-and-design.md), [ledger](ledger.md).
Inspect source in `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`,
`release/0.6.x` currentc1b83f6447b218b747432f16ab1e0fb44c5e91d0; the
earlier roadmapc12 baseline is historical. Book input8fa1a55dc674a17c0eeb6069ce3cb2b8faed0199.

## Current authority and execution

The project's Active Arc02 authority records Duncan's2026-12-17 full two-slice
Autonomous instruction. CDC OpenAI gpt-6.1-sol high, CC gpt-6-luna high/fork-none;
fresh selected CDC independently reviews composed arc closure. No substitution.
Task source/book homes are /private/tmp/lykn-p12-a02-source and
/private/tmp/lykn-p12-a02-book, codex/p12-a02-source/book. CC exclusively owns
implementation/index/outputs only after the read-first checkpoint and release;
CDC owns planning/review/sync, serializing builds against stable yielded trees.
Both source and Book are required in each slice. Five refinements per slice.

Every close refreshes lang main/release0.6/planning and Bookmain, preserves
recovery and foreign histories before necessary explicit rebase/reverification,
FF-only integrates and normally pushes release0.6/Bookmain, checks exact-SHA
CI and public Pages/latest EPUB, then planning synchronization/push/readback.
No force/merge/tag/language registry release, unrelated push or automatic later-
release propagation. Stop before Arc03. Root is read-only transport. Current
planning is already synchronized; protect ongoing foreign untracked/staged work.

Full required intake and source-cited readback precede dependent edits, followed
by CDC's committed pre-edit checkpoint and automatic internal release. Every
attempt's concrete commands name new isolated output/render paths. Earlier
outputs remain preserved; Arc01's historical exception grants no future waiver.

## Capability

Adding a dependency uses the configuration of the Lykn project being edited;
native dependency guidance then explains the resolved setup and minimum explicit
runtime permissions. Deliver CLI/config changes where justified, reproducible
setup instructions, source guides and paired Book lessons. This arc does not
introduce a new lock format, general installer/doctor service, automatic lifecycle
script policy, package selector or broad permission grants.

## Slice map

| Planned slice | Useful source/guidance delivery | Acceptance through the actual command | Mandatory Lykn Book update |
| --- | --- | --- | --- |
| `slice01-owning-project-resolution` | D-2612-ADCF / DX01: `crates/lykn-cli/src/add.rs` cache boundary and `main.rs` cmd_add pass explicit owning config/path; reconcile resolved cwd/lock/config bases | Negative intake control with explicit conflicting parent config succeeds using project's auto mode; clean/no-symlink case remains successful; nested invocation, relative paths/spaces, failed resolution and unchanged unrelated config/permission policy checked; failed-add mutation is reported honestly | `src/part6/chapter30/4-lykn-cli.md`, `src/part6/chapter30/5-project-structure.md`: add dependency in a real root/member layout, explain owning config and failure/lock state without teaching a mandatory deno.json symlink workaround |
| `slice02-native-setup-guidance` | D-2612-NAPI / DX07: supported recipe plus minimum scoped CLI diagnostic improvement if needed in actual `run` error/config boundary; retain Turso0.8.4 successful workflow as input | Identify effective config, actual native module path/platform and the three environment names shown by the loader; demonstrate denied-FFI failure and corrected explicitly scoped grants through lykn; distinguish missing binary, permissions and import-map resolution; never inject grants/install steps | `src/part6/chapter28/1-why-deno.md`, `src/part6/chapter30/4-lykn-cli.md`, `src/part8/chapter37/8-production.md`: concrete native npm example and scoped setup/failure explanation; clearly distinguish registry resolution, native binaries and permissions |

S01 is useful on its own and can proceed without Arc01. S02 consumes the exact
accepted S01 config behavior and the successful source recipe in Mycelium
Project07 `spikes/01-turso-persistence/app/README.md`; it does not need that
whole project to close. Reconfirm those paths/configs on their owning revisions.
The intake is a demonstrated config mismatch plus a native onboarding gap,
not a native-runtime defect or demonstrated installer requirement.

## Design and checks

Thread the found project configuration through the preparation subprocess rather
than rediscovering it in Deno. Establish the applicable overlay/lock behavior from
existing config APIs and lifecycle plans before choosing flags; do not import
all runtime grants or change cache preparation into code execution. Preserve
the currently disclosed write-before-resolution behavior unless a separately
approved transactional contract changes it. This audit does not call that
disclosed behavior a new defect.

S01 source-grounded refinement: main.rs1140–1208 finds absolute nearest owning
project.json before latest lookup, then upserts before cache validation. add.rs
also invokes Deno eval for latest and best-effort kind metadata; all three
preparation routes must receive that same committed config and root cwd, using
native Path/OsStr arguments. Do not apply dev-only overlays to registry add or
force nodeModulesDir/lock settings. Preserve Deno-delegated root/default/custom/
disabled lock behavior and report generated cache/node_modules/lock state.
No-version metadata failure remains before manifest upsert; fixed-pin cache
failure remains after the existing disclosed write. Kind fetch failure stays
best-effort Runtime. No new transactional or range policy is adopted.

Baseline at freshc1b: formatted conflicting parent/manual control exits1,
clean/no-symlink Turso0.8.4 control exits0 with retained warm cache; exact pairs
are written in both. A no-version astring control beneath invalid ambient Deno
config exits1 before manifest write. Explicit-config Deno info prototype exits0
and prepares owner-root node_modules/deno.lock, establishing the intended boundary.
Compact valid JSON also exposes an independent pre-existing imports text-splice
corruption; preserve and receive it under P08 add reconciliation, without
weakening unrelated-file/settings preservation or claiming universal add repair.

S02 must decide the smallest useful surface before its open set: verified
guidance may solve the gap; any new command or structured native inspection
needs explicit design approval and sizing. Keep the actual FFI denial visible,
do not infer the cause from older path/version labels. Infrastructure/network
failure stays an unrun dependency, not a compatibility conclusion.

Extend existing add/config unit and actual CLI tests, retaining positive and
negative config controls. Run the source repository's `make check` and affected
CLI delivery/citation gates after changes. Tests must inspect exact subprocess
config/cwd and actual dependency state, not only mock argument strings.
Native validation names the tested OS/architecture/cache mode; no cross-platform
or cold-cache claim without those runs. Maintenance #5 and dependency-lifecycle
Arc01 retain broader cache/lock reconciliation; this project reports back its
bounded result rather than closing those obligations by implication.

Each slice delivers and independently reviews the named Book passages with its
source change: executable fences, real config/native commands, expected failure
checks, normal Book formats and rendered context. All project Book/authority
rules apply. Authored helpers use Lykn; no Python execution is permitted.

Arc composition runs add from the conflicting-parent case, uses that resulting
config for the supported native workflow, demonstrates the scoped denial and
success, then gives Arc03/04 an exact reproducible recipe/revision handoff.

## Version history

- 2026-12-17 v1.1: Activated both slices with explicit selected models, paired
  task baselines, read-first checkpoint/output preservation and full remote
  delivery cadence. Detailed S01 includes latest/info/kind owning context from
  actual callers, native arguments and unchanged partial-failure/overlay/lock
  policy. Baseline red/clean controls reproduced; incidental compact-splice
  residual retains a concrete separate P08 receiving owner.

- 2026-12-16 v1.0: Mapped explicit-config delivery and native setup guidance,
  with scoped decisions and paired Book acceptance; no new doctor adopted.
