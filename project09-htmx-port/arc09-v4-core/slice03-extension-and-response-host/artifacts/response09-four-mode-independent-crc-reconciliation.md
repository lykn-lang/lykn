# Iteration09 four-mode native reconciliation (CRC)

Date: 2026-12-18. Read-only reconciliation of root's direct IAB observations
against CDC's final raw HTTP captures. No browser/server/protocol rerun, source
edit, or full-gate execution by CRC. Source is b6d0111ccdcfc86c64564385552cc2e9f9bc8011;
the guarded 26-file root is root02, manifest SHA-256
`71d30e6669f318dda48a8acfd7602ef322e7fb4bb646c2492ca0da204582f106`.

## Inputs and raw denominators

For each mode I read its operator primary and final health/receipts JSON:

| Mode | IAB operator note SHA-256 | Final receipts SHA-256 | Actual run / nonce |
| --- | --- | --- | --- |
| upstream ESM | `23deafd2647ed1ad228e2c572756e81a5a26e14cc11d924187675eaefa061684` | `78b4989048e7214e6d9b5ce919b3c99fa6220ce11e99d3d8b4a7e985cae6f260` | `response-upstream-esm` / `s03-response-b02-001` |
| upstream classic | `0fa025287b041727e803108c4830a98862b3607bd502558fd8166a003701562c` | `d20d9927e86eb9f176fdb99216e221944da2bb96e3adfaf4c102ac5e2468380e` | `response-upstream-classic` / `s03-response-b03-001` |
| candidate ESM | `72ab16ca0b74d83e26c91e10ce83b7ef087814402aabf8a741a89aeb76bd8cfd` | `fb376aba4cc1d3f592f5b94f6a9b6ed37255a962e1a7e54330e70cf56807f7ac` | `response-candidate-esm` / `s03-response-b04-001` |
| candidate classic | `75a5f1ff830314146a13cfee5337682a422d89e022ed85b258eabbe45725e4c3` | `45dd83002311241dbce185c468eecdcbdbafad3290442455ca0dd96929bdf995` | `response-candidate-classic` / `s03-response-b05-001` |

Each final-health JSON has `attempts=15`, `applicationArrivals=15`,
`controlAttempts=45`, `acknowledgements=45`, `acceptedAcks=45`, and no server
errors. Within each raw receipts file, request and arrival path sequences each
contain the same 15 ordered cases, sequence 0–14. The 45 control ACK rows are
in case order and each case has after-request / finally / restored at sequence
0 / 1 / 2 with matching expected stage, HTTP 200, and accepted true. The
independently inspected 45-row ACK projection hash is identical in all four
modes: `5dcd0e5152f7ad6d0e3c29e7f8619bcd787c8b75c08e8495e35cef9e124d43f6`.
No `accepted:false` row appears. Each file's duplicated request/arrival
projections contain 30 `text/html` Accept fields, `HX-Request:true` fields,
empty request bodies, null content types, exact mode/run/nonce current URLs,
and hxSource/hxTarget fields (15 per projection). Source/target pairs match
the native case controls; returned is `button#returned-button` to
`div#custom-target`. Full versus partial request-type counts are 3 versus 12
per mode (duplicated in the request and arrival arrays).

The 15-case order in every root note and raw request/arrival sequence is:
header, mutable-status, status-exact, status-pattern, status-noswap,
status-exact-noswap, status-203, status-204, status-reserved,
status-raw-trigger, status-comma-trigger, completed, detached, custom, returned.
Thus the four runs comprise 60 application HTTP cases and 180 accepted ACKs;
each also had the two distinct registry/helper setup clicks, for 68 human
actions total across modes.

## Direct IAB claims versus server evidence

The operator notes are root's direct browser observations; the raw receipts
independently establish request arrival, wire fields, ordered ACK acceptance,
and empty server errors, but do not themselves prove DOM state. Root recorded
15 finally callbacks and 15 restored observations per mode, zero console
errors/warnings, registry/helper counts and identities, and the case-specific
DOM/status/event results. The 15 raw/mutable status pairs were the same across
all modes: header200/200, mutable200/418, exact200/200, pattern202/202,
noSwap201/201, exact-noSwap201/201, 203/203, 204/204, reserved200/200,
raw-trigger200/200, comma-trigger200/200, completed200/200, detached200/200,
custom200/200, returned200/200.

Mode-qualified reserved-style outcome is preserved: upstream ESM/classic
perform real `outerHTML` and render `reserved-style-body`; candidate ESM/classic
record the expected `Unsupported built-in swap style: outerHTML` htmx error,
retain original reserved DOM, and show zero `response:error` or custom-handler
calls for that case. This is not claimed as full style parity. The IAB notes
also report mutable418's single `response:error`, completed/detached trigger
and no-swap guards, the actual returned button identity/settling/power/real
click, its second response, and removal. Candidate error-event observation is
not reclassified as an unexpected console error.

## Limits and disposition

This reconciles all four selected B modes against their recorded native notes
and raw captures; it is not a new browser execution or an independent
replacement for root's IAB observation. It does not close any RF. All8 S3 rows
remain open pending exact per-row 238-case / 128-reference / 23-config /
15+15-field owner crosswalk, required README/UPSTREAM documentation, exact
final-tree `make check`, and the independent complete-row S3 verdict. The
bounded four-mode result is retained as applicable evidence, not promoted to
whole-slice acceptance.
