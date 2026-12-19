# S05 iteration09 author return

## Frozen correction

- Commit: `a8b2521807f97278f910765136a98382e8960d68`.
- Tree: `d7d20050575ba3e8c8026d2e1bb40c681c3b362f`.
- Parent: `ed6f832b6bf7e1c50894a688883058afae744a31`.
- Commit changes only `examples/htmx-v4-host/fixture/trigger-prelude.lykn`.
- Post-commit status is clean on `codex/project09-arc09-core`.
- Prelude source SHA-256:
  `8fa54d45a41996c3855094b426092e0fb5c6d4e3691b8a646f9054d6367f2e90`.
- Normal emitted prelude SHA-256:
  `bfcdc8d956e71656d6f245b842b423c0c718dc10270912ad8127fd93f2b9a637`.
- Pre-correction emitted prelude is retained at
  `/private/tmp/lykn-p09-s05-cc/trigger-prelude-pre09.js`, SHA-256
  `349f12a166e1848624ee609650cd6b6b03cd7a1e39d09c26ccaa60bf6a4737c4`.

Normal output now uses `document.getElementById("trigger-stage")` with exactly
one argument, preserves `selectedTemplate.content.cloneNode(true)`, binds the
actual stage Element, and separately calls `stage.append(fragment)`. Template
selection and the body process listener remain in the emitted prelude. No
manual processing/readiness workaround was added.

## Pinned tools and source gates

Pinned CLI:
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn`,
SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.
All commands used explicit `PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/usr/bin:/bin:/usr/sbin:/sbin`
and `DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir`.

1. Exit 0, CWD assigned source root:
   `env PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir ./target/release/lykn check examples/htmx-v4-host/fixture/trigger-prelude.lykn`
   It reported the single prelude file OK. Raw stdout is empty, SHA-256
   `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
   Raw stderr SHA-256 is
   `9c527ebc3212b94fc7a9595aae4e9b4716b776cc4cb9617e9701fdc62a42d17e`.
2. Exit 0, same CWD/environment:
   `env PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir ./target/release/lykn lint examples/htmx-v4-host/fixture/trigger-prelude.lykn`
   It reported no findings in one file. Raw stdout is empty with SHA-256
   `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
   Raw stderr SHA-256 is
   `75c8793eca1a1530a843c07e80685556060d68a2b98791dcc64f5dc8ebbd76c5`.
3. Exit 0, CWD assigned `examples/htmx-v4-host`, same PATH/DENO_DIR:
   `env PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir /Users/oubiwann/Library/Application\ Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn build`
   This actual normal build used narrow write escalation for the ignored source
   worktree target directory. It reports `@lykn/htmx-v4-host built in
   target/lykn/build/htmx-v4-host/`. Raw stdout is empty, SHA-256
   `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
   Raw stderr SHA-256 is
   `136812b36e7885101be2d8e5db72f7799eeb8996480043ba6a0121253a34861c`.

One attempted lint process creation used a mistyped worktree path and was
rejected before process launch. The corrected direct command above ran and
passed. No source/gate command used that incorrect path.

## Affected emitted checks

Pinned Deno is `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, version 2.9.6,
SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
Every direct Deno command used the explicit PATH/DENO_DIR above from the
assigned source root.

- Exit 0: `deno lint examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-prelude.js`.
  Stdout is empty, SHA-256
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
  Stderr reports `Checked 1 file`, SHA-256
  `2575a1b59e90591280fb03b5c22f783810b1dde862cd5891b5cfc9282a8f77c7`.
- Exit 0: `deno check examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-prelude.js`.
  Both raw streams are empty with SHA-256
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
- Exit 0: browser IIFE grammar/module parse of the actual emitted prelude:
  `deno bundle --no-check --platform browser --format iife --output /private/tmp/lykn-p09-s05-cc/trigger-prelude-classic-grammar-iteration09.js examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-prelude.js`.
  It parsed one module. Stdout is empty with the same empty-file SHA-256.
  Stderr retains the Deno experimental bundler warning and `Bundled 1 module`,
  SHA-256
  `2444a23a1b53c91b9e9f0155fa3994cb333726acb1f8c59d34891ed83de98e8c`.
  Grammar output SHA-256 is
  `6778d3fb2d1f0c29b7c839da902a258ef76032c4c3e9ceda6ea85189d8c57ec5`.

All raw logs are under `/private/tmp/lykn-p09-s05-cc/` with `iteration09`
names. The bundled grammar artifact demonstrates parser acceptance, not a
browser execution or runtime append result.

## Unchanged inputs and limits

Emitted host, server, protocol and controls-reader remain respectively
`23fbb004a68585d792e26e9122facce6633575272b02734ffcfe1a6b8b1667ec`,
`9fa5538e5bf4be182568577b6a36fa0325bfebff2a02acb7cf5039cd27bda76a`,
`b9f1f12a916897811655b8d4c174a5733122eb1511e08cfd97d407eb6873f430`, and
`ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554`.
Fixture HTML remains `3ea253296aa93468c971c345b841c5a6598ac4df2bf44d7149a720346c91c9f6`.
All other fixture/product inputs and backend protocol proof remain byte-identical
to the reviewed inputs. No backend, package, predecessor, or browser/IAB replay
was run. Root's startup-only missing-control failure remains preserved and no
ordinary case passed or failed natively. All RF/VC rows remain open pending CRC
and the full upstream-first native matrix.

Intake record: `/private/tmp/lykn-p09-s05-cc/iteration09-intake.md`, SHA-256
`22323b293729e789932e8319573d023228fb57e6bb8711b791e616a19bd6528b`.
