# Arc02 S01 execution notes

Status: CC candidate returned for independent CDC review; all nine ledger rows
remain open. This is an attested execution record, not slice acceptance.

## Intake and correction readback

Read the issued initial assignment, S01 plan and ledger, current publisher
contract section, repository source/skills and the preserved guide extents
listed in the initial packet. The implementation uses typed optional plugin
metadata, validates exports/assets against live authored inputs, stages a
static descriptor and compiled payload, and derives JSR mappings from the
committed root `project.json` plus actual workspace package identity/public
exports. It preserves legacy per-package npm metadata without treating it as
source/runtime import authority. No compiler API, dependency, remote write or
publication flow was added.

CDC issued correction iteration01/5 after identifying its own initial contract
error: the initial “package entries win” rule contradicted the repository's
existing workspace-owned import policy. Read the correction and required source
sections, updated the ignored intake/readback at
`target/lykn/arc02-s01/intake.md`, then resumed only the affected import-map
wiring. Root `project.json` imports are the sole authoring/runtime source;
package `deno.json` imports remain legacy npm metadata. Controls cover root vs
package conflict, project-local poison, package-only unresolved aliases, and
preservation of the existing npm metadata behavior. This correction origin is
CDC's, not a CC implementation defect.

## Candidate and scope

Source branch `codex/cli-plugins-packages`, baseline
`dacb3a7968c367995a6ed15f0cfff75694019cb8`.

- `eba21f654ebf20e468fe8864b1fc4faa743363f1` — implementation candidate, 16
  allowlisted source/example/documentation paths.
- `3586d7ae89dc00a24d23dcb4622601775940c992` — narrow Clippy repair in
  `crates/lykn-cli/src/dist.rs`.

Both commit messages have real LF line endings and contiguous trailers:
`Co-authored-by: Codex <noreply@openai.com>` and
`Co-authored-by: Billo AI <ai-engineering@billo.systems>`. Candidate HEAD is
`3586d7ae89dc00a24d23dcb4622601775940c992`; the working tree was clean at
handoff. `release/0.6.x` remains `82f1b65b92529979afd6c624183912ca31453927`.

## Focused and canonical checks

Focused commands, on the final source behavior (the only subsequent change
before the canonical run was the Clippy-only refactor):

- `cargo test --locked --offline -p lykn-cli --lib`: exit 0, 102 passed, 0
  failed.
- `cargo test --locked --offline -p lykn-cli --test plugins_package_dist`:
  exit 0, 6 passed, 0 failed. The new cases cover descriptor/export/asset
  validation, stale-output exclusion, source build/run/dist, root import
  ownership and a non-`@lykn` workspace identity with named public key.
- `make check`: initial captured run failed at Clippy (exit 2, `make lint`
  Error 101): `clippy::let_and_return` in `valid_semver` at `dist.rs:189` and
  `clippy::type_complexity` in the `validate_plugin` return type at
  `dist.rs:303`. The narrow repair simplified the return expression and named
  the payload type; see `target/lykn/arc02-s01/make-check.log` and repair commit
  `3586d7ae`.
- `make check` after the repair: exit 0. Captured at
  `target/lykn/arc02-s01/make-check-repair01.log`. Rust test binaries passed
  (including lib 102, main 207, and `plugins_package_dist` 6); JS/Lykn reported
  1,578 passed across 67 steps; documentation reported 482 passed. Final lines
  state “All checks passed (build + lint + test)”. No warning/error lines were
  observed in this successful run.
- `make check-cited-paths` at committed HEAD: exit 0; 64 documents and 601
  historical citations accepted.

Validation used the narrow network-enabled route needed for the assigned real
JSR dry-run and the repository's pinned dependency checks. No gate was skipped
or weakened. No Linux/Windows witness or registry publication was attempted;
those populations/actions are outside this local S01 execution.

## Actual controls and review limits

The integration harness exercises a copied provider through actual Lykn build,
source run, dist, staged execution and a clean-Git `lykn publish --jsr
--dry-run`; it checks the static descriptor, asset bytes, root-owned import
maps, package-only unresolved alias, package conflict and local-overlay poison.
It also checks an ordinary non-plugin workspace helper on the selected graph.
The canonical documented example is root-import-only and does not author the
hostile legacy npm conflict; the conflict is injected in the test fixture.

CDC's post-return read-only review reports an unresolved S01-02 compatibility
gap: after the copied example changes `.lykn` export targets to `.js` staging
templates while retaining `mod.lykn`/`cli.lykn`, actual `lykn build` exits 1
with missing `./mod.js`. This is recorded as a review finding, not a positive
build witness or a CC-reproduced exact transcript. No repair is authorized
without a numbered correction. The example's `.js`-template compatibility
control therefore remains open.

CDC's subsequent independent review also reports an S01-04/05 staged-behavior
mismatch in inherited `rewrite_imports`: an unrelated literal string changes
from `marker from 'sentinel/nothing.js'` in the actual source run to
`marker from '@lykn/sentinel/nothing.js'` in staged execution. This violates
source/staged byte/behavior preservation even though it is not an import edge.
CDC plans to prescribe original-alias JSR maps and preservation of plugin
workspace JavaScript bytes in iteration02; no source change is made here.
CDC also reports a real bare-alias witness: root alias
`tool-library: ./target/lykn/build/plugin-fixture/mod.js` source-runs with exit
0 and `Hello, Ada`, and dist exits 0, but staged execution exits 1 because
`tool-library` is absent from the staged import map. This is the same mapper
defect, not a separate scope item. For the earlier binary coverage gap, CDC independently copied a
declared binary asset and verified byte identity in build/dist using `cmp` and
`SHA256`; this supplements the CC text-asset observation and does not add
permanent test machinery.
CDC additionally reports candidate-range `git diff --check` finds trailing
whitespace in `greeting.txt`. The planning diff check is clean; this source
hygiene item is left for the numbered correction rather than edited ad hoc.

Other attempted fixture-only failures preserved from execution included a
malformed Deno `npm:` prefix in an injected poison fixture and an attempted
self-reference for an external JSR dependency; the fixture was corrected to a
valid hostile package target and an independent `@std/assert` dependency.
An unsupported `deno check --no-prompt` option was removed. A dirty-Git direct
Deno publish attempt warned about unsupported JavaScript entrypoints and was
rejected for dirty state; the assigned wrapper dry-run then succeeded in its
owned clean-Git fixture. These observations are not counted as product
acceptance evidence. No exact full output transcript for these exploratory
fixture attempts is claimed.

## Nine-row attestation for CDC

These are CC dispositions only; each row remains open pending independent
reproduction, especially in light of the `.js` template finding.

| Row | CC disposition and evidence pointer |
| --- | --- |
| S01-01 | Attested: typed metadata/descriptor and invalid-state controls in `plugins_package_dist.rs`; lib 102 + focused integration 6. |
| S01-02 | Open: live `.lykn` targets and stale-output controls exist; `.js` staging-template form is contradicted by CDC's missing `./mod.js` observation. |
| S01-03 | Attested: the text asset is staged and read module-relatively under scoped grants; path/symlink negatives are in focused integration. CDC independently verified a declared binary asset byte-identical in build/dist using `cmp` and `SHA256`. |
| S01-04 | Open pending correction/review: root-owned mapping, workspace identity, conflict/local poison, package-only unresolved alias and npm regression are covered; CDC's bare-alias staged miss and unrelated-literal rewrite show map/payload mismatch despite a separate public-key JSR dry-run passing. |
| S01-05 | Open pending review: staged payload is inspected/executed, but CDC reports an unrelated literal changes between source and staged behavior. |
| S01-06 | Open: source example and guide were updated, but independent follow-through is blocked by the `.js`-template build finding. |
| S01-07 | Attested: invalid metadata/export/asset, symlink escape and stale-output controls are in the six-test focused integration suite. |
| S01-08 | Attested: focused suites, repaired canonical gate and committed-HEAD citations passed; initial canonical Clippy failure preserved above. |
| S01-09 | Attested: required initial/correction readback, scoped commits/trailers, source IDs, logs and this return record; CDC reproduction and acceptance remain pending. |

## Handoff

Source/index ownership is returned to CDC at
`3586d7ae89dc00a24d23dcb4622601775940c992`. Planning evidence commit will be
recorded in the closing report. No S02 work or external action was performed.

## Correction02 execution return — 2026-12-09

Correction02/5 used the preserved
`cc-prompt-iteration02.md`; correction01 and all earlier evidence remain above.
The scoped source candidate is `1f2a84f3ad79afbd329124da1f3ba4ed50a3b1f1`
on `codex/cli-plugins-packages`. The correction commit changes only
`crates/lykn-cli/src/dist.rs`,
`crates/lykn-cli/tests/plugins_package_dist.rs`, and the owned
`examples/plugins/package-provider/packages/plugin-fixture/templates/greeting.txt`.
The real-LF commit has contiguous verified Codex and Billo coauthor trailers.
Candidate-range `git diff --check` from the Arc02 baseline exits 0; the
previous `greeting.txt` trailing whitespace is fixed.

The focused library suite passed 102/102; the package-dist integration suite
passed 7/7; targeted root two-member publisher dry-run passed 1/1; and
`cargo clippy --locked --offline -p lykn-cli --all-targets -- -D warnings`
exited 0. The first correction02 package-dist run was 6 passed / 1 failed
(exit 101): the missing `.lykn` target expected `missing export target`, but
`symlink_metadata` emitted `cannot inspect export target: No such file or
directory (os error 2)` for `./packages/plugin-fixture/cli.lykn`. The
diagnostic was repaired and the suite rerun green. The two panic-preserved
owned fixture roots are `target/lykn/package-plugin-tests/package plugin
JYOgvf` and `target/lykn/package-plugin-tests/package plugin 27Jxjm`.

Correction02 restores the declared `.js` template path from one live matching
`.lykn`/`.lyk` input, rejects missing/stale and ambiguous source cases, maps
root-owned original prefix and bare-file aliases to public JSR keys, and
preserves plugin-workspace compiled JS bytes (including an unrelated literal).
The real two-member root `lykn publish --jsr --dry-run` passed with the
ordinary helper's `.js` template backed by live `.lykn` and confirmed both
workspace members. These are CC observations, not CDC acceptance.

The first captured canonical `NO_COLOR=1 make check` on the committed
candidate exited 0; original log:
`target/lykn/arc02-s01/make-check-iteration02.log`. It reports 102 library,
207 main, and 7 package-dist tests among the passing Rust suites; JS/Lykn
1,578 passed / 67 steps / 0 failed; docs generated 482 blocks (15 skipped);
all remaining checks ended with `All checks passed (build + lint + test)`.
No `warning:` or compile-error line was observed in the successful run.
Committed-HEAD `make check-cited-paths` independently exited 0 at 64
documents / 601 citations. Population remains bounded to this local host and
the repository's selected checks: this is not Linux/Ubuntu, registry
consumption, or publication evidence. Prior CDC review recorded 15
nonselected documentation blocks across 9 files without Lykn blocks; the
gate's 482 generated blocks do not imply those exclusions were executed.

After source/index handback, CDC independently confirmed the correction02
template, literal-byte, bare-alias, and whitespace controls at this candidate.
CDC also found a remaining valid-export-key case: when `.` and `./mod.js`
both designate the same live `mod.lykn`, both source-run and dist succeed but
staged run exits 1 because the mapper treats the two public keys as ambiguous.
This is preserved as a new review finding for a numbered correction; no
source repair is made here. All nine rows remain open for CDC review.

Correction02 CC row dispositions (the ledger remains open until CDC accepts):

| Row | CC disposition | Current evidence / limitation |
| --- | --- | --- |
| S01-01 | Attested | Descriptor and metadata positive/negative controls; focused suite 7/7. |
| S01-02 | Attested for corrected candidate | Live `.js` template backing and stale/ambiguous-source negatives pass; CDC review remains pending. |
| S01-03 | Attested | Text/module-relative and path controls; CDC separately verified binary build/dist identity. |
| S01-04 | Open | Prefix/bare alias and two-member publisher controls pass, but CDC found duplicate valid public keys to one source fail staged mapping. |
| S01-05 | Open | Byte-preserved plugin workspace and unrelated literal controls pass; duplicate-key staged execution remains under review. |
| S01-06 | Attested for local recipe | Corrected `.js` templates are backed by live Lykn sources; root two-member publish dry-run passes. Independent follow-through remains CDC's decision. |
| S01-07 | Attested | Invalid/ambiguous metadata, export, asset, stale-source and path negatives in focused suite. |
| S01-08 | Attested | Focused, Clippy, captured canonical gate, and committed-HEAD citations all exited 0 with counts above. |
| S01-09 | Attested return | Required correction readback, scoped source/planning evidence, real-LF trailers, findings and ownership handback recorded; CDC acceptance pending. |
