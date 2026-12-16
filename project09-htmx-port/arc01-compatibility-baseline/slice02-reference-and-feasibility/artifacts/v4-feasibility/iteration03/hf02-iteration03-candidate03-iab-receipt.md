# HF-02 iteration03 candidate03 in-app browser receipt

Observed 2026-12-16 America/Chicago by the browser operator. The independent
source-ready handoff identified the exact 38-entry served manifest SHA-256
`3dc132a761722f76e38c4c1c731f9a3b2820b582a2776951e65af98262f2163d`.
Served Lykn compiler output hashes were
`2751d63923e97f0e98ead609160bd162def593435b7838b224a7f149fe2304cd`
for the browser module and
`a03d300a690b095d823b623f4313407e8a3035e83d317d129ec8891f246ba71e`
for the real loopback server, as supplied in the handoff.

Fresh IAB scratch tab 109, `http://127.0.0.1:8115/`, displayed
`candidate=iteration03`, `visibilityState=visible` and
`iteration03 handlers-ready`. Actual user agent:
`Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36`.
The browser operator invoked each of the four controls once in this order.
There was no refresh or repeated click.

## Live host references

**Run references and mutation** returned request
`4cca3c29-6cc8-4be3-a8bf-646b593efe46`. Browser `#trace` reported
`sameHeaders=true`, `sameForm=true`, `originalHeader=changed`,
`originalForm=changed`. Client sequence 1 recorded mutation at
1797440788768. Sequence 2 recorded HTTP 200 with both changed values at
1797440788777.

The direct server receipt recorded POST `/interop/references` sequence 5
at 1797440788770, then `references-received` sequence 6 at 1797440788773
with `xInterop=changed`, `probe=changed`, followed by HTTP 200 sequence 7.

## Native callback binding and removal

**Run bound callback** returned:

```json
{"case":"callback","requestId":"621fcd32-8439-4549-8770-74c9208bf461","calls":1,"callsAfterFirstClick":1,"callsAfterRemove":1,"sameHandlerRemoved":true,"wrapperRemoved":true,"childRemoved":true,"cleanupErrors":[],"events":[{"requestId":"621fcd32-8439-4549-8770-74c9208bf461","sequence":1,"timestamp":1797440793685,"currentTarget":"interop-wrapper","target":"interop-child"}]}
```

This was a browser-only callback and removal check, with no separate server
operation claimed for it.

## Held Fetch abort across the caller boundary

**Run pending fetch abort** returned
`3dc04dd9-dcec-4870-9d85-a616f822d9f9` and trace
`["reject:AbortError","finally","after-await"]`. Client sequence 3 confirmed
handler entry and sequence 4 recorded the abort trace at 1797440799864.
Client sequence 5 recorded gate release HTTP 204 at 1797440799867.
The distinct child helper and awaited caller were checked by CRC in the
source-ready review. The browser transcript alone supplies the actual order.

| Server sequence | Epoch ms | Actual held-request record |
| --- | --- | --- |
| 8 | 1797440799855 | GET `/interop/held` |
| 9 | 1797440799855 | `held-entry`, status withheld |
| 10–11 | 1797440799856 | GET `/interop/held-seen`, entered true, HTTP 200 |
| 12–13 | 1797440799865 | POST `/interop/held-seen`, gate release HTTP 204 |
| 14–15 | 1797440799866 | Late response attempt, gate released, `clientDisconnected=false`, response attempt HTTP 200 |

The rejection occurred with headers withheld. The false server signal at
the late attempt is recorded separately. There is no transport-disconnect
claim or claim that the late response reached the aborted browser fetch.

## Actual split UTF-8 reads, ACK and reader lock

**Run UTF-8 stream** returned:

```json
{"case":"stream","requestId":"eaabd153-ab49-4c7e-ae88-89ba50f7e256","success":true,"chunks":[[195],[169]],"decoded":["","é"],"decodedCodePoint":233,"final":"","lockedBefore":false,"lockedAfterAcquire":true,"lockedAfterRelease":false,"cleanupErrors":[],"trace":["ack:first-read:C3","read:second:A9"]}
```

| Source | Sequence | Epoch ms | Observable |
| --- | --- | --- | --- |
| Server | 19–20 | 1797440805924 | GET `/interop/utf8`, response opened HTTP 200 |
| Server | 21 | 1797440805925 | First write `[195]` |
| Browser | 6 | 1797440805935 | First actual read `[195]`, decoder produced empty text, locked true |
| Server | 22–23 | 1797440805936 | Actual POST `/interop/ack-first`, accepted HTTP 204 |
| Server | 24 | 1797440805936 | Second write `[169]` after ACK |
| Browser | 7 | 1797440805936 | Second actual read `[169]`, decoder produced U+00E9, locked true |

The ACK gate and server sequence establish the two-write order even where
wall-clock timestamps share a millisecond. Client bytes and reader-lock
changes were observed directly. No input bytes were simulated.

After all four results, separate IAB scratch tab 110 fetched the native
`http://127.0.0.1:8115/interop/receipts` and showed the four-specimen run's
server events through `lastSequence=30` (including that read). Its
reference, abort and stream IDs matched the browser rows. The browser
operator then released session 17691 to its owner for normal stop.
