# CC iteration01 — restore workspace-owned dependency authority

Execute this refinement as the CURRENT S01 assignment alongside all unaffected
initial implementation. Predecessor: `cc-prompt.md`, preserved at planning
dffed9a9. Same source/task/model/ownership/allowlist/gates/return contract:
codex/cli-plugins-packages in `.worktrees/0.6.x`, baseline accepted dacb;
CC gpt-6-luna/high, independent CDC gpt-6.1-sol/high. All S01-01–09 remain
open; only S01-04/related guidance/oracles need this author correction. This is
iteration01/5 assigned during initial work, before any candidate return; record
actual execution without resetting the cap. No separate research assignment.

## Origin and binding resolution

Root source review identified CDC's error: source docs/philosophy.md, Decided
design questions6, says dependency authoring is project.json workspace-owned,
not per-package deno.json. Arc01 retained that ownership. Initial 'package
entries win' wording in CDC contract/recipe was wrong. This is not a CC mistake
or an Operator-approved philosophy change. Root explicitly directed restoration
of the existing policy; no new permission question is required.

For source-run and staged JSR resolution, use ONLY committed raw provider
project.json imports plus actual workspace identity/export derivation. A
package's deno.json imports cannot override root entries or fill missing root
runtime aliases. Generated staged deno imports are compiler-owned derived
output, not a second source-authoring location. No project.local overlay in
dist. Keep existing PackageConfig.imports/npm dependency extraction behavior
for legacy npm compatibility metadata only; do not broaden npm plugin parity.

This supersedes ONLY conflicting precedence instructions in the initial prompt
and shared publisher section. Other metadata/assets/exports/live inventory/
error/identity/source-path/gate/ownership requirements remain unchanged. Work
held on that wiring may resume once this correction is loaded/read back.

## Required reading and readback before affected edits

Required-full: this iteration, current sibling slice-plan and ledger.
Required-section: current shared package-contract publisher section, especially
the corrected workspace authority paragraphs; actual source philosophy Decided
design questions6 in full and necessary principle2/source-only definitions;
config raw/effective readers, dist stage_runtime/build_dist/import metadata
construction, compile_source_inner root-config reading and the actual run
config route. Retain complete unchanged prior guide/intake reads where available;
recover missing/truncated content, not a new broad-history reread. Initial
prompt remains governing for unaffected scope and must be available in context.

Update existing ignored intake/readback: identify original author error, exact
root authority, legacy preservation boundary, affected source symbols and the
local/staged contrary-behavior oracles. Before execution expose any real source
contradiction, not a menu of precedence choices. After coherent intake continue
implementation; no preflight-only stop or renewed permission gate.

## Concrete implementation and tests

1. Ensure JSR generated-map/identity conversion receives raw ProjectConfig
   imports and workspace table only. Do not merge pkg_config.imports into it.
   Preserve npm legacy extraction separately and existing @lykn/macro behavior.
   Public docs/new example put authored runtime dependencies at root project.json.
2. Test a root runtime alias resolving a real useful dependency and conflicting
   package imports pointing at a different/wrong target. Both actual local
   source-run and staged execution/JSR dry-run must follow the root, with the
   same distinctive useful result. Inspect generated JSR mapping too. Wrong
   package precedence must fail this control; metadata presence alone is weak.
3. Add project.local poison and verify it never reaches staged runtime graph.
   A per-package-only runtime alias must stay unresolved as locally and fail
   real JSR validation; don't silently promote it to make a dry-run pass.
   Validate it at the actual resolution phase; do not add implicit registry
   fetching to static dist merely to invent an earlier error.
4. Preserve existing npm dependency metadata regression showing old package-
   imports extraction still works. This is compatibility-only and must not be
   presented as an authoring recommendation or npm plugin export/assets support.

Use existing planned tests/fixture paths; no new dependency/source path scope
or product/compiler API is introduced. Continue meaningful focused/lib/new
process and canonical make check/citations per initial packet. Preserve every
failure/warning/unrun population and original first log; no duplicate fullgate
solely for exports. Existing normal permissions and no dirty/force/noverify/
skip flags remain. No Python execution; authored helper logic only Lykn,
native Rust product/integration harness allowed, no handwritten JS/Node/shell
helper logic. No HOME repurposing, generated tracking, external creation/
publication/push/CI/merge/release or later slice.

Return identifies this exact iteration and all nine row dispositions, source
diff/commit/log counts, correction evidence and any retained earlier checks.
CC evidence is attested; independent CDC reproduction decides acceptance.
Use static LF commit messages/explicit paths/contiguous Codex+Billo trailers
and serial planning handoff as the initial prompt requires. Keep the origin in
normal execution notes/closing report for the eventual CDC retrospective.
