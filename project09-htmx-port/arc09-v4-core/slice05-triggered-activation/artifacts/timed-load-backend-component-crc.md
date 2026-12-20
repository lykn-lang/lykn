# S05 timed backend component CRC

## Frozen inputs and post-build outputs

Read-only source identity observed in the assigned `codex/project09-arc09-core`
worktree:

- `fixture/trigger-timed-server.lykn` SHA-256 `80c6c193a7e3681b22ac297a5a7fde90f88cc9b976ea0e02ae16837675bc5ab7`
- `fixture/trigger-timed-protocol.lykn` SHA-256 `4c017c4fecd4f3e5422a46be38bf576119471f9c7c7abe128c96535edb0c58d9`
- `fixture/trigger-timed-index.html` SHA-256 `ac73213b370e0b7ef8edf27fe0d41d385c67e5e4a3b6ca8e82acff769a5dee0c`
- `fixture/controls-reader.lykn` SHA-256 `d892ed7f0d7e96a59b103a5346f9b407605f5486fc7458ae66d08b3e64370cf6`

After the ordinary example build, I re-hashed the server/protocol/reader outputs:

- `target/lykn/build/htmx-v4-host/trigger-timed-server.js` SHA-256 `78c5acb8703c7ff1f8f36d7fe19b43abde282b36a225d03ac7558cfa83e16487`
- `target/lykn/build/htmx-v4-host/trigger-timed-protocol.js` SHA-256 `c495689cb97820f96603b99bd954d2cc940c4c4b55a70b6cc2ef82b863528aed`
- `target/lykn/build/htmx-v4-host/controls-reader.js` SHA-256 `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554`

These equal the inputs used by the successful backend protocol attempt. The
HTML and reader identities also remained at the listed hashes.

## Gate and run evidence read

Actual retained retry inputs are under `/private/tmp/lykn-p09-s05-timed-cc16/backend-retry01/`.
The source check, source lint, focused compile, emitted Deno check/lint, and
protocol client exit files (`check02.exit`, `lint02.exit`, `compile.exit`,
`deno-check.exit`, `deno-lint.exit`, `client02.exit`) each contain exit `0`.
The compiler stderr is retained and contains unused-binding warnings; Deno lint
stderr records `Checked 1 file` and no lint findings. The ordinary example
build is separately reported exit 0 by CC; its post-build output identities
were rechecked above.

The successful actual loopback protocol retry is the `client02` capture. Its
stdout is 6,071 bytes, stderr is empty, and exit is 0. The actual protocol result
summary `/private/tmp/lykn-p09-s05-timed-cc16/protocol-results.json` is 2,383
bytes, SHA-256 `02a72f0cb680d596bb303d1bf7094c0fcadc03e6bf445ec26a811445000812ef`.
It records 14 case runs and the expected per-case arrival/app vectors totaling
29 planned positive apps. The backend also accepted and retired one held
failure-probe app, so the final actual health body is
`{"attempts":42,"arrivals":30,"controls":48,"runs":16}`.
The baseline health body is all-zero. Both were captured as status 200.

The retained negative output records nine bad app requests as 422; unknown
nonstatic route 404; conflicting and used page registrations 409; and malformed
advance 400. For each real held case, the client checks a future app attempt
while held (422), wrong nonce/run/ordinal/stage (409), the matching ordinal-0
release and full echoed ACK, and repeated release (409). The explicit failure
probe holds a real poll-swap app, accepts one failure-retirement ACK, observes
its app response as 503 with the literal body, then observes repeated failure
409 and terminal state with one retirement and no held ordinal/waiter/timer.
The two held cases contribute two rejected future app attempts; the final
attempt/arrival counts reconcile to 42/30.

The actual native full-receipts response was captured at the protocol cutoff in
`backend-retry01/full-archive.{status,headers,body}`: status 200, JSON response,
47,298-byte body, SHA-256
`252ca1a58d29f4c5a311804eb78a8768617e3de3f4253989e2aae25d996004a3`.
The captured final health response is status 200 with the final counters above.
The full archive capture is kept separate from bounded live views; no new full
ledger parser or read-limit change was used. This receipt does not claim
independent prefix-checker execution.

## Earlier failed attempt and limits

The first protocol attempt failed at the grouped bad-header assertion. Static
source/emission inspection identified the exact defect: the Lykn object key
`:X-S05-Event` emitted as `XS05Event`, leaving the intended `X-S05-Event`
header unchanged. The corrected protocol uses a literal `Accept: text/plain`
override as its bad-header case and validates the rejection. The initial
failure is preserved in `backend-gates/protocol-client.stderr` and its
corresponding original check state is not replaced by the retry.

No original app/server ledger was captured for that first failed attempt. The
post-failure probes returned HTTP 000; therefore no original bad-header status
or receipt counts are claimed. The earlier Deno session was observed live with
no listener at one poll, then an owned Ctrl-C returned 130; the cause of that
observation is unknown. It is not described as an observed server exit or
ledger state.

This is a bounded backend component result only. It is not a frozen integrated
candidate review, browser/native trigger evidence, a four-mode result, or S05
acceptance. The host/prelude/entries and remaining native/package/docs/final
obligations remain open.
