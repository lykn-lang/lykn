# Timed/load prelude and entry-chain coverage

This addendum supplements the independent CRC at
`/private/tmp/s05-timed-load-iteration16-crc.md` (SHA-256
`294a490c8d3df51c674366c13577a3c6e277ad0c3cfd0d9a5a32e437f5446e10`).

I read the complete actual prelude and all three source and normal-emitted
entry files in assigned commit `3c1bd9c1d904c55d940bf955ea144652cb0ca9f4`.
Exact file lengths and SHA-256 values:

| File | Lines | SHA-256 |
|---|---:|---|
| `fixture/trigger-timed-prelude.lykn` | 176 | `6670671997bea80207051158fa442b93474a81c207701522e7f3bb459d857e17` |
| `fixture/trigger-timed-upstream-esm-entry.lykn` | 5 | `d744d74d75981710777687799e1d66cbe4563fc9f6f5662312c3d49d2cfb751d` |
| `fixture/trigger-timed-candidate-esm-entry.lykn` | 7 | `bf099e9454c8c317e3eb438a0a8f64c66a5c56155815d84a6824f83adab55af4` |
| `fixture/trigger-timed-classic-entry.lykn` | 4 | `083cacb16c213d34f269f926bc39976183cff580afdf15096e6323c8bcf783ec` |
| `target/lykn/build/htmx-v4-host/trigger-timed-prelude.js` | 225 | `24e52e2b755693d44c9d363dfc215ea65358456a6e6d8993cf14f2e4874bc699` |
| `target/lykn/build/htmx-v4-host/trigger-timed-upstream-esm-entry.js` | 6 | `486c4b0934ab96d972b55a9ac007bde2e23f7203ca00f1529f3f07bbd1665de5` |
| `target/lykn/build/htmx-v4-host/trigger-timed-candidate-esm-entry.js` | 8 | `7f4b9389e74f2ede5793365ceaa355e7dbd7af446fa055c6d8b1a1bfd7574b3f` |
| `target/lykn/build/htmx-v4-host/trigger-timed-classic-entry.js` | 5 | `9e5c0f217741fc434a8f49d2b84a810d19c20dc843b491f618f4f27974939451` |

The prelude is a plain browser script: its normal emission has no import or
export declaration and no top-level await. It stages one selected real
template clone before the runtime script, records lifecycle/context/request/
event references in closure-owned Maps, installs Window error listeners and
document lifecycle/diagnostic listeners, and installs each non-bubbling
`every` listener directly on the selected source node. The known startup-load
gap remains: the first-config snapshot retains the original Event reference
but does not snapshot target/currentTarget then; see the separate startup
capture addendum.

The upstream entry imports the pinned upstream ESM runtime and named
`activateTimed`, validates global identity and activates in upstream mode. The
candidate entry imports default and named `htmx` from the package root, checks
the same runtime identity, sets `globalThis.htmx`, and activates candidate
mode. The classic entry imports only `activateTimed`, requires the actual
classic runtime's global, and activates using the body mode. These source and
normal outputs preserve the intended listener/receiver/cell closure chain;
I found no additional entry-chain or prelude emission defect. This does not
resolve the separately documented event-identity, poll-retirement, cross
settlement, or nested-cleanup evidence gaps, and is not native acceptance.
