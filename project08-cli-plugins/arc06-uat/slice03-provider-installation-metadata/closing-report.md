# S03 CC closing report

## CDC final disposition — 2026-12-14

**Accepted9/9 at source7d/book2f.** [Final verification](cdc-verification.md#final-technical-closure)
and [ledger](ledger.md) reconcile original schema/provider/generator/consent
criteria, separately accepted S05 repairs and exact-product Ubuntu49233551524
with current affected30. Current Mac/book/render success outputs retain the
missing author scalar qualification. [Retrospective supplement](cdc-retrospective.md#final-closure-supplement)
records final learning. Paused C02 stays superseded history, publicv1 remains
distinct from local/stagedv2, and root owns local FF/delivery. Rolling/human
acceptance stays open. Original proposed/held records below are preserved.

## Proposed implementation result

S03 implementation is committed as `593a0a1d9cf2348ba095ae755403e3ccf6089926` (tree `1ffb8921ab4fad08028d4f729468c52e0b13bdd6`) on `codex/cli-plugin-onboarding`. The named-file commit contains 15 files. The raw commit message was inspected; the Codex and Billo AI coauthor trailers are adjacent. The source worktree is clean at handoff.

The change adds strict v2 provider command and capability metadata, shared local and registry selection/consent, v2 dist descriptor emission, a v2 generated child package template, and public documentation. It preserves v1 metadata and the v1 public fixture. Registry add and local add share one typed installation plan. Missing consent refuses before persistent activation; declared summaries remain static under aliases; exact capability grants are distinct from runtime arguments and automatic asset grants.

## Candidate-specific evidence

- Focused source, selection, descriptor, dist, generator boundary, custom-name, public invocation, permission-denial/grant, and staged registry-fixture tests passed. The latest affected integration populations passed: `plugins_add` 13, `plugin_create` 10, `plugins_package_dist` 9, `plugins_package` 1. Clippy with `-D warnings`, direct Lykn check/lint, and `git diff --check` passed.
- Direct provider compiler witness: `cargo test -p lykn-cli --test plugin_create public_js_compiler_emission_is_invoked_by_the_same_rust_plugin_host -- --exact --nocapture` passed 1/1. The test attributes native build output (compiled `cli.js`/`mod.js` plus staged greeting asset) separately from the public JS compiler API adapter (compiled modules; adapter explicitly copies metadata and asset). It snapshots complete runtime `cli.js` and `mod.js` bytes before public add and checks them after add and invocations for both provider variants, with generated `buildPolicy: "existing"`.
- Actual current-host public v1 compatibility passed against immutable `jsr:@lykn/plugin-fixture@0.1.0`; its command invoked successfully and printed `Hello, Ada!`. Native staged `FixtureRegistry` v2 activation passed as a separate proof and is not represented as public registry/public CLI evidence.
- Frozen historical 0.6 host rejected generated v2 metadata with an ordinary unknown `commands` field error; current candidate built the same fixture successfully. This is a labeled old-host incompatibility control, not a gate or publication claim.
- Post-commit `cargo package -p lykn-cli --list` passed and included the changed bundled generator Lykn source and v2 child metadata template.
- The first ordinary `make check` stopped at cleanup because the environment denied removal of `bin/lykn`; after recording that substrate failure, the unchanged gate ran with approved native build permission and passed: build, lint, Rust tests, full Lykn/Deno suite and documentation tests (`482 passed; 0 failed`).

## Handoff and open authority

This is CC's proposed completion and evidence handoff, not CDC acceptance. CDC independent review/disposition, required Linux witness, multi-slice integration/closure and human UAT remain open. No remote publication or merge was performed. S03 correction count remains 0/5. The exact execution ledger, source/tool identities, failures and commands are in [artifacts/cc-execution.md](artifacts/cc-execution.md).

CDC qualification2026-12-13: initial593 is independently HELD for four bounded
findings in [review](artifacts/cdc-593a-review.md). Full/package/frontend commands
above are CC tool-transcript attestation: no retained raw/count extraction,
no inferred aggregate totals or independent full-gate pass. Execution record
was moved unchanged from its incorrectly authored slice-root location; this
does not establish original path compliance. Original proposed-done history
remains, correction01 supplies current captured evidence when executed.

## Correction01 candidate evidence update

The earlier proposed result above describes initial candidate `593a0a1d`, which CDC held. Correction01 repaired the four findings and produced candidate `dc121515e1ee748ab0ffbc1b6da7dd982ffd2d18` (tree `81254a23340be1dc9a00edee412b7dbd60c4c57e`); its actual commit body was inspected and the two coauthor trailers are adjacent. The source checkout is clean.

Correction01's retained raw evidence and checksums are indexed in [the correction01 evidence index](artifacts/c01-evidence-index.md). The post-commit package inventory lists 101 paths. The first ordinary unchanged `make check` attempt stopped at cleanup with exit 2 on host permission denials; the unchanged command then passed at the committed candidate with approved native build access. It reports full Lykn 1,578/67 steps, Deno 482, documentation 482, and all Rust test summary rows green. Affected integration populations are `plugins_add` 15, `plugin_create` 11, `plugins_package` 1, and `plugins_package_dist` 9. Initial593 did not retain raw gate logs/counts; those remain earlier CC attestation only and are not reconstructed from this run.

This remains CC proposed completion pending CDC independent disposition. The required Linux witness, multi-slice integration/closure, and human UAT remain open; no Linux success, remote publication, or merge is claimed. Correction accounting: S03 correction01 executed 1/5; S01 used 3/5 and S02 used 2/5 separately.

Evidence-only precision addendum (2026-12-13): `artifacts/c01-evidence-index.md` now maps final full-gate, package, frontend, targeted and public-v1 receipts to argv, cwd, source stage, recorded environment, exit, and populations, labeling transcript-only or unavailable details. The 1,578/67-step main Lykn/JS suite is distinct from one documentation runner with 482 passes; the earlier “Deno suite 482” wording double-counted the same docs population and is superseded. The public-v1 cold prestate was tool-observed but not saved among the 55 raw files; this remains attestation and was not reconstructed or rerun. No source checkout, Git index, build output, raw receipt, or correction count changed; only delegated evidence markdown was appended.
