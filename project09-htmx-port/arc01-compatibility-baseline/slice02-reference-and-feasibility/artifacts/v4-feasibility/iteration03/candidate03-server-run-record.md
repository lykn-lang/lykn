# HF-02 iteration03 candidate03 server record

## Frozen candidate

Source-workspace: `/private/tmp/lykn-p09-v4-s02-cc.iteration03.20261216/source-workspace`.
Manifest: `/private/tmp/lykn-p09-v4-s02-cc.iteration03.20261216/native-candidate03-manifest.sha256`,
SHA-256 `3dc132a761722f76e38c4c1c731f9a3b2820b582a2776951e65af98262f2163d`
(38 paths, all verified `OK`). No source/build/dist mutation occurred after
freeze. CRC reviewed this exact candidate as source-ready; its report SHA-256
is `d2316ab2f4ab4b3948bbba2cf1c671151032e27992406675260ef3fac73adb06`.

Source hashes: `fixture/native-interop.lykn`
`6bac298c92df4038b39b60d870cc4a83c17723a4f86f0dc09f6a66134b7280ef`;
`fixture/server.lykn`
`af7679fd3044ff10b6ef5d70ea25fbf204deb438b3a9b14d73a7fd136632fa9c`.
Built `native-interop.js` SHA-256
`2751d63923e97f0e98ead609160bd162def593435b7838b224a7f149fe2304cd`; built
`server.js` SHA-256
`a03d300a690b095d823b623f4313407e8a3035e83d317d129ec8891f246ba71e`. Staged
dist copies match those two build outputs.

## Server command

Before start, `lsof -nP -iTCP:8115 -sTCP:LISTEN` returned exit 1 with no
listener. From the exact source-workspace, started the following command with
the explicitly authorized narrow sandbox escalation:

```text
DENO_DIR=/private/tmp/lykn-p09-v4-s02-cc.iteration03.20261216/target/native-deno-cache /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --config ./project.json --allow-net=127.0.0.1:8115 --allow-read=/private/tmp/lykn-p09-v4-s02-cc.iteration03.20261216/source-workspace/target/lykn/build/htmx-fixture target/lykn/build/htmx-fixture/server.js
```

Deno printed `Listening on http://127.0.0.1:8115/`. Unified exec session is
`17691`; observed Deno PID is `75748`, bound only to `127.0.0.1:8115`. The
candidate-owned cache is
`/private/tmp/lykn-p09-v4-s02-cc.iteration03.20261216/target/native-deno-cache`.
No upstream dist permission was needed for HF-02. No broader Deno grants were
used.

## Browser ownership and current status

Root alone operates a fresh IAB tab at `http://127.0.0.1:8115/`. The page
reports `candidate=iteration03`, actual `visibilityState`/UA, and
`iteration03 handlers-ready` only after all four handlers are registered.
Root was instructed to run the references, bound callback, pending fetch abort,
then UTF-8 stream controls once each in that order; preserve actual request IDs,
client/server event records, statuses, timestamps and timeout/errors. Each
explicit wait has a 10-second boundary. On timeout, error or mismatch the case
stops as failed/inconclusive, with no retry in the tab. No browser action or
native outcome is claimed by CC in this record.

Root later confirmed capture of its primary browser packet before the server
was stopped. CC sent Ctrl-C to this owned session only; the actual exit was
130. Deno emitted its legacy warning that `request.signal` may abort on
successful responses and recommends handler-info `completed` or
`--unstable-no-legacy-abort`. No unstable flag was used. The warning means
`request.signal.aborted` cannot establish a transport disconnect; keep it
separate from actual client `AbortError` and the actual late-response attempt.
