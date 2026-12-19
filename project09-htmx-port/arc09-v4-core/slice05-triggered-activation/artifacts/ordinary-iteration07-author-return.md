# S05 iteration07 author return

## Frozen correction

- Commit: `01b69815a4f0d65630758f0408fbfefb7785fbe9`.
- Tree: `2ac6191c1d55ab15ef6234fb8971355c1b56dc88`.
- Parent: `e100293ea374a1b34d21d26deb013e0280816f5f`.
- Commit changes only `examples/htmx-v4-host/fixture/trigger-host.lykn`.
- Post-commit status was clean on `codex/project09-arc09-core`.
- Source SHA-256: `243fd7d1e64a7999da3be98720f4b994a64d24ad5d622c1db7199168834b866a`.
- Normal emitted host SHA-256:
  `d55fd4f42a23c0ae2cbff2f60a4d647c1b2a4f5b53a6eaaa61690de3c7a7248d`.
- The exact normal emitted preimage was copied before rebuilding to
  `trigger-host-pre07.js`, SHA-256
  `30c74c397f0ecf50c50f867b5bcc290501a9b1bab4e0dcd8ec7452850e2ae873`.
- The changed predicate now requires two app attempts/arrivals, two E2 config
  events, three actual `keydown` events and two actual `blur` events. Its error
  identifies unchanged-value Tab/blur quiet suppression. Normal output shows
  E3, L3 and the terminal failure/PASS guards following the E2 branch.

## Pinned tools and source gates

Pinned CLI is
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn`,
SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.
Source-gate environment was
`PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/usr/bin:/bin:/usr/sbin:/sbin`
and `DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir`.

1. Exit 0. CWD was the assigned source root. Actual command:
   `env PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir ./target/release/lykn check examples/htmx-v4-host/fixture/trigger-host.lykn`
   It reported one Lykn file OK. Raw stdout/stderr are
   `check-iteration07.stdout` (empty, SHA-256
   `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`) and
   `check-iteration07.stderr` (SHA-256
   `d171065d954c541dc8c9936bbce6eb5f9b5f8b2f20ffb4e652a7181ada155dbc`).
2. Exit 0, same CWD and environment. Actual command:
   `env PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir ./target/release/lykn lint examples/htmx-v4-host/fixture/trigger-host.lykn`
   It reported no findings in one file. Raw logs are
   `lint-iteration07.stdout` (empty, SHA-256
   `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`) and
   `lint-iteration07.stderr` (SHA-256
   `75c8793eca1a1530a843c07e80685556060d68a2b98791dcc64f5dc8ebbd76c5`).
3. The first normal build attempt exited 1 because the sandbox denied writing
   ignored `target/lykn/build/htmx-v4-host/trigger-host.js`. The original command
   ran in `examples/htmx-v4-host` with the same PATH/DENO_DIR and pinned
   absolute CLI, writing `build-iteration07.stdout` (empty, SHA-256
   `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`) and
   `build-iteration07.stderr` (SHA-256
   `e03d155e28581e2a75ce618665b0c4acee4d007c33e3abe1b3778b7a88e40334`).
   The same direct build command was rerun with narrowly scoped write
   escalation and exited 0:
   `env PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir /Users/oubiwann/Library/Application\ Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn build`
   CWD was the assigned `examples/htmx-v4-host` directory. Raw logs are
   `build-iteration07-escalated.stdout` (empty, SHA-256
   `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`) and
   `build-iteration07-escalated.stderr` (SHA-256
   `136812b36e7885101be2d8e5db72f7799eeb8996480043ba6a0121253a34861c`).

## Affected emitted checks

Pinned Deno is `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, Deno 2.9.6,
SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
These direct Deno commands ran at the assigned source root without PATH or
DENO_DIR overrides.

- Exit 0: `deno lint` on emitted `trigger-host.js`. Raw
  `emitted-lint-iteration07.stdout` is empty, SHA-256
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
  Stderr `emitted-lint-iteration07.stderr` says `Checked 1 file`, SHA-256
  `2575a1b59e90591280fb03b5c22f783810b1dde862cd5891b5cfc9282a8f77c7`.
- Exit 0: `deno check` on emitted `trigger-host.js` and its actual local
  controls-reader import. Both output streams are empty. Their raw files are
  `emitted-check-iteration07.stdout/.stderr`.
- Exit 0: grammar/module parse through the actual two-module emitted host and
  controls-reader chain:
  `deno bundle --no-check --platform browser --output /private/tmp/lykn-p09-s05-cc/trigger-host-grammar-iteration07.js examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-host.js`.
  Stdout is empty. Stderr retains the experimental-bundler warning and
  `Bundled 2 modules`, SHA-256
  `4b92810010ac218cf87da3aa775ab707833533b577083c691f1b994afe615550`.
  Grammar output SHA-256 is
  `297acf07495d212be97d3f8ebec7092cd4a03cd07c513d1e474bda61e37a5a8d`.

## Unchanged inputs and native scope

Normal emitted backend hashes remain exact: server
`9fa5538e5bf4be182568577b6a36fa0325bfebff2a02acb7cf5039cd27bda76a`, protocol
`b9f1f12a916897811655b8d4c174a5733122eb1511e08cfd97d407eb6873f430`, and
controls-reader `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554`.
The seven other fixture source paths remain unchanged by the exact one-path
commit. The backend protocol11 proof therefore retains exact server, protocol,
index and reader applicability. No backend protocol, product/package, full
suite or browser/IAB action was repeated or claimed.

Corrected operator packet is
`/private/tmp/lykn-p09-s05-cc/ordinary-operator-packet03.md`, SHA-256
`d7cfcfbe30f5f369beb4737b7f9e9269886d4a9cf822e48e99053e0056b6b8e8`.
It preserves packet02's E1/G2/L3 corrections and records the approved E2
pointer blur, delayed settlement, unchanged-value Tab blur and measured quiet
proof. Packet02 remains unchanged, SHA-256
`7653b08d90479f48944d6c4883dc089281c5881cfcfdec6cf5bc5c595ae7ee98`.
Intake record: `iteration07-intake.md`, SHA-256
`747af5118097c10047d1a722733d647e685744258d7f52c8e0211c7bab68f9fc`.

This author return does not close any RF or VC. Independent CRC review and all
native browser execution remain pending.
