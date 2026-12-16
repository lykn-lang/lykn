# CDC native operations record

Date: 2026-12-16. Browser owner: root `/root`; CDC performed only native server,
archive and read-only filesystem/hash operations. No browser actions by CDC.

Working directory:
`/private/tmp/lykn-p09-v4-s02-delivery.20261216/source-workspace`.

Actual successful server argv:

```text
env DENO_DIR=/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/delivery-initial/deno-cache /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --config ./project.json --lock=/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/delivery-initial/deno.lock --allow-net=127.0.0.1:8115 --allow-read=/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist,/private/tmp/lykn-p09-v4-s02-delivery.20261216/source-workspace/target/lykn/build/htmx-fixture target/lykn/build/htmx-fixture/delivery-server.js
```

Port preflight had no listener. Same command under default sandbox failed bind
with PermissionDenied; authorized native escalation started session19382 with
Listening on http://127.0.0.1:8115/. No flags or fixture bytes changed to bypass
a program gate. After the three operator runs, direct native curl GETs with
`--fail --silent --show-error --max-time 10` archived /delivery/receipts to the
three retained JSON files, exit0 each. There were no native client stimuli for
action/receipt POST. The server's action/receipt readback does not increment its
action sequence on GET, unlike the earlier stream fixture's global request log.

Original119 hash-check logs before/after have equal SHA-256
11169b6be8026747af37e6c7d70932801f5b07d169872285333d5fc40c8feaed;
full source-workspace file inventory before/after SHA-256
f7330fa9eba4a7d2634d7855a063fe038d5d4b228dc6f794914ef45723ed93c2,
cmp exit0. No Deno HTTP check was run against D, avoiding unowned metadata.
The generated output archive is evidence; original emitted hashes remain the
source of byte identity. Stop was Ctrl-C, actual tool exit1. No acceptance is
inferred from process exit or an uncaptured shutdown cause.
