# Independent CDC verification — producer S01

Date: 2026-12-19 UTC. Reviewer: independent CDC, assigned Sol 6.1 High.

## Exact checkpoint and disposition

Reviewed source commit `6dc9b1f1f004ee56877bb9ac706f113aca2b7799`, tree
`aa08cf2b5a7a98771c755d6da47dfdd890d24ade`, in
`lang/.worktrees/named-options-fs-producer`. HEAD/tree and clean tracked
status were checked before and after the independent runs. All 13 entries
in `artifacts/source-sha256.txt` match. `git diff --check HEAD^ HEAD`
passes. No source or Git mutation was made by this review.

Overall: **HOLD**. The independent canonical gate is green; it does not
cover the additional producer readiness and provenance failures below.
CP-02 accepts the demonstrated mechanism only, and does not authorize
composition or close Arc03.

| Row | Disposition | Evidence and outstanding scope |
| --- | --- | --- |
| CP-01 | HOLD | Fresh pinned build/bundle/dist and actual relocated native/public consumers pass. A malformed companion entry nevertheless publishes `current`; bundled-helper notices are missing from each shipped macro package. Correct F1/F3 before acceptance. |
| CP-02 | ACCEPT, bounded | Two independently authored macro packages use one real ordinary Lykn helper; repeat is stable, helper-only edit changes both outputs/results, and removed source leaves no stale package. This does not accept the notice/provenance contracts or later named-options/fs implementation. |
| CP-03 | HOLD | Existing 9 failure controls and helper/compiler/bundler/dist boundaries pass. F1 publishes a package which both loaders reject. F2 records the wrong manifest identity. Add the bounded Apache-only input contract, closure notices and explicit single-writer scope. |
| CP-04 | HOLD | Independent full `make check` passes; opt-in remains outside default build/tool requirements. Actual repository-root source composition is unsupported and metadata/directory name mapping is implicit. Apply F4/F5 and update the exact supported command and failure contract. |

## Independent positive replay

Compiler: `/private/tmp/p15-arc01-book-bin/lykn`, `lykn 0.6.0`, accepted
Arc01 source `ee3ee6e42f984605b121e0e45bed2694ef76b463`, SHA-256
`761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b`.

Native esbuild:
`lang/.worktrees/native-esbuild-controls/target/lykn/tools/esbuild-0.25.5/bin/esbuild`,
version `0.25.5`, source provenance supplied as
`ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`, SHA-256
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`.
Both executable hashes were independently checked. Host platform is
`darwin/aarch64` in Deno spelling. The producer verifies binary bytes,
version and platform; source-commit provenance remains supplied by the
operator, rather than attested by the binary.

From the exact candidate root, the pinned compiler's ordinary `build`
exited 0. The documented explicit opt-in harness was then replayed with
the compiler and native tool paths/digests above. Independent successful
workspace:

`target/companion producer tests/f57e3205-76f9-4ca5-bfbe-b46a7b9e070a`.

The harness passed 4/4 production/freshness runs, 6/6 native/public
relocated compile-and-run pairs (12 individual successful compile/runtime
operations), and 9/9 intentional producer failure controls. Initial and
repeat consumers print `41 42`; the helper-only edit prints `42 41`.
Only the two macro packages are copied to each relocated consumer.
Emitted application JS has no import, macroEnv or helper-package name.
Both bundles change after the helper edit; removal excludes second-probe.
Compilation, missing bundle edge, missing dist export, traversal, source
symlink, colliding generated JS, missing tool and both wrong-digest
controls leave no current delivery.

Independent full canonical command:

```sh
CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check
```

It exited 0 at the exact clean candidate. Rust unit/integration/doctest
targets, clippy, formatting, syntax/lint, dependency and cited-path gates
pass. The Lykn suite reports **1809 passed across 117 steps, 0 failed**;
documentation reports **491 passed, 0 failed**. The canonical command has
no new esbuild installation/invocation prerequisite. Compiler source and
default workspace configuration are unchanged by this candidate.

## Independently reproduced findings and corrective oracles

### F1 — active delivery can contain an unusable macro entry

In a disposable source copy, change only first-probe/mod.lykn to
`(surface-macros "missing.js")`. Producer exits **0** and publishes
`current`. Native consumer compilation exits **1** with
`surface-macros: file not found: missing.js`; public expansion throws the
same diagnostic. This is an actual CP-01/03 readiness failure, rather
than a hypothetical source-shape concern. The current code validates
metadata and the existence of mod.lykn/macros.js, but not their declared
relationship.

The fixed layout can explicitly admit only a single canonical entry
whose trimmed contents are `(surface-macros "macros.js")`. Document that
restriction and reject deviations before readiness. This is a bounded
template check, not a general source scan or a new compiler parsing API.
Using an already available real reader would also be sound if it does
not introduce a new runtime/build dependency. Keep the actual native and
public relocated callback consumers as the positive semantic gate.

Oracle: wrong companion name, absent declaration, extra entry form and
unsupported entry shape reject with no current delivery; the documented
canonical template still stages and both actual consumers pass. Do not
merely check that the string `macroEnv` occurs in output.

### F2 — receipt hashes a different manifest from the one consumed

An independently authored Lykn filesystem-watcher control changes the
original project.json immediately after the compile snapshot's manifest
is created. Only one producer runs. It exits **0**, delivering the three
original packages, while its receipt's projectSha256 equals the later
empty-workspace manifest:

- Original consumed manifest: `57584e8e703f300e9be2c64db441e904e7b7d55a6d7517ee484943dc9c5d3aa1`.
- Later empty manifest and recorded receipt: `79eb6349b3638aaebd03b21d7418c81756b21bc870a0db50b300badc00c5f851`.

The receipt re-reads root/project.json after build/dist. Capture the exact
original manifest bytes, parsed selection and SHA at the initial read,
and transport those facts through snapshots/receipt. Retain the supplied
manifest's canonical path separately from generated workspace manifests.

Oracle: mutate the authoritative manifest after snapshot creation. Either
reject the changed-input attempt explicitly or deliver the stable initial
snapshot with the initial manifest hash; never report the later bytes as
the consumed manifest. Existing source-file snapshot hashes remain useful.

### F3 — bundled helper notice is absent from delivered macro packages

A fresh Apache control supplies the actual repository LICENSE plus
distinct package/helper copyright sentinels. Producer exits **0**. Each
macro package retains its own LICENSE and admits it in npm `files`, but
the helper's sentinel is absent from both macro LICENSEs and bundles.
Relocating only the macro packages therefore loses the notice belonging
to code bundled into them. `--legal-comments=none` also unconditionally
removes esbuild-recognized legal comments. Lykn source comments cannot be
assumed to survive compilation, so changing that flag alone is incomplete.

The repository LICENSE and existing generated npm metadata are
**Apache-2.0**, not ISC. A prior discriminating ISC sentinel fixture showed
the same loss and that input `license: "ISC"` is rejected by exact-key
validation; it is not evidence that ISC is supported or recommended.
Root has specified a bounded **Apache-2.0-only** producer contract for the
correction. No generic license metadata/compiler redesign is required.

Require/document the explicit supported Apache input declaration and
regular root/package notice sources; reject unsupported declarations.
Do not infer source licensing merely from supplied binary provenance or
from a search for a word in license text. Preserve supplied root/package
material and the LICENSE material of helpers actually included in each
bundle's esbuild dependency graph. Assemble each macro's aggregate
LICENSE in the distinct dist-input workspace, before ordinary dist.
Retain legal comments inline or at EOF in macros.js; a separate loose
LEGAL/NOTICE file is insufficient unless admitted in the shipped manifest.
The existing admitted LICENSE path is the smallest supported notice lane.
Never patch completed dist metadata/payload to make this appear correct.

Oracle: same Apache control, both macro LICENSEs contain their own/root
material and the shared helper sentinel; output package.json admits the
actual LICENSE and macros.js; both relocated consumers still work.
Unrelated unbundled helper notices need not be copied into every package.
Reject an explicitly unsupported license before current. This is an
engineering notice-retention contract, not a determination of legal
ownership or completeness of supplied license text.

### F4 — actual root source selection requires a supported command

The actual candidate root is rejected with `Expected workspace and empty
imports in project.json`. A closed fixture plus an unrelated lib sibling
is rejected with `Undeclared or unsafe pkg: unselected`. The source
convention intentionally imposes these restrictions, but it supplies no
direct route from the authoritative root packages planned for S02.
The CC report explicitly defers an input-copy adapter to S02; that is an
unimplemented composition dependency, not current producer acceptance.

Root's admitted correction is the smaller direct solution: accept an
explicit closed producer input-manifest path, inventory only its declared
`./lib/<name>` source roots, and ignore unselected ordinary siblings.
Strictly validate all selected roots/files and confine them to the source
root. Copy those authoritative roots directly into the already existing
fresh compile/dist-input workspaces. Keep normal root project.json and
default builds unchanged; avoid a second source-copy adapter.

Oracle: root-like workspace with nonempty normal imports, unrelated
packages and a separate producer manifest succeeds without authored or
generated source edits; selected traversal, symlink and collision controls
still reject. Change/remove a selected helper/member and prove fresh
delivery; change an unrelated sibling and prove it is not inventoried.
The manifest path/bytes/digest must satisfy F2. This is the bounded
producer correction; actual named-options/fs schema and behavior remain
S02/later work and are not accepted here.

### F5 — source directory name and metadata package identity diverge

Changing only first-probe's metadata name to `@lykn/different-name` passes
inventory, then fails late looking for
`compile/target/lykn/build/first-probe/macros.js`. Ordinary build/dist uses
the metadata short name; the producer assumes the selected directory
name. This fails closed, but leaves an implicit and misleading input
contract. The smallest correction validates a safe unique metadata short
name equal to its selected directory name, using the actual scoped-name
convention; alternatively use an explicit consistent mapping throughout.

Oracle: supported scoped names pass; mismatch, duplicate short names and
unsafe/empty names reject during inventory, before compiler invocation and
with no current. Do not broaden arbitrary directory/package aliasing.

### Concurrency and scope

No concurrent-writer claim is accepted. Distinct random run directories
do not serialize removal/publication of the shared current path. It is
reasonable to specify a single cooperating producer per source/output
location, including snapshot/publication time, rather than add broad
locking in this slice. Document that assumption alongside the exact
failure guarantee. F2 happens with a single producer and must still be
fixed. Source edits after a stable snapshot must not mislabel its receipt.

## Evidence, limitations and preserved history

Compact independent raw packet:
[artifacts/cdc-independent-6dc9b1f1.tar.gz](artifacts/cdc-independent-6dc9b1f1.tar.gz),
SHA-256 `d52c2305a0bea4fd794a115f73e4d3b8c12cdd541e949a219c24c9cedd240b9c`.
It contains the successful harness workspace/command receipts and owned
scratch `p15-producer-cdc-6dc9b1f1` with authored Lykn probes, source
copies, outputs, per-run producer receipts, findings JSON and gate logs.

Important packet files:

- `make-check.log`: `998aaaf57cb06f18bdabbfbd09ac45403eae9638c70c86adcac750ce03cd1913`.
- `harness-local.log`: `36daab1c4bcf21ba0df53f30e98016c4a3b1aee216a69efddc1e6b654022532a`.
- `probe-results.json`: `15be1efb640ce466e218239934c4cff5eefda04371406571cfcf372a57356a0b`.
- `manifest-race-results.json`: `153c5d18eb2b2477d0ed45942c1c13109815fbc7dbc7dac41e199a0a79f1f904`.
- `apache/probe-results.json`: `33b43b6cf0bdf6ca0fd68a790c60db3f7c68228cbe522d341b13518778133b5b`.

Independent initial harness sandbox run failed during native macro
subprocess access (`Operation not permitted`); successful local-access
retry is separate. My first probe driver used reserved binding `package`
and was rejected before running. The corrected scratch driver and error
log are retained. The first provenance attempt copied an existing ignored
fixture target and hit `AlreadyExists`; its retry encountered a copied
historical run without a receipt. The decisive final provenance control
uses a new source-only copy (project.json plus lib), and its result records
the successful deliberate mutation. Historical copied target runs are
not counted as independent production runs. Earlier CC failed harness,
wrong-cwd helper check, partial/full canonical and successful archive
receipts remain untouched. The CC complete canonical log's declared
`34c1defb...` digest was independently matched.

No network acquisition, new dependency, Python, handwritten JS companion
or source repair was used. No public/native await candidate was accessed
or built. General external compile-time module resolution, arbitrary
package source layouts, third-party licensing metadata and concurrent
writers are outside this bounded acceptance; do not infer them from the
fixture results.

**Lease released:** source/build/runtime review lease returned to root
after recording this disposition. A corrected immutable checkpoint needs
independent review of F1–F5, affected negative controls, actual staged
native/public consumers and source/documentation gates. Composition with
accepted Arc02 await work remains mandatory before downstream activation.
