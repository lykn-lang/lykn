# Final exact-candidate workspace composition

Date: 2026-12-16. Candidate root:
`/private/tmp/lykn-p09-v4-s02-final-workspace.20261216`.
Disposition: original HF-03/HF-04 full-workspace and package feasibility
composition completed against exact frozen source bytes. This is not a sixth
refinement, a source fix, runtime acceptance, or a final HF/HB/Arc01 verdict.
No server or browser was started here. Root retains sole browser ownership.

## Frozen source/config intake

The new source workspace is
`/private/tmp/lykn-p09-v4-s02-final-workspace.20261216/source-workspace`.
It contains the complete 21-file B/D Lykn/config input plus the four exact C06
namespaced stream modules, for 25 Lykn files, 29 total source/config/lock
inputs, with no prior `target` or cache copied. The exact full source and output
inventory has 115 rows: 29 inputs, 29 build outputs and 57 dist outputs.
The generated workspace file counts are build 29 and dist 57.

All 99 rows of the original B/D source freeze and all 61 rows of the C06 freeze
verified `OK`. Before merging, every shared path compared byte-identically:
`project.json`, `fixture/native-interop.lykn`, `fixture/server.lykn`, and
`lib/htmx/{deno.json,helper.lykn,mod.lykn,sse.lykn}`. The four added C modules
are the C06 versions of `server-streams.lykn`, `streams-classic-entry.lykn`,
`streams-esm-entry.lykn`, and `streams-observer.lykn`. Their source and emitted
outputs compare byte-identically with C06.

The B/D `fixture/deno.json` was selected by CDC: both descriptors had the same
name/version/runtime kind, but B/D exports `./server-stageb.js` and C exports
`./server.js`. All fixture server modules remain separate entrypoints; there is
no assembled combined router/runtime claim. The exact Lykn lock from the B/D
fixture is retained and copied only to an external records lock for Deno
operations. The complete source+build+dist manifest SHA-256 is
`dd631bd62ec686a8ca0939b60c5b9db58016af0ed764683140a85580cf2a3ec8`.
The fresh consumer and broken source output manifest SHA-256 is
`eb8feeb19444aedeecf3c5d7ef08773dccf1c141d219025425c044fecf97b285`.

Frozen input identities were rechecked: B/D06 manifest SHA-256
`d51d1f9cdf9e5afc395f024bbbb762e0cefbe7346abb27670d92a156cfb009e9` and C06
manifest SHA-256
`1d10a3baa92a56fd34a7e26911e039d83c064bbd0cf74e9ce41723c218aafd34`.

## Build, package and consumer outcomes

The actual Lykn compiler is 0.6.0, SHA-256
`0691ccafa38fbfdd188d7b1f70c8a7f76f9d0ec5ff3a379d06d2542b317d3dbc`.
It was built from the exact release/0.6.x source at `c12e0da7373079be16b7f06a6cf45687a486242c`.
The pinned Deno is 2.9.6, SHA-256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
The verified esbuild 0.25.5 executable is SHA-256
`58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`. Its
copy into owned DENO_DIR locations was an executable copy, not an install. The
source archive identity remains SHA-256
`95326f9b9771fc41de87db9b2d542329620d20fd67a745afc62806791984c185`; this
work makes no compiler binary reproducibility claim.

Full composed Lykn workspace `fmt --check`, `check`, `lint .`, `build` and
`dist` each exited 0. Both workspace members built and staged. Raw stdout,
stderr and exit captures are under `records/full-*.{stdout,stderr,exit}`.

Fresh exact V4 good consumer inputs/config from the earlier real consumer were
copied without edits; the config still maps `./target/packages/htmx-feasibility`.
The unchanged generated marker package was staged for all three consumer
programs. Surface Lykn compilation, Deno info and runtime all exited 0 for
`none`, `root`, and `root-sse`. Actual graph totals are 1/3/4 modules, with
package-subtree counts 0/2/3. Actual runtime output markers were:

- `consumer:none`
- `htmx-feasibility-root:real-sibling-helper`
- `htmx-feasibility-root:real-sibling-helper` and
  `htmx-feasibility-sse:real-sibling-helper`

The final real browser IIFE bundles (`--platform browser --format iife
--sourcemap external`) all exited 0 and their complete bodies were inspected:
72 bytes for none, 266 for root, and 400 for root+SSE. The files and separate
maps are in each consumer's `target/lykn/`. The first bundle attempt per mode
used a DENO_DIR before the real esbuild binary was copied, attempted a registry
fetch, and failed under restricted network. Those raw failure captures remain
separate; the later seeded direct invocations succeeded and supply the package
bundle evidence.

The exact V4 broken sibling source/config also genuinely built, staged and
compiled (each exit 0). `deno info --json` exited 0 but its graph contains an
actual `missing.js` error node. Runtime and browser IIFE each exited 1 with the
actual missing-module diagnostic. This preserves the output-vs-resolution
failure distinction; it is not a synthetic replacement control.

All current supported generated module checks passed for the 19 supplied JS
modules. Checking the four browser-root ESM entrypoints exited 1 with TS2307
for `file:///upstream/htmx.esm.js` and `file:///assets/htmx.esm.js`. These are
actual browser-origin URLs. No filesystem mirror or generated JS edit was
introduced; local Deno diagnostics are not represented as browser graph
failures. The exact commands and raw records are indexed in
`records/command-record.md`.

## Package contents and applicability

The generated marker package's Deno descriptor exports `.` and `./sse`; its
npm descriptor exports only `.`. `helper.d.ts`, `mod.d.ts`, and `sse.d.ts` are
one-line export-star stubs. Their three hashes match CRC's independently
checked package declarations. The staged package matches CRC's package byte
for byte except `.build-stamp`; CRC also used the same Lykn consumer programs,
whose compiled JS matches this fresh copy. CRC's retained real `checkJs` root
and root+SSE positives and TS2349 string-export-as-call negative consequently
remain applicable to these unchanged package/consumer bytes, bounded to narrow
inferred string typing. They do not establish a complete htmx API type surface
or typed SSE event definitions.

No README, LICENSE or NOTICE is present in either staged dist package. The
exact pinned upstream controls remain external and unmodified: upstream commit
`b3ad39a947fe6ee48dd5e9958959e24964dac430`, classic core
`2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3`, ESM core
`de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83`, SSE
extension `e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39`,
LICENSE `d3d2456f76414f2456104660ebd65aff1c04cd7966b942bdabd63f3cdb316a38`,
and README `b4007d8bf804eacf57814763c3d1b9b61612074b27fb92f9205799a96357ca60`.
No license policy or publication conclusion is made.

## Native receipt mapping and unresolved behavior

The full source-to-build/dist-to-route/native receipt map is
`records/native-applicability-map.md`; exact route source inspection is
`records/native-route-source-map.txt`. Current A/HF-02 `server.lykn`,
`native-interop.lykn` and their built JS compare byte-for-byte with accepted
candidate03 source/emitted outputs. The original four-control HF-02 receipt is
preserved at
`/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf02-iteration03-candidate03-iab-receipt.md`
(SHA-256 `cf86cb6b93246625e8caced5b8180ea93def922ce98d42269f65d524e816a650`).
The current assembly adds no assertion of combined-server behavior.

The earlier HF-01 A request/activation specimen also maps exactly: current
`server-stageb.js`, `browser-observer.js`, `classic-entry.js`, and
`esm-entry.js` compare byte-for-byte with the original 29-entry candidate01
at `/private/tmp/lykn-p09-v4-s02-cc.iteration04.20261216/source-workspace-candidate01`
(manifest `e120d8e9c68916a4d3556c7b9ab2e9a0633c08c9250bfe988627b3f43a13f9d5`).
The retained classic and ESM IAB receipts at
`/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf01-iteration04-classic-request-iab-receipt.md`
and `hf01-iteration04-esm-request-iab-receipt.md` record the actual selected
request, pre-request cancellation, and HTTP 418/error actions. Their exact
hashes and current byte-comparison result are in
`a-request-activation-identities.sha256` and
`a-request-source-emission-cmp.exit`. The fixture lock in this full candidate
was added later under B/D; it is a qualified metadata addition and was not
part of the original A freeze or its native receipt.

C06's source and emitted bytes still compare exactly with the finite-positive /
persistent-failed native record. The one-click persistent trace shows two
initial null-cursor GETs, unexpected attempts/cursor progression and mismatch;
no Drain or ESM run is supplied. The C06 bounded JSON body reader also retains
its missing native reader cancellation/release cleanup finding. Assembly did
not alter either behavior.

B/D06 remains frozen and unchanged. A current source/emission defect is
confirmed in B's asset path: `racehistory-server.lykn` declares
`serve-file :returns :promise`, although the body returns a Response. Generated
`racehistory-server.js` checks the Response with
`instanceof lyknIntrinsicPromise0` and throws before any served asset succeeds.
No B browser run was performed here and no correction was made.

The retained D06 delivery IAB receipt identifies the same B/D freeze manifest
and records bounded classic, negative/recovery and ESM observations; it remains
subject to CRC reconciliation and does not close HF-04 or the overall
composition. No native receipt in this packet is a self-acceptance decision.

## Freeze artifacts

- `source-input-inventory.txt`: all 29 source/config/lock inputs.
- `source-lykn-inventory.txt`: all 25 Lykn sources.
- `build-dist-inventory.txt`: all 86 generated build and dist files.
- `source-workspace-manifest.sha256`: all source/config/build/dist bytes.
- `consumer-output-manifest.sha256`: exact consumer, staged package and broken
  sibling source/build/dist outputs.
- `external-identities.sha256`, `native-applicability-inputs.sha256`,
  `review-evidence-identities.sha256`,
  `a-request-activation-identities.sha256`,
  `current-source-and-build-hashes.sha256`: external and per-module identities.
- `command-record.md`: actual argv scopes and paths to all command
  stdout/stderr/exit captures.
- `native-applicability-map.md`: per-server source, emitted module, route and
  receipt correspondence.

One ancillary inventory attempt used `../records` from the candidate root and
reported missing redirection paths; no source/output changed. Its response was
partly truncated and is disclosed in `inventory-initial-failure.md`. The
corrected inventory command completed. No server/browser, source integration,
push, publication or release action occurred in this task.
