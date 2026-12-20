# S05 iteration13 CRC readiness

## Final source and root binding

Independent review is clear for source commit
`82eb5c2f980b84b47c85ca4801a0cb6b8f1ba927`, tree
`d9579dba2df87047d51315ada2b5bfdb1d2f382f`, parent
`cf1637e2cde360b3d09f1746888879071ca635e8`. The commit is clean and changes
only the authorized `trigger-server.lykn` and `trigger-protocol.lykn` paths.
Source hashes are `9fd4367cbaab1a68657f82ca6752549283ed426217027efc8811655ef0b79fc1`
and `d8006b5d7f4dda5845daa5a67eacd0bb57b3b0509c643b3d82e68bd7a18eaab9`.

The normal emitted modules are `539f02a5fec36a9fb7f285be92aab5e905c74c9ccfa94c0a826291093794205e`
and `35c26018a8fda690e7ce0c7642ba36d71f8cad513a9a3f92d42a87598a783c18`.
The fresh root07 manifest SHA-256 is
`e0295b49092084c13790d5a2aab5888435f128a68f88aa510b9c2091a936d11d`;
all32 entries passed `shasum -a 256 -c`. Its manifest differs from root06 only
at the two emitted server/protocol hashes. Other host, HTML, product, upstream,
classic and reader entries remain unchanged.

The server condition grants an exact fifth query field only when the pathname
is `/trigger/app/e3-radio`. It requires the existing ordered identity query
plus `e3-radio=yes`. The other app routes still require exactly four fields.
All other method, body, content type, headers, source, target, run, nonce,
case, state and slot conditions remain in the original predicate.

The Surface protocol registers one unique e3 case and uses its actual page,
header and bounded response/view readers. The positive real GET carries the
exact yes field, input source and empty body; it checks the actual 200 HTML,
case/global attempts and arrivals1/1, and ordinal/slot0. The negative uses the
same route with `e3-radio=no`; it checks actual422, `accepted=false`,
`request-oracle`, case counts2/1, global deltas2/1, and no additional slot or
ordinal. The check is placed after the existing E6/G4/held-request controls
and before the existing unknown-path/health report. No browser stimulus,
host/HTML/product/API/package change, or weakening of other protocol controls
was made.

## Real protocol process evidence

The preserved initial run02 stopped at page registration with Deno
`NotCapable: Requires read access to "fixture/trigger-index.html"`, from the
actual `make-page` read at `trigger-server.lykn:240`. Its retained after-health
was0 attempts/0 arrivals/0 runs. This was an incomplete permission setup, not
application protocol evidence. The corrected exact source-cwd grant added the
source fixture file path; no source/code change was made for this correction.

The actual run03 protocol stdout is in
`/private/tmp/lykn-p09-s05-cc-iteration13/protocol-run03.stdout`, SHA-256
`5b6813bb896a373ea84e21d1af2864780451fa227697ab9ce8b1b4608e6fcd24`. It
reports `protocol-pass`. Its e3 result is positive200, ordinal0, case attempts/
arrivals1/1, global deltas1/1; then wrong-value422 with `accepted=false` and
`request-oracle`, case counts2/1 and global deltas2/1. Final protocol health
is12 attempts/6 arrivals/39 controls/5 runs. The post-run health after the
receipts read is12/6/40/5.

The original run03 receipts at
`/private/tmp/lykn-p09-s05-cc-iteration13/receipts-after-run03.body`, SHA-256
`113bfd53de8c94da3dbf470305f4dca7fe9d4bd23c9b0adc8bb41ad60ec36bb9`, show
both exact e3-radio attempts with empty body and the expected Accept/HX/source/
target/current-page values. Only the yes query is in accepted arrivals. The
protocol stderr is empty. Server stderr retains the 383-byte Deno legacy
request.signal warning; no flag change suppressed it.

The author reports run03 protocol tool exit0. There is no separate run03 exit
file in the retained scratch I inspected; `protocol.exit` is the earlier
run02 failure. The author reports the owned server was terminated and CDC
verified listener absence; the server's actual process exit/session is
unavailable and is not claimed here. This protocol exercises the real server
over Fetch. It is not a browser or candidate-runtime pass.

No source edit, test rerun, HTTP request, server operation or browser action
was performed by this CRC. Full four-mode native matrix remains root-owned and
pending independent results; S05 rows remain open.
