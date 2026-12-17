# Iteration06 upstream late-query ACK finding — 2026-12-17

Read-only no-fix finding for root's upstream ESM/default run `ca3377f5-4869-4ca7-bc70-f6840d5c9a64` (tab166). Operator's actual 5+1 exception was limited to four HTML target attributes; it authorizes no further correction after this new blocker. No HTTP request, source edit, or new native run was made for this review.

## Exact source and raw evidence

- Source `examples/htmx-v4/fixture/main.lykn` SHA-256 `5cf6ada6ceff3ff0d56e27a7908349aebad9a401378d3ae6116081122d7f0cc3`; current `examples/htmx-v4/fixture/index.html` SHA-256 `6288f904de75c47a6d47e0da7024e89f37bee2d47f79a48d43c3279e84bde5b5`; upstream ESM `target/lykn/arc09-s02/served-root-03/upstream/htmx.esm.js` SHA-256 `de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83`.
- Raw receipt body `target/lykn/arc09-s02/attempt25/served-guard-03/native-final-receipts.body` SHA-256 `37cf343bb614da5ae6b171b393ace3806dce20e4c037fa44359272e2610488bc`; headers SHA-256 `9c810c72d0a4e50eb9752e3899194a3ceb35f4312aa50c00ba1f87a41700f375`.
- Rows1–12 contained eleven matched ACK200/application completions; File preparation was zero-ingress. Row13 `late-config-button` made one POST to `/request/late-config?runId=R&tag=early`, with empty body, target `div#advanced-result`, HTTP200 response, ten expected phases, strict identity true and `observerChecks:true`. Its ACK alone failed409 on `query.tag`. Run totals were12 entries/completions/ACKs (11 matched,1 failed), settled cutoff11, console empty. This is upstream ESM evidence only; the other modes/profiles and candidate native paths were not run.

## Exact cause

`main.lykn:42` declares `late-config-button` with `queryKind="late-query"` but omits `tagValues`. Its `expected-query` branch at `main.lykn:133–134` expects `runId=R&tag=early`. Later validation at `main.lykn:162–166` checks ordered values only when `spec:tagValues` exists; otherwise it requires the `tag` parameter to be absent. Thus the correct actual `tag=early` is rejected as `query.tag` even though the URL, method, body, target and observer phase/identity oracles match.

This actual upstream result follows the frozen source: `upstream/htmx.esm.js:481` snapshots `usesQueryParams` from the initial GET method before `htmx:config:request`; the observer mutates only method to POST at `observer.lykn:868`. The later upstream branch at `htmx.esm.js:523–539` uses the captured query-channel decision, retains query in the action, and sets request body null. No product bug is indicated by this ACK.

The same tag discriminator's siblings are consistent: `get-form` declares `tags-three` with ordered `tagValues` `a,b,c` (`main.lykn:24`, expected at `:129–130`); DELETE declares `tag-one` with `delete-query` (`:28`, expected at `:131–132`). `late-query` is the only expected-query branch with a tag value and no corresponding `tagValues` list. Other query branches represent non-tag keys and correctly use the no-tag fallback.

## Bounded future audit proposal (not executed)

For a future explicit Operator decision, the minimal source-only consistency pass could inventory every existing finite `case-specs` parameter and trace its path/method/status/source/target/body/query/header/file discriminator through the consumed server predicates to the corresponding fixture/config stimulus and observer witness, for the existing 41 default rows and 12 profiles. Start with the actual finite maps/callers; preserve all IDs, owner boundaries and expected literals, report only missing or contradictory pairs. Static inspection only: no new helper/checker, source/product edits, browser stimulus, test rerun or claim of runtime coverage. This is a proposal, not an assigned new gate or a completed broad audit.

All eight RFs remain open. The sixth pass is consumed; no additional source correction is authorized by the existing exception.
