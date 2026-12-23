# Verify local ADTs on the promoted pair

Operate in the [assigned scope](arc-plan.md) against the [ledger](ledger.md).
Use read-only release inputs at `lang/.worktrees/0.6.x` at `64b8b2e8`
and Book main `9c769baf`. No rebuild of shared products. Use ignored
`target/p11-a04-accept/cc` and `cdc` in the release checkout for
separate scratch. Write compact, reproducible receipts under
`artifacts/acceptance/cc` or `independent` here. No Git writes by
contributors. No new product or Book work during acceptance.

Luna 6 High CC verifies declaration, construction and PT-06 controls
including all 24 cases, compares the exact release to accepted evidence,
and reports actual diagnostics, coverage and exclusions. Sol 6.1 High CDC
independently checks all seven claims and probes concrete consumers,
especially alias widening, mutation, reconstruction and coverage. Preserve
failed attempts and distinguish checked/stripped native, strict Public,
browser and unexposed modes. The coordinator checks ABI, delivery and
the Book and assembles the four candidate slice outcomes. Require actual
results or a precise blocker. No weakening the prior contract.

Use Lykn exclusively for authored helper, orchestration, validator,
evidence processing and command-construction logic. No Python execution
or parity exception. No Ruby, Fennel, handwritten JS/Node, shell helpers
or other substitutes. Direct commands and simple file lifecycle only.
