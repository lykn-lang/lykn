# S05 iteration13 E4 capture-order stop CRC

## Native observation boundary

Root's upstream ESM stop primary is
`/private/tmp/lykn-p09-s05-ordinary-run07.DrH4sP92/upstream-esm/root-native-stop.md`,
SHA-256 `4d7073828e20efc40e872fcabf372ab4034c2dc6ff0d3da813e3339074bf6093`.
R01–R11 reached their terminal PASS, with app attempts/arrivals through23/23.
In R12, root performed three trusted clicks in order: `e4-first-loser` had no
request configuration; the first winner configured one GET and returned200;
the later `e4-second-winner` had no new request configuration. Validate then
failed with the E4 capture-order/once message and recorded one terminal-failure
retirement. R12 totals were24 attempts/24 accepted,51 controls,12 runs; the
strict prefix advanced23→24. R13/R14 and all other modes were unrun.

The primary explicitly says the private six phase records and private
15-record array length were not printed or inspected. The observed three
trusted actions and one app response are native evidence. Per-record event
phase/order and the15 length remain static fixture predicates; this CRC does
not relabel them as native observations.

## Exact producer/consumer mismatch

The unchanged normal served host is
`c58d10e38a1bf54d5061da808996fd565239932c95950193ad47f7ec548639ae`, matching
root07's copy. Producer source records the first peer capture at
`trigger-host.lykn:328` with node label `e4-first`, and first peer bubble at
`:349` with label `e4-first-bubble`. The six winner consumer fields are read
from indices5–10 at `:1149–1154`. The phase-3 peer-bubble consumer at `:1163`
expects node label `e4-first`, the same label the producer uses for phase1
capture. The correct producer label for that phase-3 row is
`e4-first-bubble`. All other five winner labels/phases match the corresponding
producer registrations, and the aggregate length remains15.

The normal emission preserves the same two labels and mismatch at
`trigger-host.js:397` (producer) and `:1268` (consumer). No runtime, product,
server, protocol or markup change is implicated.

## Pinned capture/once contract and bounded proposal

In the exact pinned upstream b3ad39a9 source, the `from:.e4-peer` elements
are resolved at `src/htmx.js:754–756`; the `target:.winner` guard returns for
nonmatching targets at `:808`; a matching `once` handler removes its actual
listener records at `:771–772`; listener registration passes the capture
option at `:858–860`. The real template at `trigger-index.html:75` declares
`click once from:.e4-peer target:.winner capture`. These contracts explain the
intended control: a losing first-peer target does not consume once; the first
matching winner causes the sole request/removal; a later peer produces no
second configuration. Root's trusted-click/request observations agree with
that behavior. Static labels remain separate from those native observations.

The only source-supported prospective correction is the existing consumer
label at `trigger-host.lykn:1163` from `e4-first` to `e4-first-bubble`.
Preserve the phase3 check, indices5–10, total15, three real clicks, one
accepted request, one-config once behavior and all other case assertions.
No code edit, native action, test replay or new implementation authority is
included in this review.
