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

---

## Correction01 final independent disposition — 2026-12-19 UTC

The original review above remains unchanged historical evidence. This
appendix supersedes its HOLD only for the corrected producer checkpoint.

Reviewed **`3bd322475ab881060020eeb11b3913c3fe7ec284`**, tree
**`d4cbd80f7f0fc469072ce08ccff82b32c8c5d4da`**, in the dedicated producer
worktree. All **20** entries of the combined correction source inventory
match; its SHA-256 matches
`c4c453ba9d182d75b43546ca98d3a615015b22840013f2ed956f1e846c3d1bb2`.
The correction changes 11 paths. HEAD/tree, clean tracked state and
`git diff --check HEAD^ HEAD` were verified before/after independent gates.
No source or Git mutation was made by this reviewer.

**ACCEPT CP-01–04 for the documented bounded producer at this checkpoint.**
F1–F5 are resolved as specified. This does not close Arc03 or accept the
future actual named-options/fs libraries. Composition with the accepted
native/public await source remains a distinct mandatory gate before
downstream activation. This checkpoint was exercised with the accepted
immutable Arc01 compiler, not a mutable await-task executable.

| Row | Corrected disposition | Independent evidence |
| --- | --- | --- |
| CP-01 | ACCEPT, bounded | Real selected snapshot → build → pinned standalone esbuild → ordinary dist; canonical entry rejects malformed declarations; actual relocated native/public consumers and admitted notice payload pass. |
| CP-02 | ACCEPT, bounded | Original two-author shared-helper mechanism/freshness retained; separate used-only-by-second and unused selected helper prove precise notice closure without introducing application runtime imports. |
| CP-03 | ACCEPT, bounded | Original and expanded 23 rejection controls remove stale current; exact captured-input race proof; malformed UTF-8 notices reject; Apache-only acknowledgement and single cooperating producer scope are explicit. |
| CP-04 | ACCEPT, bounded | Direct selected root manifest works with ordinary workspace/imports untouched and unrelated siblings ignored; metadata identity/template contract documented; named format/check and exact full canonical gate pass. |

### F1–F5 correction verification

**F1: entry readiness.** Inventory now admits only the documented single
`(surface-macros "macros.js")` entry template, apart from surrounding
whitespace, together with the fixed macro metadata and authored
macros.lykn. Wrong companion, absent directive, extra form and unsupported
entry spelling reject with no current. The original malformed missing.js
case can no longer publish a ready package. Actual native/public callback
consumers remain the positive semantic proof; no claim is made that an
arbitrary author's callback behavior can be inferred from registration text.

**F2: exact input identity.** Inventory captures manifest, root LICENSE
and selected package file bytes once, validates the captured metadata/entry,
and writes both fresh workspaces from those captured bytes. The receipt's
manifest hash comes from the same bytes retained as input-manifest.json.
The package source hashes refer to the actual fresh compile snapshot.
Receipt package facts omit the in-memory byte Maps and retain readable
identity/path/file facts. Tool binary digests/version/platform are verified;
tool source commits remain explicitly supplied provenance.

The independent filesystem-watcher control changes the authoritative
manifest to an empty selection, changes root LICENSE, corrupts the helper
source and points the macro entry at missing.js **after compile snapshot
creation**. Producer still correctly delivers the captured valid inputs.
`changed: true`, saved canonical entry and exact receipt hashes are retained:

- Captured manifest and receipt: `a5f13fa2362bb7159eacf19eca8658defc956ab7b4adf0d6a92baadd6dced7ee`.
- Captured root LICENSE and receipt: `1785d37bf4bf571b303bc1ee39288c7aac7acf4c1a09e4a759ee932efb5db160`.

The delivered notice contains the initial material, never the late marker.
Both macro packages from this race are then copied without helpers to an
independent consumer and execute `41 42` through both compilers. This is
stronger than merely seeing an unchanged receipt field after a run.

**F3: notice and actual payload closure.** Input manifest explicitly
acknowledges the existing **Apache-2.0-only** dist package contract. Root
LICENSE must be regular/nonempty; supplied member LICENSEs must be regular,
nonempty UTF-8. Unsupported licence acknowledgement and missing/symlinked
root material reject. The declaration is an author acknowledgement, not
automated legal ownership/content validation.

The bundler uses `--legal-comments=eof`. Metafile input paths must belong
to the fresh selected package build, and output imports must be empty.
Each macro's notice owners come from packages with actual output
contribution, plus its own package; root and supplied package notice text
is deduplicated by content. Aggregate LICENSE is generated **inside the
distinct dist-input package before ordinary dist**. That workspace has no
root LICENSE that could overwrite these aggregates. Source inspection of
ordinary dist confirms its root-file copy semantics; no final payload or
manifest is patched. Actual generated npm `files` admits LICENSE and
macros.js, and metadata licence remains Apache-2.0.

Independent closure fixture adds one helper used only by second-probe and
one selected but unused helper. The first bundle's owner set is
`first-probe, options-probe`; the second is
`second-probe, options-probe, other-probe`. Both final macro LICENSEs retain
root/own/shared helper material; only the second contains the additional
helper sentinel, and neither contains the unused helper sentinel. These
actual packages relocate and run without any helper package. The EOF flag
is independently checked in source/actual command receipts; this does not
claim that the current Lykn compiler preserves source comments that it
already discards before esbuild.

Separate malformed UTF-8 root and helper notice controls both reject and
leave no current. No generic third-party metadata or ISC support is implied.

**F4: direct authoritative selection.** A safe distinct root-level manifest
basename selects only declared `./lib/<name>` roots. Selected members/files
retain strict regular-file and fixed-layout validation; ordinary
project.json and unselected sibling contents do not participate. No second
copying adapter or root compiler configuration change is required. The
harness edits an unselected sibling to invalid Source and production still
succeeds with identical bundles.

An additional independent run copies the **actual compiler root
project.json** unchanged into the owned source root with selected fixture
packages and produces successfully through the explicit companion manifest.
Both ordinary manifests hash to
`6c87aae5329749ae2011dff30a0952f4766575b898e14ca56c406fc0ae2ad3fb`.
This proves selection coexists with the real ordinary workspace/import map;
it does not pretend that future lib/fs or lib/named-options already exists
or has been independently accepted.

**F5: package identity.** The narrow source contract now explicitly
requires metadata `@lykn/<directory-name>`, with safe unique selected
directory identities. Mismatch, duplicate metadata name, empty name and
unsafe name reject during inventory before build. This is intentionally
narrower than arbitrary scopes/directory aliases and is accurately
documented. Callback authoring remains reusable within this supported
layout, without making a claim about arbitrary package metadata.

Concurrency remains the specified **single cooperating producer per
source/output location**, including capture and publication. No lock or
concurrent-writer readiness promise has been added. Current invalidation,
separate random run evidence and final directory rename remain intact.

### Independent gates and denominators

The same independently verified tools as the initial review were used:
Arc01 ee3ee6e4 compiler SHA-256
`761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b`;
native esbuild 0.25.5 SHA-256
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`,
supplied source provenance ea453bf687c8e5cf3c5f11aae372c5ca33be0c98,
host darwin/aarch64. No new dependency or executable was installed.

Pinned ordinary `lykn build` passes. Expanded harness independent workspace:

`target/companion producer tests/af61b142-cfe2-47b1-935c-a59316998023`.

It passes **5/5 successful productions** (initial, unrelated edit/repeat,
helper-only edit, source removal and captured-manifest race), **6/6
relocated compile/run pairs** (three production states × two backends,
12 successful compiler/runtime operations), and **23/23 intentional
rejections**, each with no current delivery. Original results remain
`41 42`, `41 42`, then `42 41`. Seeded stale-current invalidation, missing
compiler/tool, wrong digests, traversal, selected file/directory symlinks,
collision and real compile/bundle/dist failures remain represented.

Separately authored controls add **3/3 successful productions** (used
notice closure, captured manifest/source/root-notice race, actual ordinary
root manifest), **2/2 malformed-notice rejections**, and **4/4 relocated
native/public compile/run pairs**. The derived receipt audit also exits 0
and records the exact closure, initial hashes, admission and runtime facts.

Named producer/harness `fmt --check` and `check` pass (22 and 14 top-level
expressions respectively). Full independent unchanged
`CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check` exits **0** at
the exact committed candidate: Rust, clippy, formatting, syntax/lint,
dependency/citation gates; **1809 JS/Lykn tests, 117 steps, 0 failures**;
**491 documentation tests, 0 failures**. No source edit occurred while
the gate ran, and the default recipe has no new native esbuild prerequisite.
The existing canonical recipe is preserved, not relabelled network-free.

The six CC correction packet/log digests all independently match their
declared values. In particular, its cold proof archive matches
`293eca228ef5ea774fba7546349221fc31604d7000ba2239a5895bf42e4d747f`
and its frozen canonical log matches
`42789790c7da9d9c2f470c43a2ceb098a88f12c0cbe0f9e2d26a0a35c609ea95`.
Those remain author cold evidence; the new replay above is independent
evidence, and does not conflate the two provenances.

### Receipts, retained attempts and retrospective

Independent packet:
[artifacts/cdc-correction01-3bd32247.tar.gz](artifacts/cdc-correction01-3bd32247.tar.gz),
SHA-256 **`caa91fb14c6014bf4fd9e704cd46c6888209fdd93c4f4dc84093af3efa93542b`**.
It contains successful harness receipts/output and owned scratch
`p15-producer-cdc-3bd32247`, authored Lykn probes, source snapshots,
metafiles, actual staged/relocated payloads, original manifest race data,
tool/source identities and gate logs.

- Independent canonical log: `7c1cc2c3fa1c94ea9e15b46040386b0ce345fac1a3fce12ce78da7b22957bf77`.
- `independent-results.json`: `379f6dd4e0faf349e919da630635720542e5f740246db0cfc0bc8332675b3f94`.
- `consumer-results.json`: `81532af746d468f335d5329b752a07c81712d2198b2ceb74cbd45de9e2e643c5`.
- `audit-result.json`: `13c145e5a162a78c098c74a559d35762c6ac49637dd8dd74ea797368ac710b36`.

All initial review and CC attempt artifacts remain untouched. The CC
correction report explicitly limits its earlier failures to available
generated receipts/workspaces, because original exploratory terminal output
was not separately redirected; none is reconstructed here. My initial
scratch driver had a parenthesis error. Its retry used an unsupported raw
try expression inside a binding under the pinned prior compiler and
produced invalid JS before any test ran. Those logs/generated output are
retained separately; the final typed helper avoids that setup limitation.
No failed setup is counted in the successful denominators above.

The key lesson from F1–F5 is to make one narrow producer contract complete:
capture and identify the exact source bytes, validate fixed source-to-output
relationships, respect existing dist overwrite/admission behavior, and
retain notices for actual bundled code. This correction accomplishes that
without a general compiler bundler feature, root tool requirement, source
adapter, handwritten JS companion or post-dist repair. Actual filesystem
API design and combined compiler/library delivery still require their own
evidence before broader acceptance.

**Producer source/build/runtime lease released to root.** No ledger status,
source branch/ref, release or publication action was changed by this review.
