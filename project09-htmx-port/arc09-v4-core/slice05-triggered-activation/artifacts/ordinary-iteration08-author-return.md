# S05 iteration08 author return

## Frozen correction

- Commit: `ed6f832b6bf7e1c50894a688883058afae744a31`.
- Tree: `f596c95874755b26897b72ca181c731c92ef4321`.
- Parent: `01b69815a4f0d65630758f0408fbfefb7785fbe9`.
- Commit changes only `examples/htmx-v4-host/fixture/trigger-host.lykn`.
- Post-commit status is clean on `codex/project09-arc09-core`.
- Source SHA-256: `a7c479e73fecfaa82f493ffd99240c554a9cb6a1439de81c869827cd3ffb8702`.
- Normal emitted host SHA-256:
  `23fbb004a68585d792e26e9122facce6633575272b02734ffcfe1a6b8b1667ec`.
- Pre-correction normal emitted host is retained at
  `/private/tmp/lykn-p09-s05-cc/trigger-host-pre08.js`, SHA-256
  `d55fd4f42a23c0ae2cbff2f60a4d647c1b2a4f5b53a6eaaa61690de3c7a7248d`.

The finalizer now records `{ view, recordCount }`, where `view` is the actual
decoded authoritative view and `recordCount` is the scalar `records.length`
sampled before the case-passed item is pushed. PASS is written only after
`record` returns. Normal emitted lines 1283–1284 show that order and detached
payload. E2, E3, L3, common identity/case guards, terminal failure barrier and
async catch remain reachable in the emitted finalizer.

## Pinned tools and source gates

Pinned CLI:
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn`,
SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.
Every gate used explicit `PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/usr/bin:/bin:/usr/sbin:/sbin`
and `DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir`.

1. Exit 0, CWD assigned source root:
   `env PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir ./target/release/lykn check examples/htmx-v4-host/fixture/trigger-host.lykn`
   One file reported OK. Raw stdout is empty, SHA-256
   `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
   Raw stderr SHA-256 is
   `d171065d954c541dc8c9936bbce6eb5f9b5f8b2f20ffb4e652a7181ada155dbc`.
2. Exit 0, same CWD/environment:
   `env PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir ./target/release/lykn lint examples/htmx-v4-host/fixture/trigger-host.lykn`
   No findings in one file. Raw stdout is empty with the same empty-file
   SHA-256 above. Raw stderr SHA-256 is
   `75c8793eca1a1530a843c07e80685556060d68a2b98791dcc64f5dc8ebbd76c5`.
3. Exit 0, CWD assigned `examples/htmx-v4-host`, with the same explicit
   PATH/DENO_DIR. Actual normal build:
   `env PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir /Users/oubiwann/Library/Application\ Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn build`
   It wrote the normal example output under `target/lykn/build/htmx-v4-host/`.
   Write escalation was used for this direct build because the default sandbox
   denies writes to the source worktree's ignored target directory. Raw stdout
   is empty, SHA-256
   `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
   Raw stderr says the host example built, SHA-256
   `136812b36e7885101be2d8e5db72f7799eeb8996480043ba6a0121253a34861c`.

## Affected emitted checks

Pinned Deno is `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, version 2.9.6,
SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
Every direct Deno command also received the explicit PATH and DENO_DIR above.
CWD was the assigned source root.

- Exit 0: `deno lint examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-host.js`.
  Stdout is empty with SHA-256
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
  Stderr says `Checked 1 file`, SHA-256
  `2575a1b59e90591280fb03b5c22f783810b1dde862cd5891b5cfc9282a8f77c7`.
- Exit 0: `deno check examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-host.js`.
  This checks the real emitted host and local controls-reader import. Both raw
  output streams are empty with SHA-256
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
- Exit 0: `deno bundle --no-check --platform browser --output /private/tmp/lykn-p09-s05-cc/trigger-host-grammar-iteration08.js examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-host.js`.
  The real two-module host/reader chain parsed and bundled. Stdout is empty
  with the same empty-file SHA-256 above. Stderr preserves the experimental
  bundler warning and `Bundled 2 modules`, SHA-256
  `4eba75f4698d50bd1c2ade29f9fe9c87410e1ac5d0ad34bb7a904c86489ae4ac`.
  Grammar output SHA-256 is
  `be124571f8b2428eaaa7cfb1bd3b391a7f2a03d100e534de23043d4e0e290c3d`.

All exact raw files are under `/private/tmp/lykn-p09-s05-cc/` with
`iteration08` names.

## Unchanged inputs and limits

Normal emitted server, protocol and controls-reader hashes remain
`9fa5538e5bf4be182568577b6a36fa0325bfebff2a02acb7cf5039cd27bda76a`,
`b9f1f12a916897811655b8d4c174a5733122eb1511e08cfd97d407eb6873f430` and
`ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554`.
The seven other fixture sources are untouched. Backend protocol11 and product
proof retain their prior exact input applicability. Packet03 remains unchanged
at SHA-256 `d7cfcfbe30f5f369beb4737b7f9e9269886d4a9cf822e48e99053e0056b6b8e8`.

Root's startup-only upstream ESM stop is preserved separately. No ordinary
case passed or failed natively. No backend replay, package replay, predecessor
gate or browser/IAB action was performed for this host-only correction. Every
S05 RF and Arc09 VC remains open pending independent CRC and native execution.

Intake readback is at `/private/tmp/lykn-p09-s05-cc/iteration08-intake.md`,
SHA-256 `4011a2da180e18218132c26a5bd5f7fbd3f4ef7114690f9fbd8f602fef5d57de`.
