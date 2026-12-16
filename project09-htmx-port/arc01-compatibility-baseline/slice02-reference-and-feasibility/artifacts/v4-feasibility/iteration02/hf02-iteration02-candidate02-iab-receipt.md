# HF-02 iteration02 candidate02 in-app browser receipt

Observed 2026-12-16 America/Chicago by the browser operator. Each of the
three authorized controls was clicked once, in the sequence below.

- Exact served candidate manifest:
  `8f57fcc0a4c78536f9460785da9af05d5a4c74a55cacf233d7d86e8ab5c374f6`
  (35 entries), supplied by CDC. It identifies the isolated
  `source-workspace-candidate02` output from the approved compiler and
  the real Deno loopback server.
- Fresh scratch tab 107, `http://127.0.0.1:8115/`. Page reported
  `candidate=iteration02`, `visibilityState=visible` and
  `iteration02 handlers-ready`. User agent: `Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36`.
- A separate in-app scratch tab 108 read `/interop/receipts` and returned
  the same correlated server events, with `lastSequence=21` after the
  read. No refresh or repeat click was made. The UTF-8 control was not
  clicked under this candidate.

## Live host references

The visible `#trace` after **Run references and mutation** showed:

```json
{"case":"references","requestId":"e192792e-50f0-4841-b71a-50b7bd18ce3f","identity":{"sameHeaders":true,"sameForm":true},"originalHeader":"changed","originalForm":"changed","server":{"method":"POST","route":"/interop/references","xInterop":"changed","probe":"changed"},"clientEvents":[{"requestId":"e192792e-50f0-4841-b71a-50b7bd18ce3f","stage":"references:mutated","sequence":1,"timestamp":1797439232643,"detail":{"sameHeaders":true,"sameForm":true}},{"requestId":"e192792e-50f0-4841-b71a-50b7bd18ce3f","stage":"references:response","sequence":2,"timestamp":1797439232648,"detail":{"status":200,"header":"changed","form":"changed"}}]}
```

The direct server receipt for this request recorded sequence 5 POST
`/interop/references` at 1797439232645, sequence 6 `references-received`
at 1797439232647 with `xInterop=changed` and `probe=changed`, and sequence 7
HTTP 200 at 1797439232647.

## Bound callback and removal

The visible `#trace` after **Run bound callback** showed:

```json
{"case":"callback","requestId":"1cb09cfb-4242-448f-bedb-45c24c641d2c","calls":1,"callsAfterFirstClick":1,"callsAfterRemove":1,"sameHandlerRemoved":true,"wrapperRemoved":true,"childRemoved":true,"cleanupErrors":[],"events":[{"requestId":"1cb09cfb-4242-448f-bedb-45c24c641d2c","sequence":1,"timestamp":1797439238890,"currentTarget":"interop-wrapper","target":"interop-child"}]}
```

## Pending fetch abort and finalization

**Run pending fetch abort** showed request ID
`a8885e43-6712-47a8-9ba7-a604a9972d9d`. Its trace was exactly
`["reject:AbortError","finally","after-await"]`. Client event sequence 3
reported `held-entry-confirmation` at 1797439243335, sequence 4 recorded that
abort trace at 1797439243335, and sequence 5 recorded `cleanup:gate-released`
at 1797439243337 with status 204.

| Server sequence | Timestamp (epoch ms) | Actual record for the same request |
| --- | --- | --- |
| 8 | 1797439243324 | GET `/interop/held` |
| 9 | 1797439243324 | `held-entry`, status `withheld` |
| 10 | 1797439243324 | GET `/interop/held-seen` |
| 11 | 1797439243324 | `held-entry-poll`, entered true, status 200 |
| 12 | 1797439243336 | POST `/interop/held-seen` |
| 13 | 1797439243336 | `held-gate-release`, status 204 |
| 14 | 1797439243336 | `held-late-response-attempt`, gate released, `clientDisconnected=false` |
| 15 | 1797439243336 | response attempt, status 200 |

The browser saw rejection before release while response headers were held.
The server explicitly reported `clientDisconnected=false` at the late
attempt. This receipt makes no server transport-disconnect claim.
