# S05 delivery tranche 01: independent CRC

## Frozen package and source applicability

- Assigned source home: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`, `HEAD` `291dd9f612d96d357a4247c6322f9f63f617d34d`, tree `83872ac8fa93e00908913d4edb718a7920a49911`; clean status when checked.
- Frozen staged package: `/private/tmp/lykn-p09-s05-stage.8LianYVy/candidate`; `candidate-tree.sha256` has 19 entries and `shasum -a 256 -c candidate-tree.sha256` reported all 19 OK. It includes the hidden 10-byte `.build-stamp` (SHA-256 `5ee8a4754349f5cb0d0846ad4fcb95e66235fe7636e7c51e35e89548fd805064`). I made no marker integrity claim beyond the hash listed in that manifest.
- The staged candidate is byte-identical to both my consumer workspace copy and the source home’s current `target/lykn/dist/htmx` (`diff -qr` returned no differences). The package descriptor is `@lykn/htmx`, with package exports limited to `.` → `./mod.js`; Deno `deno.json` exports `./mod.js`.
- Runtime/parser source-output binding is exact: staged `v4-runtime.js` SHA-256 `f12a63317fcc38cec2eddd5c3ac3f75dc844a9a9a977f62ca2cbb8e085f118b0`; staged `v4-triggers.js` SHA-256 `7d07c46145719f0a553d4248d80b4d591f54b228b268537815d5bbe76c9abf6d`. These match the independently reviewed normal compiler outputs under `target/lykn/build/htmx/` and the source review receipt.
- The separate classic bundle is `/private/tmp/lykn-p09-s05-stage.8LianYVy/classic.js`, SHA-256 `451b9fa5cea322cf59eab982b06bb5c639fc7940351747ec2d5b51727893a7af`. Static inspection confirmed an IIFE wrapper and no top-level `import`/`export` declarations. The retained actual bundler output reports six bundled modules and the experimental Deno bundle warning. I did not rerun the bundle.
- The retained bundle stdout is empty (SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`); stderr SHA-256 `036530d2061290322a548e987c1d54eab2bab4257ef079c206557fe20176003c`. The manifest file SHA-256 is `a06c10393218edf97b6321cb788a1ea0c9d61717c8b8b234a3b584ffb4aa1ba8`.
- Compiler binary used for my consumer compile: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn`, SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.
- Pinned Deno used for independent consumer execution: `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, version `2.9.6`, SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.

## Independent real workspace consumer

I copied the 19-file candidate unchanged to `/private/tmp/v4-a09-s05-delivery-crc/consumer/target/packages/htmx`, copied the retained Lykn consumer sources and workspace `deno.json`, and compiled each actual `.lykn` source with the assigned real compiler. All three compile commands exited 0, from cwd `/private/tmp/v4-a09-s05-delivery-crc/consumer`:

```text
/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn compile consumer.lykn -o target/lykn/consumer.js
/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn compile prestate.lykn -o target/lykn/prestate.js
/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn compile private-parser.lykn -o target/lykn/private-parser.js
```

The fresh-cache positive run used cwd `/private/tmp/v4-a09-s05-delivery-crc/consumer`, `DENO_DIR=/private/tmp/v4-a09-s05-delivery-crc/consumer-deno-dir`, and the exact argv:

```text
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --cached-only --frozen --lock ./consumer.lock --config ./deno.json ./target/lykn/consumer.js
```

It exited 0. The actual consumer output reports version `4.0.2`, default and named imports resolving to the same root, pre-import and post-import `document`/`window` both `undefined`, no global `htmx`, and neither `makeRequestQueue` nor `parseTriggerSpecs` on the public root.

The same exact argv with `./target/lykn/private-parser.js` in place of `consumer.js` exited 1 with Deno’s actual `Unknown export './v4-triggers.js' for '@lykn/htmx'` error; the package exposes only `.`. This confirms package-name resolution and the intended private subpath rejection against the copied staged package.

Retained independent logs are in `/private/tmp/v4-a09-s05-delivery-crc/`: each compile stdout/stderr is empty; positive run stdout SHA-256 `9a9ce1ee9d031665a1bda77eab039bbe7100115fc6ed6a20385662030e6be855`, stderr empty; private-subpath run stdout empty and stderr SHA-256 `64a9f3c13309938c913daa6aafc9f7b99e3d4819c38b40d7e2e2ec840ab5a354`. The manifest validation stdout SHA-256 is `48acd462a8742942a7bea5d7ba656e8fcff57308e677649ae192daa51bbbdf7f`; manifest stderr is empty.

## Limits and verdict

Neither `bundle.lock` nor `consumer.lock` materialized in the supplied or independent run roots despite the commands’ lock/frozen flags. I therefore make no lock digest, lock integrity, or lock reproducibility claim. The package’s `v4-runtime.d.ts` and `v4-triggers.d.ts` are JavaScript re-export stubs; this review does not establish complete TypeScript declarations, which remain within S09’s type/API ownership. The positive/negative consumer checks do not exercise browser startup or application behavior. They are delivery evidence only and close no RF row.
