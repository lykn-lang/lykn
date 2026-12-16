# Independent static verification

Luna/high reviewer `/root/htmx_baseline_review` independently verified the
source tree identities, case declarations and downstream application hash pins and reviewed
the static catalog and version-aware crosswalk. The implementation inventory
was authored by `/root/htmx_inventory_cc` (Luna/high); the coordinator authored
the separate downstream application patch crosswalk.

- HC-01: The official core commit and release files are pinned. The SSE
  package and shipped browser script are verified by bytes. Matching official
  repository source and tests are separately pinned, with the registry
  gitHead caveat preserved.
- HC-02: All 863 indexed core declarations and all 28 SSE declarations match
  their source lines. Fifty core files and one SSE file resolve through the
  reverse map. The source catalog covers public exports and types, configuration,
  attributes, headers and events, including catalogued dynamic cases.
- HC-03: Real consumer call sites, source configuration, version deltas and
  future acceptance oracles are traceable to the frozen inputs.
- HC-04: The readback and Slice02 plan retain the actual package, browser and
  toolchain questions with explicit owners.

These are static observations. The execution denominator for the upstream
corpus remains unrun in this slice. The exact reviewed file identities are
in the [inventory checksums](artifacts/inventory.sha256).
