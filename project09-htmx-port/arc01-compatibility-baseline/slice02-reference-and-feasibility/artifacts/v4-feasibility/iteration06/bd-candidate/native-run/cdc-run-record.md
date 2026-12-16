# D06 scoped native operations record

Date: 2026-12-16. Root exclusively operated IAB; CDC ran the owned native server,
archived receipts and checked bytes/inventory. CRC guard e06606e5 explicitly
permitted these positive observations with independent ErrorEvent/console gates.
Full D terminal-predicate acceptance remained open, not waived by this release.

Working directory:
`/private/tmp/lykn-p09-v4-s02-bd.iteration06.20261216/source-workspace`.
Actual argv:

```text
env DENO_DIR=/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/delivery06-positive/deno-cache /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --config=fixture/deno.json --lock=/private/tmp/lykn-p09-v4-s02-cdc-runs.20261216/delivery06-positive/deno.lock --allow-net=127.0.0.1:8115 --allow-read=target/lykn/build/htmx-fixture,/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist target/lykn/build/htmx-fixture/delivery-server.js
```

Port preflight found no listener. Authorized escalated native start gave
Listening on http://127.0.0.1:8115/, owned session 6052. Source/config/build/dist
and original author external metadata were never written. The runtime used a
separate owned lock copied from the declared historical fixture lock.

Root used fresh visible Chrome158 IAB tabs 127/129/131, one Start click each:
classic run 73cc35c5-84f3-4ddd-9665-a0600bfcb9cf;
negative run 342c3ad0-2dec-4b14-8a6e-dd368a6d75ad;
ESM run 8a2c344a-2fab-4077-9f56-11a8ce083f80.
All three have matching real action/receipt/cleanup-before-ACK observations.
Classic/ESM errorEvents and console errors were empty. Negative had exactly
one actual early upstream SSE ReferenceError before core recovery, with no later
native or unexpected console errors. Root checked actual final target text and
ESM temporary node absence independently. See the original aggregate receipt,
not this operational summary, for actual trace/DOM/header evidence.

After each mode, native curl GET of /delivery/receipts used
`--fail --silent --show-error --max-time 10 --output <retained-file>`, exit 0.
Server readback counts actions only: the three raw files contain 1, 2 and 3
actual actions and matching receipts. GET readback does not increment this
action sequence. There was no extra native action or receipt POST, reload or
retry. Each browser helper has its source-recorded five-second bound (plus
second abort-settlement bound where applicable); no stalled-body test occurred.

After final archive, Ctrl-C stopped session 6052, actual tool exit 1. Port 8115
was free. All 99 candidate hashes verified before and after, matching check-log
SHA-256 de949cf1a90528a2df4e7b3fd63f69ad0cc0a78c92498b4669ae8ded8b15ba63.
All 45 original record hashes likewise verified, matching check-log SHA-256
3719ed7f14eb680af9dcfe0c8662e0ea3f4f929e5603113983a5103dede6c10e.
Full workspace inventories compared equal, SHA-256
99aed9431aa9e53756309b0a23e99d4e16cca9e06985949e9c471301009f6543,
matching the author's 99-file inventory. Explicit external metadata prevented
the earlier A/C05 post-freeze lock addition mechanism; no Deno HTTP check ran.

The separate archive round trip verified all 99 original source/output hashes.
It preserves bytes and does not rerun a compiler. Independent runtime report
d238ba31 qualifies all three native positives and keeps the source terminal
ErrorEvent gap open. B was never started; failed C remains separate. No source
repair, sixth refinement, HF/HB closure, integration or publication occurred.
