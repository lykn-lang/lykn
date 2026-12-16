# Arc02 — Dependency configuration and native setup

Status: planned; no slice open or assigned. Governing [project plan](../project-plan.md),
[assessment/design](../artifacts/assessment-and-design.md), [ledger](ledger.md).
Inspect source in `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`,
`release/0.6.x` at `c12e0da7373079be16b7f06a6cf45687a486242c`; re-pin at dispatch.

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

- 2026-12-16 v1.0: Mapped explicit-config delivery and native setup guidance,
  with scoped decisions and paired Book acceptance; no new doctor adopted.
