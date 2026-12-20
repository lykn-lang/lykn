# S05 iteration16 author return

## Source and commit

- Assigned worktree: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`
- Branch: `codex/project09-arc09-core`
- Commit: `3c1bd9c1d904c55d940bf955ea144652cb0ca9f4`
- Parent: `29588dc997c2eb29ca05ddcd6209f3852ad8ae8f`
- Tree: `83f9a25487ce310e93786177b9ed7dedb720539f`
- `git status --short` after commit was empty. Commit contains only the eight authorized `trigger-timed-*` fixture paths. Both required contiguous co-author trailers are in the commit body.

| Source path | SHA-256 |
|---|---|
| `fixture/trigger-timed-server.lykn` | `80c6c193a7e3681b22ac297a5a7fde90f88cc9b976ea0e02ae16837675bc5ab7` |
| `fixture/trigger-timed-protocol.lykn` | `4c017c4fecd4f3e5422a46be38bf576119471f9c7c7abe128c96535edb0c58d9` |
| `fixture/trigger-timed-prelude.lykn` | `6670671997bea80207051158fa442b93474a81c207701522e7f3bb459d857e17` |
| `fixture/trigger-timed-host.lykn` | `5f43a41b6a28eeac1045ce9057a0adaad4b20f72d1e8489bf276f650ddf916c1` |
| `fixture/trigger-timed-index.html` | `e9a79d595da2de789989ed04660386be1d804a6d7d53f323e0f5eda7a8d8d566` |
| `fixture/trigger-timed-upstream-esm-entry.lykn` | `d744d74d75981710777687799e1d66cbe4563fc9f6f5662312c3d49d2cfb751d` |
| `fixture/trigger-timed-candidate-esm-entry.lykn` | `bf099e9454c8c317e3eb438a0a8f64c66a5c56155815d84a6824f83adab55af4` |
| `fixture/trigger-timed-classic-entry.lykn` | `083cacb16c213d34f269f926bc39976183cff580afdf15096e6323c8bcf783ec` |

## Toolchain and gates

Pinned compiler was the assigned `target/release/lykn` (SHA-256
`ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`). Deno
was `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno` (2.9.6, SHA-256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`). Final
focused inputs and outputs are retained under
`/private/tmp/lykn-p09-s05-timed-cc16/focused-final08/`.

Final source commands used the assigned example cwd:

```text
cwd=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host
PATH=/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin
DENO_DIR=/private/tmp/lykn-p09-s05-timed-cc16/focused-final08/deno-cache

/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn check fixture/trigger-timed-server.lykn fixture/trigger-timed-protocol.lykn fixture/trigger-timed-prelude.lykn fixture/trigger-timed-host.lykn fixture/trigger-timed-index.html fixture/trigger-timed-upstream-esm-entry.lykn fixture/trigger-timed-candidate-esm-entry.lykn fixture/trigger-timed-classic-entry.lykn
/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn lint fixture/trigger-timed-server.lykn fixture/trigger-timed-protocol.lykn fixture/trigger-timed-prelude.lykn fixture/trigger-timed-host.lykn fixture/trigger-timed-upstream-esm-entry.lykn fixture/trigger-timed-candidate-esm-entry.lykn fixture/trigger-timed-classic-entry.lykn
/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn build
```

All three commands exited `0`. `lykn check` includes all seven new Lykn files;
the HTML input was incidental and is not claimed as an HTML validator. Source
check/lint/build stdout and stderr are the `check.*`, `lint.*`, and `build.*`
files in `focused-final08/`.

Fresh emitted local Deno checks used the same Deno and DENO_DIR from cwd
`.../examples/htmx-v4-host`:

```text
/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno check target/lykn/build/htmx-v4-host/trigger-timed-server.js target/lykn/build/htmx-v4-host/trigger-timed-protocol.js target/lykn/build/htmx-v4-host/trigger-timed-prelude.js target/lykn/build/htmx-v4-host/trigger-timed-host.js target/lykn/build/htmx-v4-host/controls-reader.js
/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno lint target/lykn/build/htmx-v4-host/trigger-timed-server.js target/lykn/build/htmx-v4-host/trigger-timed-protocol.js target/lykn/build/htmx-v4-host/trigger-timed-prelude.js target/lykn/build/htmx-v4-host/trigger-timed-host.js target/lykn/build/htmx-v4-host/trigger-timed-upstream-esm-entry.js target/lykn/build/htmx-v4-host/trigger-timed-candidate-esm-entry.js target/lykn/build/htmx-v4-host/trigger-timed-classic-entry.js
```

Local Deno check exited `0`; scoped lint over the seven new emitted modules
exited `0` (`Checked 7 files`). A separate eight-file lint including unchanged
`controls-reader.js` exited `1` with four diagnostics only in that existing
reader: three unused `resolve` parameters and one unreachable return. Its raw
diagnostic is retained as `focused-final08/deno-lint.stderr`; no reader edit or
rule change was made. The emitted prelude has no `import` or `export` statement.

The real served graph check used a foreground server on the verified free
127.0.0.1:8180, then a fresh Deno cache and lock:

```text
cwd=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host
DENO_DIR=/private/tmp/lykn-p09-s05-timed-cc16/served-check04/server-cache
/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno run --allow-net=127.0.0.1:8180 --allow-read="/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/fixture/trigger-timed-index.html,/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-server.js,/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-prelude.js,/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-host.js,/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/controls-reader.js,/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-upstream-esm-entry.js,/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-candidate-esm-entry.js,/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-classic-entry.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/upstream/htmx.esm.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/upstream/htmx.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/candidate/mod.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/candidate/runtime.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/candidate/v4-runtime.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/candidate/v4-triggers.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/candidate/v4-hcon.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/candidate/v4-request-queue.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/classic.js" target/lykn/build/htmx-v4-host/trigger-timed-server.js 8180 /private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/upstream /private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/candidate /private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/classic.js
```

The server's `--allow-read` contained only the exact fixture HTML, server and
six other new emitted assets plus `controls-reader.js`, upstream `htmx.esm.js`
and `htmx.js`, candidate `mod.js`, `runtime.js`, `v4-runtime.js`,
`v4-triggers.js`, `v4-hcon.js`, `v4-request-queue.js`, and the frozen classic
IIFE. The successful server was PID 72192, owned exec session 20119. It was
stopped through that session (tool exit 130); subsequent `lsof` found no
listener. Server argv, raw logs, exact permission list, and before/live/after
listener receipts are under `served-check04/`.

```text
cwd=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host
DENO_DIR=/private/tmp/lykn-p09-s05-timed-cc16/served-check04/check-cache
/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno check --allow-import=127.0.0.1:8180 --lock=/private/tmp/lykn-p09-s05-timed-cc16/served-check04/entry.lock http://127.0.0.1:8180/assets/trigger-timed-upstream-esm-entry.js http://127.0.0.1:8180/assets/trigger-timed-candidate-esm-entry.js http://127.0.0.1:8180/assets/trigger-timed-classic-entry.js
```

The real served-entry graph check exited `0`, loading all three entries plus
upstream ESM, candidate module/runtime/v4 modules, host, and reader. This checks
module linkage/type-checking, not execution of browser programs.

## Normal emitted identities

| Emitted path | SHA-256 |
|---|---|
| `target/lykn/build/htmx-v4-host/trigger-timed-server.js` | `78c5acb8703c7ff1f8f36d7fe19b43abde282b36a225d03ac7558cfa83e16487` |
| `target/lykn/build/htmx-v4-host/trigger-timed-protocol.js` | `c495689cb97820f96603b99bd954d2cc940c4c4b55a70b6cc2ef82b863528aed` |
| `target/lykn/build/htmx-v4-host/trigger-timed-prelude.js` | `24e52e2b755693d44c9d363dfc215ea65358456a6e6d8993cf14f2e4874bc699` |
| `target/lykn/build/htmx-v4-host/trigger-timed-host.js` | `1724fb0c4d09e8e2cd8f6980838391e22b4951f42667b1ff2cbd3891144e439f` |
| `target/lykn/build/htmx-v4-host/trigger-timed-upstream-esm-entry.js` | `486c4b0934ab96d972b55a9ac007bde2e23f7203ca00f1529f3f07bbd1665de5` |
| `target/lykn/build/htmx-v4-host/trigger-timed-candidate-esm-entry.js` | `7f4b9389e74f2ede5793365ceaa355e7dbd7af446fa055c6d8b1a1bfd7574b3f` |
| `target/lykn/build/htmx-v4-host/trigger-timed-classic-entry.js` | `9e5c0f217741fc434a8f49d2b84a810d19c20dc843b491f618f4f27974939451` |

## Backend protocol and limits

The successful actual HTTP protocol result was not rerun after the final
host-only changes because server/protocol/index/reader inputs remained exact.
Its accepted component receipt is
`/private/tmp/s05-timed-load-backend-component-crc.md` (SHA-256
`816531c3...`, full exact receipt is retained by the parent). The complete
case/action/oracle author readback is
`/private/tmp/lykn-p09-s05-timed-cc16/actual-14-row-source-emission-ledger.md`
(SHA-256 `cc5ce097f51bc2a80749c9d628f065070c153dd08c8a6598de55767caf7f9ab7`).
It names all14 programs/29 planned positives and their source, markup, wire,
observer and expected DOM/counter predicates.

No IAB/browser action was performed by CC. The14-row map is author source/
emission evidence only. The full native browser matrix, independent review,
final S05 acceptance and remaining RF obligations stay open.
