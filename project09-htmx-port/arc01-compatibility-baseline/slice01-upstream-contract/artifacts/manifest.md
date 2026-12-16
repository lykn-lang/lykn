# Static source and distribution manifest

Inventory date: 2026-12-13. Scope: static reads only; no browser, compiler,
package install, product runtime, or upstream test execution. All SHA-256 values
below were obtained with `sha256sum`/`shasum -a 256`; repository blob checks use
`git hash-object` (Git's SHA-1 blob framing). This is provenance evidence, not a
behavioral compatibility result.

## Pinned identities

| Input | Pin | Source/transport identity | Result |
|---|---|---|---|
| htmx core | v2.0.11, commit `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1` | `https://github.com/bigskysoftware/htmx/commit/fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`; Git tree receipt `core-tree.json` reports this SHA and `truncated:false`, 775 entries | Exact commit is the version oracle; see archive caveat. |
| htmx SSE | npm `htmx-ext-sse@2.2.4` | `https://registry.npmjs.org/htmx-ext-sse/2.2.4`; package tar `htmx-sse.tgz` SHA-256 `90b46f5ab915ba2f64e6348448c8dba509277a47e15c125ffb65754eb4f6b5dc` | Package metadata reports 2.2.4 and repository `bigskysoftware/htmx-extensions`. |
| Canopy control | branch `sse+htmx/finx-api-explorer`, commit `8385f2888f60b9203c43b6b3a7e421941b679eac` | local worktree; `git status --short --branch` clean | Exact currently pinned control. |
| Lykn read-only input | branch `release/0.6.x`, commit `2d0470ea3ecddfe63bad77eeb062815021bf7314` | `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`; skill `skills/lykn/SKILL.md` | The exact source pin comes from the planning input; this inventory did not execute Lykn. |

## Core files and distributions

The initial shared core archive `/private/tmp/lykn-p09-inventory.oOHLoIhs/htmx-core.tar.gz`
has SHA-256 `0f619354bb469c9ad20ea2f9059c08249319ae582cb27a579ceb90c79086f5d8`,
size 22,011,923 bytes. `gzip -t` fails with “unexpected end of file”; `tar -tzf`
reports truncation. Therefore the archive checksum identifies only those local
bytes, not a valid complete upstream release archive.

The accompanying tree JSON is complete (`truncated:false`). These extracted
files match the pinned tree's exact Git blob IDs, making their contents
individually attributable to the pinned commit despite the damaged archive:

| Tree path | Bytes | Pinned Git blob | Local SHA-256 |
|---|---:|---|---|
| `src/htmx.js` (same blob as `dist/htmx.js`) | 171,362 | `f87a39b6bdaa25ecec3a6d3de192d749b6edf0e0` | `30612ca7e3d3baf407481f1798281c4481dcb93390a9722d328ce07290250426` |
| `dist/htmx.min.js` | 52,182 | `e6b8394acb5cda3281a68b4078775ec348d8eafc` | `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717` |
| `package.json` | 3,607 | `5de21adbda536cd9b601ffbae9203adef7e15765` | local file Git blob matches pinned tree |
| `LICENSE` | 642 | `d3061a372fda562b5a1d0a85bc56c67fc0d7d3fb` | local file Git blob matches pinned tree |
| `dist/htmx.esm.d.ts` | 7,688 | `5499bd979ad1aa38534ce7714901cd16ffe60c03` | local file Git blob matches pinned tree |

`package.json` says version `2.0.11`, license `0BSD`, `main: dist/htmx.esm.js`,
`types: dist/htmx.esm.d.ts`, and permits `dist/*.js`, `dist/*.js.gz`,
`dist/ext/*.js`, README, LICENSE, and JetBrains web types in package files. The
pinned tree lists UMD (`htmx.js`), ESM, CJS, AMD, minified and gzip forms, type
declarations, and extension distributions. Static root source exposes the
`htmx` object, `htmx.version` is `2.0.11`, and source code supplies the
implementation oracle. The declaration file is read in the recovered pinned checkout below.

## SSE package files

The npm tarball is intact by local file listing (`package/{sse.js,dist/sse.js,
dist/sse.esm.js,dist/sse.min.js,dist/sse.min.js.gz,README.md,LICENSE,
package.json}`). The source-to-package `package/sse.js` and `package/dist/sse.js`
are byte-identical (SHA-256 `3b5992a541619babefc4c169505af474df5c3039da51e59b96ccf9241ecd61d2`).
Other package hashes:

- `dist/sse.esm.js`: `9bb4933f38e25a64765a4322fa2aa89cf6645a839a6309f9df1096eba6e0fead`
- `dist/sse.min.js`: `98a46496de0c3605fbffdce9167ba427bdd9553184f83f149c261891a92c0136`
- `dist/sse.min.js.gz`: `22fae70152200b369a32abbe4ab9e370cbc501f60a24830817ccb5b0c45bcf8d`

Metadata names `htmx-ext-sse`, version `2.2.4`, main `dist/sse.esm.js`,
UMD/min browser URLs, repository `htmx-extensions`, and dependency
`htmx.org ^2.0.2`. The package has a `LICENSE` file; metadata has no explicit
license field, so the notice must travel with any redistributable artifact and
license provenance must be reconciled before packaging.

The npm package tar contains README, LICENSE, metadata, and runtime files;
no `test/` directory or declaration file is listed in the package. Its repo test source is
therefore sourced separately from the official byte-matching repository commit below. The pinned extension
runtime gitHead is reported by registry metadata but inaccessible; an official byte-matching source commit is identified below.

## Canopy byte control

| Local path | SHA-256 | Identity observed |
|---|---|---|
| `services/canopy-web/static/htmx.min.js` | `22283ef68cb7545914f0a88a1bdedc7256a703d1d580c1d255217d0a50d31313` | htmx 2.0.8, branch/commit above |
| `services/canopy-web/static/sse.js` | `3b5992a541619babefc4c169505af474df5c3039da51e59b96ccf9241ecd61d2` | Byte-identical to npm package `2.2.4`'s `dist/sse.js` and package root `sse.js` |

The Canopy control's old core version is older than the selected v2.0.11 core.
The exact byte identity was reproduced; no runtime compatibility was inferred.

## Recovered immutable repository source and case populations

A fresh shallow, blobless Git checkout is available at
`/private/tmp/lykn-htmx-baseline.nAtBUK1S/upstream-core`, exact `HEAD`
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`. Its package manifest, LICENSE,
`dist/htmx.esm.d.ts`, `src/htmx.esm.d.ts`, `src/htmx.js`, and
`dist/htmx.min.js` have Git blob IDs equal to the pinned complete tree receipt.
This full pinned checkout supersedes the incomplete first scratch archive for
reading release docs, declarations and tests. Local source census confirms 50
configured core test files (33 attribute, 17 core); regex census found 862
`it(` declarations and one explicit `it.skip` at
`test/core/shadowdom.js:1013` (“scripts w/ src attribute are properly loaded”).
The runner config selects these same 50 files. No tests were run.

For SSE, npm registry metadata at
`/private/tmp/lykn-htmx-baseline.nAtBUK1S/sse-registry.json` records package
`htmx-ext-sse@2.2.4`, dist integrity and `gitHead`
`5f10b3bf036455162009df5394ba82837e034085`; that gitHead could not be fetched
from either official repository and remains a provenance discrepancy. The
official extension repository commit
`82db5bce51d2a255f0bcc6b93da5dd35130a296d` is independently available; its
`src/sse/sse.js` is byte-identical to the package's `sse.js` and `dist/sse.js`
and Canopy's script (SHA-256 above). The matching commit's test source receipt
is `upstream-sse-tests/{ext/sse.js,index.html,util.js}` with tree receipt
`sse-compatible-tree.json` (`truncated:false`, 354 entries). The test file has
28 `it(` case declarations, no detected skip. This supports source-to-test
inventory for the byte-matching extension, but does not turn unreachable npm
`gitHead` into verified ancestry or prove those tests ran.

The pinned core checkout exposes declaration bytes in both
`src/htmx.esm.d.ts` and generated `dist/htmx.esm.d.ts`; both map to blob
`5499bd979ad1aa38534ce7714901cd16ffe60c03`. The declaration defaults to an
ESM `htmx` object and exports types for HTTP verbs, swaps, trigger specs,
request/response info, response handling and extensions. The declared runtime
object includes `onLoad`, `process`, `on`, `off`, `trigger`, `ajax`, DOM helpers,
`values`, class helpers, `swap`, extension registration/removal, logging and a
nested config namespace. These declaration fields and interfaces are visible
in the pinned file; source-only fields/internal APIs require a further diff
before declaring the `.d.ts` to be exhaustive.

## Release and test documentation receipts

The release notes, README and testing guide were read from immutable raw files
at the pinned commit and each matches its Git blob:

| File | Git blob | SHA-256 | Static use |
|---|---|---|---|
| `README.md` | `56ceac7a56d962a570f8e8e11b44e0fbdda4993b` | `34fee5c97308284b67ce272012736671e67bc1cd5e41ff0bf336ad2979d3ebf0` | Installation, attributes and usage conventions. |
| `CHANGELOG.md` | `74156190c7cd7b1aaf0341edacd18c84bcfcc470` | `b4b900b9306f0a7743bc4e5f252799e906dc18744d15d06aa39c79af0c56d0d7` | v2.0.9–2.0.11 release changes relevant to version-aware comparison. |
| `TESTING.md` | `7e3eb6292d01a5923a1bf4ecd10658c7ddc3e553` | `ce36b5d1fcc2e594cf9ad31d822559d70ffa4dc2419e8e86f54b08e45a3e5ff9` | Declared test commands and runner dependencies. |

Registry npm integrity for `htmx-ext-sse-2.2.4.tgz` was independently
recalculated: SHA-1 `56c131924e57c862f42a1a963949633815fd4192` and SHA-512
base64 `LJmxVhykyflBWgh5PvbRidcyuqMHlgfajmmzumvKctv9puvsufeH6OaejSMZTNTnEI8O2wXXn4ZZtBdpEMqmEQ==`, matching the registry's `dist.shasum` and
`dist.integrity`. Its SHA-256 is recorded above for local receipt identity.
