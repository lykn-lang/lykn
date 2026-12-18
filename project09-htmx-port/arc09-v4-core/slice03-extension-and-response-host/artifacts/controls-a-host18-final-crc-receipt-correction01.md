# Correction 01 — host18 final A CRC receipt

Date: 2026-12-18

This addendum corrects one sentence in `/private/tmp/controls-a-host18-final-crc-receipt.md` (SHA256 `fba0e7fa1498ca98b1a69445348971071b08bbf3b5ab076d98b35e6e21a4c9d9`). Preserve the original receipt unchanged and read this correction with it.

The original says both candidate traces record `native-cancel-click` after core finally restoration. That is incorrect. Re-read of the exact verified primaries confirms different actual event order by mode:

- Candidate ESM `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-controls-host18-candidate-esm/iab-trace-verified.ndjson`, SHA256 `731f0fc2e6ca1e17aecc3b7d61fc1ec46a05eea563da80ef70397bf21e0711eb`: for cancel-false, `native-cancel-click` follows `finally-request` and `finally-restored`; for cancel-detail, it also follows finally restoration. Both subsequent settled checks are valid/restored.
- Candidate classic `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-controls-host18-candidate-classic/iab-trace-verified.ndjson`, SHA256 `c48d262728b485ed38b446b2fa90b7e688d2421fc2a576ecb64f100b39ef10f4`: `native-cancel-click` precedes `config-request` for both cancel-false and cancel-detail, as in the upstream cancellation traces. Their settled checks are valid/restored.

Therefore the actual candidate listener-order difference is ESM-only in these runs. The correction does not alter cancellation outcomes, run identity, timing values, raw/server receipts, or the bounded A verdict. It does not isolate a causal mechanism: conditional versus optional-chain awaiting when extensionPromise is absent and synchronous versus `setTimeout` initialization remain possible scheduling influences, with absent-promise behavior handed to S04/S10 and initialization scheduling to S09/S10. Do not claim timing parity or uniquely attribute the ESM-only order to either source difference.
