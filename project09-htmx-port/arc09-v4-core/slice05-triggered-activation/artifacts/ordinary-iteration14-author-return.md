# Iteration14 author return

## Source and commit

- Commit `62a7f808a2fdba12f5169fbc57071c6e9ca48589`, parent `82eb5c2f980b84b47c85ca4801a0cb6b8f1ba927`, tree `9e65ebe2edd8c472a682fed653d821b287a0217f`; clean branch `codex/project09-arc09-core` after commit.
- Only changed path: `examples/htmx-v4-host/fixture/trigger-host.lykn`, SHA-256 `4d7f7ad514abb6763c5d57c6e19382e5438192795c953007b3f39ba4ed1ddb3c`.
- Normal output `examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-host.js`, SHA-256 `bc3272db6833014d062513f5d8cdcf3605d352a7797572755bb07ce5bef8893c`. Diff against root07 host normal output was one consumer literal at peer-bubble index9, `e4-first` to `e4-first-bubble`; the native capture expectation and producer were unchanged. `diff -u` exit 1 is expected for the one-line difference.
- Served HTML stayed `3ea253296aa93468c971c345b841c5a6598ac4df2bf44d7149a720346c91c9f6`, equal to root07 copy. Iteration13 inputs unchanged: server source `9fd4367cbaab1a68657f82ca6752549283ed426217027efc8811655ef0b79fc1`; protocol source `d8006b5d7f4dda5845daa5a67eacd0bb57b3b0509c643b3d82e68bd7a18eaab9`; emitted server `539f02a5fec36a9fb7f285be92aab5e905c74c9ccfa94c0a826291093794205e`; emitted protocol `35c26018a8fda690e7ce0c7642ba36d71f8cad513a9a3f92d42a87598a783c18`; controls reader `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554`. No protocol rerun.

## Actual focused commands and results

Pinned CLI `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn` SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`. Deno `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno` SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`. Gate PATH was `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin`; `DENO_DIR=/private/tmp/lykn-p09-s05-cc-iteration14/deno-dir`. Numeric exits below are from the actual exec tool returns; separate `.exit` files were not written.

1. CWD `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`: pinned CLI `check examples/htmx-v4-host/fixture/trigger-host.lykn`, exit 0. Raw output: `host-check.stdout` / `host-check.stderr`.
2. Same CWD and environment: pinned CLI `lint examples/htmx-v4-host/fixture/trigger-host.lykn`, exit 0, no findings. Raw output: `host-lint.stdout` / `host-lint.stderr`.
3. CWD `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host`: pinned CLI `build`, exit 0, built `target/lykn/build/htmx-v4-host/`. Raw output: `host-build.stdout` / `host-build.stderr`. The build used the narrow authorized escalation for ignored example target writes.
4. Same example CWD/environment: pinned Deno `lint target/lykn/build/htmx-v4-host/trigger-host.js`, exit 0 (`Checked 1 file`). Raw output: `emitted-host-lint.stdout` / `.stderr`.
5. Same example CWD/environment: pinned Deno `check target/lykn/build/htmx-v4-host/trigger-host.js`, exit 0. Raw output: `emitted-host-check.stdout` / `.stderr`.
6. `git diff --check -- examples/htmx-v4-host/fixture/trigger-host.lykn` returned no findings. Final status was clean after the single-path commit.

## Intake

Prompt/current plan/ledger and three named iteration13 artifacts, source spans, normal emission, Lykn skill and anti-pattern guide, and relevant framework/testing guidance are recorded in `intake-readback.md` SHA-256 `dd2f9723a432a342c3429578058e158172196ee225395213df6ca71b6ee2a10a`. No author native action or protocol replay occurred. Root retains exclusive IAB ownership.
