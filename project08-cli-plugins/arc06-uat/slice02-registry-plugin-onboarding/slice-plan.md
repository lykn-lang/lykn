# Arc06 S02 — registry plugin onboarding

Status: planned, unassigned; 2026-12-12. [Arc](../arc-plan.md), [ledger](ledger.md).
Requires independently locally accepted S01 primitives and refreshed exact source
baseline under [Arc06's bounded sequencing amendment](../artifacts/initial-batch-sequencing.md).
The local gate is met at6bf3831; canonical child/platform closure remains held.
Prepare an assignment only after its manifest editor/selection contract has
that independent local acceptance; no correctness/policy finding carries over.
Artifacts: actual registry/process/gate and failure/retry receipts in this
slice's `artifacts/` when produced; shipped guidance stays in source.

## User outcome and public contract

`lykn plugin add jsr:@lykn/plugin-fixture@0.1.0 --as fixture-tool` in a fresh
ordinary consumer selects its advertised CLI export, adds/reuses the normal exact
root import, prepares the verified tool graph and activates the command. Then
`lykn fixture-tool Ada` runs the actual public package. The alias demonstrates
an override; single eligible v1 export otherwise uses S01's default naming.

This is the same JSR dependency identity used by libraries, plus an explicit
plugin registration, consumer runtime policy and tool lock/cache. It is not a
new registry/package-manager dependency class. `lykn add` alone continues to
leave the command catalogue unchanged. No `latest`, ranges, npm parity or global
installation is promised in this slice; an exact pin is mandatory.

Reuse S01 `--as`, `--entrypoint` and `--dry-run`; clarify any local-only package
selector. Introduce `--offline` using existing preparation semantics: only
matching verified locally available material can succeed. Dry run explains any
registry reads and dependency/grant edits, but writes no cache/lock/manifest.
Do not silently acquire capabilities or run package source during metadata
inspection/preparation. Final add output reports pin, alias/export, files
changed and next invocation. Diagnostics distinguish resolution, preparation
and activation failures and any retained inactive state.

## Dependency and preparation design

Reuse existing exact JSR parsing and verified registry/package-store machinery,
not shell invocations of cmd_add or a second downloader. Current cmd_add mutates
imports before caching and replaces existing alias values; it is unsuitable as
the transaction. Keep the ordinary pin as root imports data, not a shadow dep.

Use the canonical package identity as the default import key; reuse an identical
exact pin. If the required key already selects another version/source, fail
unchanged and explain the conflict. Multiple existing aliases or selected CLI
exports require deterministic explicit selection, not first-match guessing.
Never silently retarget ordinary application imports. Preserve all unrelated
imports, registered commands, prepared packages and local override state.

Plan all edits from validated manifest/lock snapshots. Preferred ordering:

1. Resolve metadata, select export and calculate proposed dependency,
   registration and minimal runtime grants entirely before activation.
2. Prepare/verify the desired package generation using refactored current
   package machinery against an in-memory desired catalogue. No fake consumer
   root, handwritten lock/cache injection or evaluation of the CLI.
3. Preserve and verify existing tool-lock entries; publish the prepared state
   with current inventory/checksum/lock protections. Revalidate manifest and
   lock snapshots at their respective commit boundaries.
4. Atomically activate the combined import and registration manifest last.
   Report success only when its desired state is committed and usable.

Review the exact ordering against package.rs's current snapshot checks before
implementation. A failed final activation can leave an inactive generation or
tool-lock record; report precisely what remains and allow safe retry, while
existing active commands stay usable. A crash can separate these file commits:
do not advertise a multi-file atomic transaction. Do not delete shared state to
simulate rollback, or rewrite an already-successful manifest as if no commit
occurred. An interrupted retry must converge to the same pin/command safely.

Repeated add preserves identical manifest/lock bytes when verified preparation
is already complete. If an existing registered command has missing prepared
state, an explicit repeat may restore preparation without rewriting unrelated
configuration; diagnostics must distinguish this recovery from a pure no-op.
Root-owned generated asset grants refer to the selected verified generation,
not an invented literal path users must copy. Preserve frozen invocation,
independent consumer/product builds, and existing link/unlink semantics.

## Actual witnesses and regression matrix

- **Public registry proof:** fresh normal consumer and fresh DENO_DIR/tool state;
  public `plugin add` of existing `@lykn/plugin-fixture@0.1.0`; inspect ordinary
  import, registration and tool lock; invoke with Ada, assert its distinctive
  output/assets/context. No sibling provider, fake registry, seeded lock or
  private cache qualifies as this proof. Existing immutable publication needs
  no new publish; network policy blockage is a blocked witness, not a pass.
- **Cached/offline:** verify second identical add and frozen offline invocation;
  offline install/recovery with sufficient actual verified material, and
  unavailable/mismatched/modified material refusal. Record precisely which
  prepared/cache states were present; do not imply a warm cache is cold proof.
- **Failure/retry:** invalid pin, library-only/non-plugin metadata, ambiguous
  exports, occupied command, conflicting ordinary import, fetch/verification/
  preparation failure, observed snapshot change and final-write failure.
  Assert config bytes, existing command usability and honest retained state.
- **Integrity/policy:** asset tamper, denied undeclared env/read/write/net,
  poisoned consumer runtime config, and metadata/prepare nonexecution marker.
  Preserve existing native argv/context/numeric child exits including status17.
- **Development compatibility:** install then public link to a separately built
  local provider, invoke, unlink and demonstrate restoration of the exact pin
  without rebuilding the consumer. Ordinary `lykn add` must not register commands.
- Run focused transaction/package/process tests and unchanged full gate;
  obtain current supported-platform witnesses with independently reviewed
  evidence. Hosted jobs require fresh scope/authorization at dispatch.

Update the public source guide and package-consumer example to show one-command
installation, exact pin semantics, permissions, offline/retry and overrides.
Keep advanced hand registration as reference; don't remove its coverage.

## Completion

Independent review must execute actual public-registry add and error recovery,
not just reconcile Arc02's older proof. Under Arc06 v0.6, S03 consumes an
equivalently independently locally accepted installer with no unresolved
correctness/policy finding; S04 uses its final actual syntax. All nine canonical
criteria, final actual Linux/affected review, close/retrospective and failed
attempts/limits remain required and held until those final gates pass.
