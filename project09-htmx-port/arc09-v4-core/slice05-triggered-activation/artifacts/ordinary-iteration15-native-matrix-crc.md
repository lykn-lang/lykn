# S05 iteration 15 four-mode native CRC

## Independent disposition

No blocker found in the retained 56-case native matrix. All four root mode receipts report 14 fresh terminal PASS cases, with the expected 27/27 final attempts/arrivals, 67 control attempts, and 14 runs. I independently read all 56 saved case views and all 56 strict prefix outputs. Every case identity and cumulative boundary matches the packet, and every strict checker output is `prefix-ok`. No browser action, HTTP request, or server replay was performed by this reviewer.

The four root reports and final u14 full-receipt hashes are:

| Mode | Root report SHA-256 | Final u14 full receipt SHA-256 |
| --- | --- | --- |
| upstream ESM | `2444e2e30271ca470b348857ee4aa4149d858813d423134e5bd7da79d3301dc1` | `aba7c632a375b6186688c15fe0adb25c70a565115d4c097069f9f5c008fe7056` |
| upstream classic | `2d1172e1e4600206118f2af8e0789108fee5b866c39245a84e8c2c890b8d8180` | `f334450a1c6d69b9079aa47d9c9bef01e537bda63b1a80d98830bf29fe193457` |
| candidate ESM | `57d192b488b7c180f003ffb3e931c696ce4d55ba35cd86519c01d042d4e80a41` | `ae807828218ace1f5f2ac1a4c99b4d645de62cdfeddb0d34f68d85449a7cb364` |
| candidate classic | `9749c8f37fd5946d5a8cd936f75cee63afc0f5eb6de0c59c80a34f5b5dd6b939` | `50ffcaa848b15b25bdd45eb74fe9e6172282901754bf41840ea92786fd3d3b68` |

All artifacts are under `/private/tmp/lykn-p09-s05-ordinary-run09.qPNn30Nb/{upstream-esm,upstream-classic,candidate-esm,candidate-classic}/`.

## Key cross-mode evidence

- E4 passed in all four modes. Candidate ESM u12 reports one request/arrival, ordinal0; root reports no host `after:init` for `e4-owner`, three trusted clicks, one winner GET200, and PASS under the full existing predicate. This confirms the iteration15 ready-scan installer path is exercised. The private tuple rows remain unprinted and are not directly claimed. Candidate classic reports one owner `after:init`; the two upstream modes also expose their original after-init event.
- E3 in the retained raw receipts has both named radio GETs with `e3-radio=yes`, empty bodies, no content type and the expected source/target/HX/Accept/page identity. Root reports both values checked and GET200 in each mode.
- E2 preserved two original 2/2 quiet views and native input/config counts; the root reports the required quiet interval and unfocused final validation across modes. The detailed upstream ESM headers establish a conservative three-second Date separation; no HTTP was repeated.
- u14 in all modes has slots A/B/A at ordinals0/1/2; the root records actual A2 AbortError, no response/raw, resources restored before exact ordinal2 HTTP204 retirement. The retained backend views show retired A ordinal2, 27/27 cumulative counts, no held ordinals, timers, failures or errors.

## Scope boundary

This is independent ordinary-matrix reconciliation for the four requested native delivery modes. It is not full S05 slice acceptance: all S05 RF/VC rows and remaining documentation, package, assembled acceptance, and final gates remain open. Source identity is clean iteration15 commit `29588dc997c2eb29ca05ddcd6209f3852ad8ae8f`; root09's 32-entry post-stop manifest was already independently checked.
