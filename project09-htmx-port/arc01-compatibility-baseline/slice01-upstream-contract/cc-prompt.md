# Upstream contract assignment draft

Status: issued on 2026-12-13 to `/root/htmx_inventory_cc` (Luna/high).
The operator authorized this slice as part of the full Compatibility Baseline arc.

Read the governing [project plan](../../project-plan.md), [arc plan](../arc-plan.md),
[slice plan](slice-plan.md), [slice ledger](ledger.md), repository AGENTS and
the repository-owned Lykn skill in the named release checkout. Confirm exact
checkout and source pins. Identify the manifest and matrix denominators before
classifying the pinned sources, docs, test definitions and distribution files.

Create only the slice's manifest, parity matrix and decision readback under
`artifacts/`. Preserve explicit links from each requirement to source, test
or future oracle, and from each applicable upstream test back to its requirement.
Use static evidence for this slice. Stop on conflicting or unresolvable upstream
identities and record what remains. A follow-up assignment would be required to
execute runtime or compiler feasibility probes.

For any authorized research tooling, use surface Lykn for helper, scripting,
orchestration, validation, evidence processing, JSON and command-construction
logic. Use native shell or CLI for direct invocation and simple filesystem
lifecycle. No Python execution is authorized. Record the discovered upstream test
recipe and its dependencies. Package installs, product source changes, publication
and remote Git mutations are outside this assignment.
