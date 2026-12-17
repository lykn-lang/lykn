# Slice02 served guard independent CRC

Date: 2026-12-17. Read-only review of root's served candidate. No server lifecycle, app/action stimulus, unknown path, source, staged-tree, or canonical edits.

## Exact candidate and inventory

- Source branch/HEAD: `codex/project09-arc09-core` / `15d0c8114b6590bee7bac668f7650683db3014f1`, clean status.
- Served root: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/lykn/arc09-s02/served-root-01`.
- Relative manifest SHA-256: `8d566c25342034876cd53c17414cb6e5a5da739620fba2f4939928f0f6c78fba`; independent `shasum -c` from served-root cwd passed all 27 files. Actual directory has 27 files.
- Archive SHA-256: `/private/tmp/lykn-p09-s02-served-root-02.tar.gz` `1a5971d0db11cd014eaa751620c7eae4d29b73818563c85ac0b478a181ef513c` (35 tar entries including directories).
- Compiler SHA `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`; Deno SHA `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71` / 2.9.6; esbuild 0.25.5 SHA `58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`.

## Live read-only guard

The initial 14 static asset GETs in default sandbox failed to connect (all `curl` HTTP 000); these attempts did not reach the service. The parent explicitly authorized a narrow escalated read-only check. From the already-running listener PID 18503, all 14 known JS routes returned HTTP 200 with `text/javascript; charset=utf-8`; for each route, the fetched body passed `cmp` against its exact corresponding served-root file. The routes were six `/assets/*.js` fixture entries, six `/candidate/*.js` assets, and two `/upstream/htmx*.js` files. `/health` returned 200 `text/plain; charset=utf-8`.

Using only existing runId `471d84c6-c3b1-4ce1-907a-801b341a44c1`, `/baseline` returned 200, ready true, default profile, cutoff 0 and application count 0. `/receipts` returned 200 with application count 0, empty entries/completions/acks and empty held-partial receipt map; this remained true after my requests. `lsof` showed PID 18503 listening on exactly `127.0.0.1:8139`; its cwd is the served root. I did not change its process or state beyond static GETs and the same existing-run baseline/receipt reads.

## Gate provenance and lock incident

- Accepted source HEAD is the input recorded by build/dist/example-build logs. `make check` exit 0; retained log SHA-256 `317a17c0e9a48069e6a963a9c8c4aa862e5aaabf523c2702456d7c972e70769c`.
- `lykn build`, `lykn dist`, classic bundle, example build, cold ESM import test, and served parser exit records report exit 0. Cold import is 1/1. Pinned esbuild served parser exit 0; its exact 16 input hashes are retained in `served-parser-02.input-sha256`.
- Staged ESM consumer log reports exit 0 and one passing cold-import test; staged `deno info` log records 39 dependencies including the staged local module graph. However, after staged test/bundle/info, a retained Deno lock snapshot was found with hash `e3778db6b051c820896dcbe04a78b97792c3bda322ab47507e8d745fe685a8e4`; its diff SHA `3196a067d8966e1da8170cc1b4195a0bdc43061208ba4ee89f34b14793cffdce` shows dropped unrelated workspace JSR entries, `@std/internal` 1.0.12→1.0.14, npm esbuild/acorn entries, and workspace package links. The initial lock before validation and current committed/worktree lock both hash to `89a16852b41ef458c283c0ec88d49f82b9a158f61f9c88df9d83692754afc8dc`; worktree status is clean. The exact first mutating command and lock value at staged-test time are unknown because there are no per-command post-lock snapshots; staged test and `deno info` used `--lock=deno.lock`. Preserve staged consumer's author-run pass with this lock-input caveat; it is not a cleanly attributable frozen-lock reproduction. No staged lock is part of the served root or current HTTP asset graph, and the current source lock is restored.

## Disposition

The served root and route guard are independently ready for the root's upstream-ESM first native packet. No S2 acceptance is inferred. The staged-consumer proof retains the lock provenance caveat above; it does not block this exact served-byte guard. Full `make check` and asset-parser evidence are independently inspectable and passed; live browser behavior and all four-mode/profile outcomes remain pending the exclusive IAB operator.
