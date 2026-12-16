# Arc03 — Portable staging metadata

Status: planned; no slice open or assigned. Read [project plan](../project-plan.md),
[assessment/design](../artifacts/assessment-and-design.md), [ledger](ledger.md).
Pinned source home `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`,
`release/0.6.x` at `c12e0da7373079be16b7f06a6cf45687a486242c`.

## Capability and architecture

The documented staging boundary retains the runtime dependency mappings,
declared entrypoints and shipped files needed by a consumer outside source
ancestry. npm metadata translates dependency identities and public exports
faithfully; Deno metadata retains correct member/root import ownership and path
bases. Deliver stager/config code, end-to-end fixture tests, guides and Book
teaching in each increment.

Before S01/S02 dispatch choose the package/application contract and root/member
precedence together. Recommended direction: root imports supply workspace
defaults, member-local declarations apply at their owning base, runtime-required
mappings survive without leaking unrelated dev/macro inputs, and unresolved
or unsupported destinations fail clearly. This is a design recommendation,
not an adopted universal import-graph algorithm. Do not solve root omission
by blindly copying all root mappings into every package, or introduce an
unrequested `add --package` interface. A separate supported app recipe is a
valid contract choice only if it resolves the adopter need and is taught/tested;
silently dropping DX02 is not.

## Slice map

| Planned slice | Source and useful result | Required consumer checks | Mandatory Lykn Book delivery |
| --- | --- | --- | --- |
| `slice01-root-runtime-imports` | D-2612-DIST / DX02: `dist.rs` stage_runtime/staged_jsr_imports/write_dist_project_json and dependency metadata consume the agreed ownership model | Original root-only Turso shape and a dependency-free/local control; whole dist copied outside ancestry resolves required imports; npm metadata includes adopted root runtime deps; app/library distinction explicit | `src/part6/chapter30/5-project-structure.md`, `src/part6/chapter30/4-lykn-cli.md`, `src/part6/chapter31/5-deployment.md`: root dependency declaration through staging and real relocation, with clear package/app limits |
| `slice02-member-runtime-imports` | D-2612-PIMP / new: package imports reach ordinary staged Deno configs; bases/precedence correct for root/member, external and internal aliases | New local-helper fixture resolves and prints42 after relocation; relative-import control still42; root/member conflicts, relative targets and plugin-workspace protected controls; no native/network prerequisite for local case | `src/part3/chapter16/6-module-design.md`, `src/part6/chapter30/5-project-structure.md`: member alias ownership and a complete local dependency example that remains runnable after staging |
| `slice03-npm-dependency-identities` | D-2612-NDEP / new: `config.rs::extract_npm_deps` and `dist.rs::write_package_json` normalize bare/prefix/subpath aliases to one correct package identity/version, with explicit unsupported-specifier handling | New fixture emits astring1.9.0 exactly once, never1.9.0/; scoped/unscoped, bare/prefix and supported subpath mappings; deliberate conflicts handled honestly; compatible JSR imports do not become invented npm deps | `src/part6/chapter30/5-project-structure.md`, `src/part6/chapter30/4-lykn-cli.md`: explain one dependency with several import names, faithful staging and registry/alias differences without exposing hand-edited generated manifests |
| `slice04-public-exports-and-files` | D-2612-NEXP / new: npm main/exports/files derive from admitted source exports and actual staged outputs, sharing existing output normalization where applicable | New entry.js/./helper fixture has no fictional mod.js export; every declared default/subpath exists; nested public target included in npm file admission; real consumer/export resolution and source .lykn-to-.js/plugin protections; string/object/default-only exports covered | `src/part3/chapter16/6-module-design.md`, `src/part6/chapter30/4-lykn-cli.md`, `src/part6/chapter31/5-deployment.md`: export a non-mod entry plus subpath and consume staged package through the supported local workflow |

S01 and S02 share the effective dependency policy and must not publish competing
precedence contracts. Detail them together, then deliver bounded independent
diffs. S03 can proceed independently once its metadata input contract is fixed;
S04 can use a package without dependencies and need not wait on native setup.
All share dist/config files: serialize authorship. Arc02 supplies actual config
selection to full app composition; Arc01 supplies needed app compiler behavior.
No complete upstream-project closure is required for the minimal fixtures.

## Scope and compatibility protections

The three new findings have real local generated-output/CLI witnesses in
[the assessment](../artifacts/assessment-and-design.md). New dependency/external
platform tests must be justified by the selected staging promise, not expand
into an installer rewrite. Nested npm file admission is a required boundary
check of S04, not a fourth unproven finding. License/author defaults, all other
metadata policy and general npm modernization are outside this audit/mandate.

Protect existing `dist_live_outputs.rs`, `source_module_imports.rs`,
`plugins_package_dist.rs`, publishing cross-package/build-kind tests and descriptor
and asset integrity. Preserve handwritten JS/asset ownership and stale-output
exclusion. Package export normalization must not relax plugin containment,
collision checks, identity or consumer permission ownership.

Run focused source tests, `make check` and applicable delivery/citation/package
gates. Exercise actual generated artifacts; inspect `package.json`/`deno.json`
and every advertised output. Use supported local consumer resolution and
nonpublishing checks; no npm/Node executable is authorized or required by the
mandate. Where exact npm pack behavior cannot be exercised through the supported
Lykn boundary, record the missing gate and resolve it before claiming that
package ready; do not replace evidence with filename presence.

Every slice includes its own Book examples, command executions, expected
failures, normal formats/rendered review and independent paired source/Book
verification. No change is closed with documentation held for Arc04. Use Lykn
for authored helpers; no Python execution is permitted.

Arc composition stages one graph using root and member mappings, a correct npm
dependency pair, a non-mod entry and public subpath, relocates the whole output
and runs it without source ancestry or generated edits. Reconcile actual
artifact dependencies/exports/files against the chosen staging contract and
the Book lesson. Then rerun the original app relocation with Arc01/02 inputs
as required. Native installation and app deployment limits remain explicit.

## Version history

- 2026-12-16 v1.0: Mapped root runtime staging plus PIMP/NDEP/NEXP corrections
  into four delivery slices with shared policy, actual artifact oracles and
  paired Book updates; all acceptance remains open.
