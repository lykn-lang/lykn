# S2 final05 first-mode target/oracle finding — 2026-12-17

Scope: read-only diagnosis of root-operated upstream ESM run `b94382b8-df16-4dae-b445-efafd3c9a8b2`, stopped at default row 9 before any retry or candidate mode. This is a fixture/oracle failure, not product acceptance or a candidate runtime result.

## Exact finding

- Served fixture `fixture/index.html` SHA-256 `824e25900cfbe7b926a109522e07b90424cca7d00eae9791be34fc4d8c2f6dd8`; upstream `upstream/htmx.esm.js` SHA-256 `de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83`; observer `target/lykn/build/htmx-v4-example/observer.js` SHA-256 `1efd31075911fefc251b570748e9d69c73784e50ae0438b85d0572a776b38ddc`.
- `fixture/index.html:63` gives `truthy-action-button` hx-post + truthy hx-action + hx-method DELETE, with no hx-target. Pinned served upstream `htmx.esm.js:455–464` returns an explicit selector when supplied, uses `document.body` for boosted elements, otherwise defaults target to the source element.
- Observer Lykn SHA-256 `2b51f13ebe28c8c0cdc5eddc27457576a61f69f3001760368bc1939296e313a5`; `observer.lykn:130–135,170–175` maps `truthy-action-button` to `#advanced-result`, and witness logic at `:557` expects its result text there.
- Root's actual run received HTTP DELETE `/request/truthy-action` and 200 application response, but `HX-Target` was `button#truthy-action-button`; advanced result remained unchanged, `observerChecks:false`, and the action ACK returned 409. Raw receipt body SHA-256 `787cb44a4f115daeabe42f27c100cd6f8990cea2d72e38e190040eb960ab3f8b`; headers SHA-256 `89dc048a7da223359120654700fd36659130960d4ba6c5f9279f3d873d7eccb5`.

This confirms the native dispatch and method/action precedence reached a real DELETE response, but row9 is not a passing oracle. Upstream correctly defaulted target to the source button; the fixture expectation is inconsistent with its markup.

## Same-pattern siblings, static only

`fixture/index.html:64` (`empty-action-button`) and `:73` (`late-config-button`) also omit hx-target while the observer's advanced-route mapping `observer.lykn:130–135` expects `#advanced-result`. `fixture/index.html:83` (`novalidate-form`) likewise omits hx-target while its source ID maps to `#advanced-result`. These three were not clicked in this run; this note does not claim observed failures for them. The no-ingress dialog/invalid/validate cases are excluded because no response swap is expected.

## Positive evidence and stopping boundary

Root reports rows1–8 yielded seven matched ACK 200 / seven app completions; file preparation produced no ingress. Row9 produced the single DELETE app entry/completion 200 and failed ACK 409. Run totals: eight entries, eight completions, eight ACKs (seven successful, one failed), cutoff 7, no console messages. Only upstream ESM/default mode ran. Candidate ESM/classic, other profiles/modes, and remaining actions were not run. The five-pass cap is exhausted; all eight S2 RFs remain open.
