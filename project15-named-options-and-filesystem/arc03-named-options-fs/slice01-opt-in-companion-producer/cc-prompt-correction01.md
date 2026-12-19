# Companion producer correction01 (prepared)

Initial exact candidate `6dc9b1f1f004ee56877bb9ac706f113aca2b7799`
and tree `aa08cf2b5a7a98771c755d6da47dfdd890d24ade`. The
[independent review](cdc-verification.md) accepted CP-02 and held
CP-01, CP-03 and CP-04; the reviewer released the producer lease.
The green canonical gate and original proofs remain recorded. Luna 6 High CC,
Sol 6.1 High independent CDC; root owns Git and planning. Read
initial prompt, retained CC report and final CDC review/packet.
No changes to compiler/default workspace or generated dist output.

Consolidate the following real findings:

- Explicit selected input workspace manifest path. Current producer
  hard-requires source-root/project.json and rejects every unselected
  lib sibling, so it cannot directly consume authoritative source in
  lang/lib alongside existing packages. Use a separate explicit,
  regular safe manifest within the canonical root with a closed
  list of admitted ./lib/<name> members. Validate selected package
  roots and their files; ignore unrelated siblings like ordinary
  workspace selection. Avoid a duplicate source adapter/workspace.
  Demonstrate actual repository-shaped root/fixture with unrelated
  lib members and root project imports, explicit opt-in manifest,
  no default workspace effect. S02/S03 will add the selected
  actual helper/fs paths. Keep generated workspace and output under
  target.
- Read selected manifest bytes and compute SHA-256 from the same
  bytes consumed for inventory; retain that exact snapshot and
  receipt, not a late re-read of original project.json. Independent
  watcher changed the source manifest between compilation and receipt
  and mislabelled a successful candidate. Replay this witness with
  exact original snapshot and report hash.
- Check admitted package metadata name and output short name against
  declared directory identity before invoking tools (or consistently
  use resolved package identities); a differently named package
  currently fails later at bundle output lookup. Validate the actual
  fixed supported macro entry: canonical single surface-macros
  directive referring to macros.js, no unadmitted alternative or
  missing companion. Malformed missing.js currently stages current
  but both actual consumers fail. Use the existing deliberately
  narrow entry template contract or a real existing parser, without
  inventing a general import/source scanner. Test malformed entry
  gets no current; accepted staged consumers actually run.
- Current ordinary dist manifest fixes the package licence to
  Apache-2.0; the repository's root LICENSE is Apache-2.0. Scope
  this producer explicitly to that existing package contract
  (acknowledged in the opt-in manifest) and preserve supplied source
  notice payloads. Do not design new generic license metadata or
  silently mislabel other declared licences. Keep legal comments
  in esbuild. Preserve the root/project and macro's supplied license
  and actual bundled helper notices as admitted per-macro LICENSE
  payload in the distinct dist-input workspace (derive used helper
  package roots from bundler metafile, avoid duplicate content).
  Existing dist copies root LICENSE over individual ones, so
  deliberately ensure final admitted macro LICENSE retains aggregated
  notice and is listed in actual package.json files; do not patch
  final dist. Verify two distinct helper/macro notice witnesses and
  relocated package contents. No new dependencies or legal policy
  beyond the existing source/package licence and explicit provenance.

Maintain current invalidation/fresh-run receipts, source path and
symlink admission, both compiler relocated output and meaningful
helper-only change/source removal and negative tool/build/bundle/dist
controls. Document one cooperating producer per output location; no
new general concurrency/locking feature. Do not lose captured
historical attempts. New canonical check must start only after
candidate files are frozen. Independent exact source review and
eventual main source composition remain mandatory.
