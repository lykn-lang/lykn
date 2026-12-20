# S05 iteration12 e3 radio oracle CRC

## Frozen native stop

Root's upstream ESM primary is
`/private/tmp/lykn-p09-s05-ordinary-run06.UhB3rT91/upstream-esm/root-native-stop.md`,
SHA-256 `3386e7edbfdacdbe85e924fb784c679953a5b6261211f6014169a997ba02d80b`.
It records y01–y10 passing, with cumulative application prefix18/18. In y11,
three trusted checkbox clicks each yielded GET200. The first trusted radio click
left `input#e3-radio` checked with value `yes`; its actual GET returned422.
The recorded query was
`?runId=s05-uesm-y11&mode=upstream-esm&nonce=s05-ordinary-uesm12&case=e3-checkbox-radio&e3-radio=yes`.
The request had an empty body and the expected Accept, HX-Request,
HX-Request-Type, HX-Source and HX-Target values. Root stopped before the second
radio click, Validate, any later case or another mode. This was an upstream
fixture-oracle rejection, not a candidate-runtime result.

At the stop, health recorded22 global attempts and21 accepted applications;
y11 recorded4 attempts/3 accepted, ordinals0,1,2. The original prefix advanced
18→22 attempts and18→21 arrivals. The rejected radio is present in attempts and
absent from accepted arrivals. Root reported no case finalization or retirement.

## Source basis

In the real `trigger-index.html:72` template the radio is
`type="radio" name="e3-radio" value="yes"`, with a GET action carrying the
registered runId and case. The route requires case `e3-checkbox-radio` and
source `input#e3-radio` in `trigger-server.lykn:169,194`. Its app validator at
`trigger-server.lykn:350–351` currently requires exactly four query parameters
and the exact runId/mode/nonce/case search string.

Pinned upstream b3ad39a9 (`src/htmx.js` SHA-256
`479f2bebbfaae2d6c20579b21adc38fdfcd21215842fa4faa78180764265095b`) supports
the observed wire. `:481–490` selects GET query serialization and collects
input FormData. `:523–539` appends those form entries to the request URL and
clears the request body. `:1834–1853` collects named checked radio values.
After the first real click, `e3-radio=yes` is therefore the correct fifth
query field. Clicking that same radio again leaves it checked, so the second
native action should carry the same field and still reach the expected request
count.

## Narrow next-step proposal and limits

The bounded prospective source scope is two existing fixture files only:

1. In `trigger-server.lykn`, accept the exact ordered fifth field
   `e3-radio=yes` only for `/trigger/app/e3-radio`; retain the strict four-field
   query for every other app route, including `/trigger/app/e3-check`. Keep the
   existing method, body, headers, source, target, run, nonce, case, and other
   route checks unchanged.
2. In `trigger-protocol.lykn`, use its real registered-page and request-header
   helpers to issue a direct real GET for the radio route with `e3-radio=yes`
   and then a wrong-value `e3-radio=no` control. Require positive200 and
   negative422, and assert case-local attempts/arrivals1/1 after the positive,
   then2/1 after the rejected control. Preserve exact global deltas from paired
   views. The protocol request uses the actual page URL for HX-Current-URL,
   `input#e3-radio` for HX-Source, the existing target, and an empty body with
   no content type. This is a real server/protocol discriminator, not a browser
   or candidate-runtime claim.

The existing `app-url` helper emits only the four base fields, so the e3
positive and wrong-value URLs must append their fifth field in this narrow
protocol case while existing E6 and other protocol routes retain their
current URLs. No new browser stimulus or HTML/host edit is required or
proposed. Preserve both later real native radio clicks in the complete matrix.

No patch, test, server, browser action, replay, or new acceptance claim was
made by this CRC. The next proposal remains subject to the required explicit
authorization; all S05 rows stay open.
