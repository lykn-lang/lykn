# v4.0.2 release manifest (CC candidate)

Evidence level: **attested static identity and accounting**. No upstream build, package install, test, browser, CDN, HTTP, Lykn compile, `lykn build`, or `lykn dist` ran. This pins the input contract and does not claim behavioral parity.

## Frozen identity

| Input | Observed identity |
|---|---|
| Upstream repository/tag | `bigskysoftware/htmx`, tag `v4.0.2`; tag object and peeled commit both `b3ad39a947fe6ee48dd5e9958959e24964dac430` |
| Checkout | `/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream`; detached `HEAD` at that commit; `git status --porcelain` empty |
| Registry metadata | `/private/tmp/lykn-p09-v4-plan.O7fjWypm/registry.json`; `htmx.org@4.0.2`; `gitHead` is the same commit; tarball URL `https://registry.npmjs.org/htmx.org/-/htmx.org-4.0.2.tgz`; `fileCount=73`; `license=BSD-0-Clause`; `main=dist/htmx.js`, `module=dist/htmx.esm.js`, `types=dist/htmx.d.ts`; no `exports` map |
| Registry tarball | `/private/tmp/lykn-p09-v4-plan.O7fjWypm/registry.tgz`; SHA-256 `4364721f369c5addcd305bb74f3ae48147e688cdcb02b004e0f9289abce5d1ae`; SHA-512 SRI `sha512-rt+yUQwgQXLhpMZQZmT97vP9wiThqfTyxsPy60WntlQHKyS0o4uBCbcdNWOTh6n5LCCPuI8WYSQedP1K7xaQlQ==`; registry `dist.shasum=ee51297b9b701ad929d8ce602c4b91f8f54bcfa0` and `dist.integrity` agree with calculated values |
| License | Root `LICENSE`; package metadata says BSD-0-Clause. Keep the upstream notice with any later distribution; this does not decide Lykn licensing or publication. |

The acquired artifacts are read-only inputs. The tree and checkout identities above, not scratch-directory persistence, define reproducibility.

## Whole-set indices and denominators

The following sibling files are direct outputs of native Git/tar/rg/shasum inventory commands, relative to the pinned tree/archive; they are review inputs, not executable validation helpers:

- `v4-release-tree.tsv`: all 973 tracked tree entries with Git mode, object type, object ID and path.
- `v4-registry-tar-list.txt`: all 73 tar members, including the `package/` prefix.
- `v4-registry-files.sha256`: SHA-256 for all 73 extracted regular files, paths relative to the extracted package root.
- `v4-runner-paths.txt`: the 88 `test/tests/**/*.js` paths selected by `test/web-test-runner.config.mjs`.
- `v4-static-case-census.txt`: 1,846 lexical `it`/`test` declaration lines, each with repository-relative path, line and title/source line.
- `v4-manual-paths.txt`: all 27 tracked `test/manual/` paths.
- `v4-test-support-paths.txt`: all three tracked `test/lib/` support files.
- `v4-versioned-doc-paths.txt`: 30 versioned docs/extension/navigation inputs: all 28 files under `www/src/content/docs/` and `www/src/content/extensions/`, plus `www/src/content/docs.md` and `docs-nav.html`.
- `v4-reference-paths.txt`: all 128 exact files under `www/src/content/reference/`, including all versioned attribute, header, event, config, method and tag declaration pages plus indexes. Stable row mapping is in `v4-contract-matrix.md`.
- `v4-runtime-skip-sites.md`: each of the eight `this.skip()` call sites with its enclosing declaration, condition/reason and re-entry owner; `v4-runtime-skip-query.txt` is the normalized, path-sorted direct source query output produced with `LC_ALL=C rg --no-heading -n '\bthis\.skip\s*\(' test/tests | LC_ALL=C sort` from the exact upstream root.
- `v4-test-out-of-scope-paths.txt`: the eight tracked test files outside the configured runner, manual and support sets; their dispositions are in the matrix.
- `v4-private-symbol-frequency.txt`: direct query output naming test-referenced `htmx.__*` symbols and occurrence counts; map to the source-only seam contract in the matrix.
- The source extension tree is 17 `src/ext/` paths; the full tree index retains all. SSE and live are direct requirements; the other 15 remain consumer/exclusion inventory.
- `v4-hidden-source-seams.txt`: static source-test references to hidden `__` members.

The case query finds 1,846 lexical starts; exactly two declarations are explicitly skipped: `it.skip` at `test/tests/attributes/hx-get.js:19` and `test/tests/end2end/basic-history.js:149`. Separately, a query finds eight `this.skip()` runtime call sites, five conditional on Navigation API support and non-Firefox user agent, one feature-conditional on `document.startViewTransition`, and two unconditional skips (CSS transition case and ajax body replacement to protect runner UI). See `v4-runtime-skip-sites.md`; none is a test execution result. There are no detected `.only` or `.todo` declarations or `.each` registrations. `hx-trigger.js:76` and `:140` each place a declaration inside a loop over two alternatives, yielding two additional potential registrations if executed. Keep these separate from the lexical denominator. Assertions, nested observations and test outcomes are not counted by this lexical census.

The runner selects `test/tests/**/*.js`, loads Chai 4.5.0 from unpkg, `test/lib/fetch-mock.js`, `src/htmx.js`, and `test/lib/helpers.js`; `test/lib/alpine.js` is a third tracked support file. Package scripts declare Chromium (default), Firefox, WebKit, and serialized three-engine recipes. The GitHub workflow installs Bun and Playwright Chromium, runs frozen-lockfile installs and browser tests, plus a separate website build/test and Python content check. These recipes and their exact pinned inputs were inspected only; dependency installation, CI, and test execution were not authorized or performed.

The tracked `test/manual/` subtree has 27 files; its detailed reverse disposition is in `v4-contract-matrix.md`. Manual pages are not part of the runner glob. Versioned docs/extensions/navigation have 30 files and the full versioned reference tree has 128 files, both pinned by the `www/src/content` subtree. The complete tracked test path population also retains `test/test.html`, `test/debug.html`, and four `test/scratch/*.html` files outside both runner and manual sets; these demos add no test declarations. The workflow names root `bun.lock` for frozen Bun installation, but no root bun.lock is tracked or present in the release tree; root `package-lock.json`, `www/bun.lock`, and `www/package-lock.json` are tracked. No install or CI recipe was executed, so the workflow/lock mismatch remains an input limitation rather than a repaired or successful recipe claim.

## Tree identities

| Tree/path population | Git tree ID |
|---|---|
| `src` | `e5907ea3c7bd248cedd08e1afffa4806d5dd7e82` |
| `dist` | `b3fa61348df64eed30850e995fa974e6bd4326f4` |
| `test` | `c0f11328d0f1894c6969b1b4775a669a473f02a0` |
| `test/tests` | `6e0085d678f8e92fc6b445794fccf63ffdcb0562` |
| `test/manual` | `696b1441180c6f9bc8ff1f22c6c0be3fc6590190` |
| `www/src/content` | `b9479f2be17d2e389abbbfff5bc280f0ba52d9b4` |
| `www/src/content/docs` | `9d3038cb8f1bc4fd0811128d87a3d051bf6b90d7` |
| `www/src/content/extensions` | `e92ce2063632aca8701df95a6a764426a32ec25e` |

These path indexes include the other source, extension, documentation, CI, editor, script, notice, package, dependency and lock inputs. `v4-release-tree.tsv` preserves every tracked path and mode for fresh whole-tree review. `package-lock.json` SHA-256 is `ca90e212d2c16314a1179833d4ef01946b7b3c3d4ed250f02b6d7fd8c3df7654`; it is pinned as an input, not installed.

## Selected source, declaration, docs and shipped assets

SHA-256 values below were freshly computed from the pinned checkout with `shasum -a 256`. Registry copies are in the all-73-file list. A direct recursive comparison of the extracted package against the checkout produced no `differ` records and no tarball-only path: all 73 registry regular files correspond to a tree path with identical bytes. The checkout has additional unshipped `.br` assets and many non-package sources/docs; these are not registry package entries. The exact file-by-file bytes/hashes are in `v4-registry-files.sha256`.

| Role | Tree path | SHA-256 |
|---|---|---|
| Core implementation | `src/htmx.js` | `479f2bebbfaae2d6c20579b21adc38fdfcd21215842fa4faa78180764265095b` |
| SSE source | `src/ext/hx-sse.js` | `e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39` |
| Live source (Arc10 input) | `src/ext/hx-live.js` | `25491fc81fe8a96bfc1e66cc6e9f7fa6194429ca3463973e6fcdd5935511dfef` |
| Public declarations | `src/htmx.d.ts`, `dist/htmx.d.ts` | `e7329086bb7fb273e6e631fb0272285a56bb1a7d6432eef38b5a4a6d06a19916` |
| Classic/browser core | `dist/htmx.js` | `2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3` |
| Browser ESM core | `dist/htmx.esm.js` | `de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83` |
| Minified core | `dist/htmx.min.js`, `dist/htmx.esm.min.js` | `fd25ba3fe5e44768756f23862a6daa4f928192199a121e825e882e719bc8aabd`; `810d16263a8cfd29fcdd71f26be139f18f50af11431e0d41b7b33b94cf2d5f00` |
| Same-release SSE | `dist/ext/hx-sse.js`, `dist/ext/hx-sse.min.js` | `e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39`; `650d88a96a017a50ca0e16ffcf8663ca9ebd12a7e2e73ab22086540e5924ce5f` |
| Live | `dist/ext/hx-live.js`, `dist/ext/hx-live.min.js` | `25491fc81fe8a96bfc1e66cc6e9f7fa6194429ca3463973e6fcdd5935511dfef`; `c29dec49d0abd152626c4136a66da38bd99b7d09da4dbc118c744743eed327d0` |
| Runner and CI | `test/web-test-runner.config.mjs`, `.github/workflows/ci.yml` | `f002d52cf058730abd77526bf52cfb71e5ec4700cad44154d5551ab860fafa49`; `6968e1a84314aa82540d908fd767d97339dae4f92f47406ca41fd559fce1bde3` |
| Semantic witnesses | `test/tests/ext/hx-sse.js`, `test/tests/ext/hx-live.js` | `bc34804ba0b3d32baf91eb723ba8b5a61357832f084f99a764c7a84a378a12d0`; `b7f03fda0b5f850cd05bcbd430226ba3c49ed6cb3e1b7cff8cf38b33d8775960` |
| Selected versioned docs | `whats-new-in-htmx-4.md`, `hcon-guide.md`, `htmx-events-guide.md`, `extension-authoring-guide.md`, `morphing-swaps-guide.md`, `extension-htmx-4-migration-guide.md` | `fdfd6704a34a9c409fcadae7ea6dd1271755237c6331c255e14ce0ebce7ac938`; `36f802c425e9a55e960b2b13fa3a1e1a6c200340bcc1fb12ba58dfa804bd6935`; `cd8755ae6988ce324d0608cfd0e094c181c7266e06af0f7eb702717df9b3525f`; `bd7b91d69091b66513bbff43a6b193dc9f06d6e4fe75eb94fd7b78e5aca1d915`; `f2063ab22a5085a61d3499dddbf684a5a8a8a629b5e45d8baf6a2af51349a460`; `b2cdbfdbbf45c4d2f6bb4af955f9570343e70f7fe7f762e51357e7ae0d1e0042` |
| Extension docs | `www/src/content/extensions/02-hx-sse.md`, `06-hx-live.md` | `85e90db70ee6478c6eeaca8ebb27b658e5c905741f58543d05392f4f502b5e25`; `4df828fd0ee976725c45cf11765059bca53775870cd69db8e3ef8d1991c42111` |
| Metadata, notice, changelog | `package.json`, `LICENSE`, `CHANGELOG.md` | `c5e71b6267fe94b3ee05b902a727291a82e33a57cf9fd7c361463cdc3831546b`; `d3d2456f76414f2456104660ebd65aff1c04cd7966b942bdabd63f3cdb316a38`; `e5f19a1ca73fb58f9ad4a90c7ec25331232d9f6f57c3b1dd3e1aaa680dcba0ab` |

## Recipes and static transforms (inspection only)

`package.json` is the recipe oracle. It declares: classic `build:iife` rewrites `__` to `#` while protecting `__proto__`; `build:esm` performs the same rewrite then appends `window.htmx` when `window` exists and a default export; `build:minify` minifies core; `build:ext` copies each `src/ext/*.js` and minifies with source maps; `build:types` copies `src/htmx.d.ts`; `build:editors`, `build:skills`, and `build:scripts` copy supporting assets; `build:htmax` aggregates the listed extensions; and `build:compress` produces Brotli files. No recipe was executed or rebuilt. The package copy equals the pinned released files, not a recipe reproduction.

Registry contents include core classic/ESM/minified/map forms, declarations, `htmax`, 17 extension basenames × three shipped forms (`.js`, `.min.js`, `.min.js.map`) = 51 extension files, upgrade-check JS and Python files, editor files, skills, README, LICENSE and metadata. The full registry denominator is 73 regular files. Unshipped Brotli `.br` assets exist in the checkout but are not registry tar members. Translation scope is core plus same-release SSE. `hx-live` source/dist/tests/docs are mapped for Arc10 and its required core hooks stay in Arc09. All other extension translations (including compat, multipart, WebSockets, CSP, head, preload, history-cache, prompt, ptag, pending, upsert, targets, browser indicator, Alpine compatibility and download) are excluded; their test/source consumers remain visible as host/interface controls. `htmax` is inventory only and is not selected as a Lykn deliverable.

## CDN and unrun channels

No CDN delivery channel is proposed by this slice. No CDN URL bytes or host cache behavior were inspected; CDN evidence is **unrun and out of scope**. If a later package/handoff proposes a CDN claim, Arc05 must pin and compare the actual channel before claiming it.
