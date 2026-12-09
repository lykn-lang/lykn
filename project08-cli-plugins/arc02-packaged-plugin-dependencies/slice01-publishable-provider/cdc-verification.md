# S01 CDC verification

## Current verdict — returned for correction02

2026-12-09, independent CDC `/root/cdc_arc01`, requested gpt-6.1-sol/high.
Reviewed candidate `3586d7ae89dc00a24d23dcb4622601775940c992` on
codex/cli-plugins-packages, from implementation eba21f65 and narrow Clippy
repair3586d7ae. CC's return is planning6a5731e3/f1ee7a9b. All nine rows
remain open; this is a failed candidate review, not slice acceptance.

Read the actual config/dist/product diff, full new process harness, all new
provider source/config/license/README and changed public guidance, current
publisher contract, plan, ledger, issued iteration01 and CC close/evidence.
Relevant source APIs and native compiler/runtime guide routes were loaded
before the owned Lykn controls. No product repair was made by CDC.

### F1 — `.js` staging templates reject live Lykn inputs

`dist.rs::package_exports` requires the literal declared target to exist in
the source package. In an owned copy of the tracked example, change only
exports from `./mod.lykn`/`./cli.lykn` to `./mod.js`/`./cli.js`, leaving both
live Lykn files. Actual `target/debug/lykn build` exits1:

> error: invalid plugin package @lykn/plugin-fixture at ./packages/plugin-fixture/mod.js: missing export target: No such file or directory (os error 2)

This contradicts the explicit retained `.js` staging-template contract and
S01-02. Accept a live matching .lykn/.lyk input for a .js output template;
never accept merely an old generated build file. Retain real authored JS.

### F2 — inherited text rewriting changes literals and loses bare aliases

The plugin-workspace route still calls the legacy global string rewriter.
In an owned example, add root workspace alias
`sentinel/: ./packages/plugin-fixture/` and append a Lykn console string.
Actual source run0 prints `marker from 'sentinel/nothing.js'`; dist0 and
staged run0 print `marker from '@lykn/sentinel/nothing.js'`. The literal is
not an import. This contradicts S01's explicit literal preservation oracle.

A separate owned copy replaces the CLI's helper import with bare
`tool-library` and adds raw root mapping
`tool-library: ./target/lykn/build/plugin-fixture/mod.js`. Source run0 prints
Hello,Ada; dist0; staged run1 reports `tool-library` not a dependency and not
in the import map. `staged_jsr_imports` only recognizes directory targets and
otherwise emits private @lykn keys even for aliases the legacy rewriter does
not rewrite. This is the same graph-mapping defect, S01-04/05.

Preserve compiled JS bytes in plugin workspaces and derive JSR imports for
the original aliases/exact public targets. Deno's real publication boundary
normalizes these aliases; no new JavaScript parser is needed. Preserve the
legacy no-plugin route and deferred npm parity boundary.

### F3 — candidate-range whitespace

`git diff --check dacb3a79 HEAD` exits2 for the trailing space in the new
greeting.txt. A clean working-tree diff alone did not check committed authored
content. Remove that unused trailing space; the CLI already trims the prefix.

### Independently supported observations and limits

CDC source/index reads confirm clean task3586d7ae and unchanged release82.
Controls used the actual source debug executable, SHA256
`0e2a926b917f91e0f41c7904c359d70023953648b63f4769a41777515c93b5a7`,
never PATH's old Lykn. Owned roots are ignored
`target/lykn/arc02-cdc-s01/{js-template,literal-control,bare-alias-control}`.
Native CLI/data edits only; all authored programs are Lykn, no JS helper.

In the literal-control root CDC also declared a copied binary asset (the
existing /bin/ls bytes, never executed as a fixture program). Actual build0/
dist0 and both native cmp checks0 establish byte identity. Source/build/dist
SHA256 each is `3be943172b502b245545fbfd57706c210fabb9ee058829c5bf00c3f67c8fb474`.
This supplements CC's text/module-relative asset controls without a new
validator. Reassess applicability if correction changes asset copying.

Primary CC repair01 log independently inspected: CLIlib102/main207,
package-dist6, macro14, Arc01 executable4/lifecycle5/project8, permissions16,
scaffold1 and langlib1217, all selected native counts0failed/ignored/filtered;
JS1578/67steps; docs482 with15nonselected blocks and nine files without Lykn
blocks; final All checks passed. Cited paths64/601. These are independently
read primary receipts, not a CDC gate replay. No gate replay on this known
defective candidate was needed. First Clippy failure and fixture-method
failures remain in CC notes; successful canonical log has no warning lines.

DD53's unchanged optional external guard is per-run: current macOS target
render.lykn exists, the successful original log has its passed compile wrapper
and no absence marker. Historical Arc01 Ubuntu lacked that external body;
do not copy that observation into this local run or claim full Mycelium
integration. Arc02 registry/Linux witnesses are still pending.

Intake receipts remain CC attestation; actual source/test review found missed
adjacent positives despite a complete readback. Current source revisions,
scope/trailers and nine-row return are coherent. All rows remain open until
corrected independent review, bubble-up and retrospective finish. No S02
implementation, publication or external action is authorized by this verdict.
