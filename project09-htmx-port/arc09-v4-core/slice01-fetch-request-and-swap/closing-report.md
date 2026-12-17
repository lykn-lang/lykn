# Proposed closing report — Project09 Arc09 Slice01

**State:** CC-authored closure report for CDC's canonical ledger/report update. CRC's final independent report recommends all seven RFs pass for this bounded Slice01 increment; the distinct CRC/CDC reviewers record independent verification and acceptance. The slice close does not close Arc09 or authorize source integration, publication, or release.

## Assignment, revision and integration state

This report covers the original Slice01 assignment and its seven preserved numbered follow-ups. Iteration02 was superseded before dependent source edits; iterations03/04 were one executing repair phase. Five actual repair cycles were used, ending with prompt07. No reset or sixth cycle occurred.

Source branch `codex/project09-arc09-core` is clean at `4bcdf3c1daac66335659d953bbf94ebe75fd31c8`. The final source delta moves one close-parenthesis in `lib/htmx/v4-runtime.lykn`: finish GET/DELETE query serialization or the other-verb body serialization, then call `issue-request` as the next awaited expression inside the successful config-request branch. Config-request cancellation still returns before issue; before-request cancellation still follows the callee's actual finally path.

The actual source→kernel→direct-JS→staged-runtime→Deno-classic-IIFE was inspected. In each generated form, both serialization branches precede `await issueRequest(ctx)` inside the successful config branch, and the callee resolves in the same module/factory scope. Native esbuild0.25.5 parsed/transformed all13 actual browser-chain inputs with `--format=esm --outbase=. --outdir=...`, without `--bundle`; this proves syntax acceptance only.

Full `make check` actually ran at `084c15c7049c0af2182a074644e566ce42c6ae20`, completed at tool `exit_code:0`, and its complete log ends with486 documentation tests passed and all checks passed. The first commit's trailers were malformed; the message alone was corrected to the required contiguous trailers in `4bcdf3c1`. Both commits have exactly tree `19f808b34f45f70e72ef5d8dde6024c969345401`; the old gate commit is retained by local ref `codex/project09-arc09-core-refinement07-pre-trailers`. CRC independently verified tree identity. The gate is reported at its actual launched HEAD and applies to4bc by equal tree; it was not rerun under the corrected message. The source worktree is clean. No source integration, merge, push, publication, or release occurred.

## Scope-as-specified and scope-as-delivered

Slice01 delivered a bounded development-only Lykn htmx v4 increment: basic GET/POST/PUT/PATCH/DELETE and action/method selection; native controls/forms; live request context/FormData through config; actual cancellable Fetch; target/select inheritance and `data-hx-`; selected innerHTML/none; cancellation; 418 swap; 204 no-swap; process idempotence and inserted-control cleanup; and actual staged ESM/classic paths. The four root-operated native modes passed this same case matrix.

The exact `c1b83f6447b218b747432f16ab1e0fb44c5e91d0..4bcdf3c1` diff is20 tracked paths (2218 additions/772 deletions):

- 12 under new `examples/htmx-v4/`: `README.md`, `project.json`, `fixture/deno.json`, `fixture/index.html`, `fixture/main.lykn`, `fixture/observer.lykn`, `fixture/protocol-check.lykn`, `fixture/receipt-reader.lykn`, `fixture/candidate-classic-entry.lykn`, `fixture/candidate-esm-entry.lykn`, `fixture/upstream-classic-entry.lykn`, and `fixture/upstream-esm-entry.lykn`.
- 7 under `lib/htmx/`: `README.md`, `UPSTREAM.md`, `browser.lykn`, `deno.json`, `mod.lykn`, `runtime.lykn`, and new `v4-runtime.lykn`.
- 1 under `test/htmx/`: the existing `cold-import_test.lykn`.

The initial58d candidate contained19 paths; authorized refinement01 added `examples/htmx-v4/fixture/protocol-check.lykn` as the twentieth. All20 paths are within the authorized source families and follow-up scopes. Generated files stayed under ignored `target/`; no generated JavaScript was source-edited.

Explicit exclusions remain excluded: full configuration/security/trigger/queue/history APIs; hx-include/query/vals and expression surfaces; append/extended selectors; full swap families, OOB/morph/partials; SSE/live; public dependency or publication. The current runtime still handles a single swap task, and settle-delay timing is not established as upstream parity; those are Slice06-owned limits. No complete public TypeScript declaration/format matrix or full htmx parity claim is made. The package remains a `0.0.0-dev` development subset.

## Validation and native observations

Actual focused `lykn check` and `lykn lint` passed; actual Lykn `build` and `dist` passed all five workspace packages; the existing public browser-free ESM cold-import test passed1/1; pinned Deno checked staged public `mod.js` and `browser.js`; the required Deno2.9.6 classic IIFE bundled three local modules; the exact13-input parser passed. Source compile emitted13 existing unused-binding warnings and no compile errors. Declarations remain forwarding exports; no useful new public type contract is claimed. Prompt07 changed no package/export source; the whole Slice01 diff includes documented browser-entry export additions and a package description update, while the root mapping remains `mod.js`.

| Mode | Result and evidence |
| --- | --- |
| Upstream classic | Full matrix passed on the41bd calibration. Preserved in [primary](artifacts/refinement06-upstream-classic-primary.md), [raw receipts](artifacts/refinement06-upstream-classic-receipts.json), and [CRC reconciliation](artifacts/refinement06-crc-upstream-classic.md). CRC/CDC retained it only by exact used-byte applicability; the two changed candidate-only assets were not used by that upstream route. It calibrates upstream, not the candidate runtime. |
| Candidate classic | Full matrix passed on4bc, run `82dd1dec-70ae-49ee-9fa1-6d15b79899c1`, tab156/session47413. See [primary](artifacts/refinement07-candidate-classic-primary.md), [first-GET JSON](artifacts/refinement07-candidate-classic-first-get.json), [final JSON](artifacts/refinement07-candidate-classic-final.json), and [CRC full-matrix reconciliation](artifacts/refinement07-crc-candidate-classic-full.md). Raw final:14 entries/completions,17 true ACKs, all phase contracts true,15 finalizations; expected methods/bodies/query/headers, cancellations, inheritance,418/204, process/insertion/detached cleanup, no console errors/warnings. |
| Upstream ESM | Full matrix passed on4bc, run `ac822968-efa2-4543-a66c-ba366f336808`, tab158. See [primary](artifacts/refinement07-upstream-esm-primary.md) and [final JSON](artifacts/refinement07-upstream-esm-final.json). Root/CRC report14 entries/completions,17 ACKs,143 phases,117 strict context observations and15 finalizations, no console errors. |
| Candidate ESM | Full matrix passed on4bc, run `38dfd4a3-6536-42bf-8b18-e044a107115b`, tab160. See [primary](artifacts/refinement07-candidate-esm-primary.md) and [final JSON](artifacts/refinement07-candidate-esm-final.json). Root/CRC report18 scheduled actions once,14 entries/completions,17 true ACKs,143 phases,117 strict context observations without mismatch,15 finalizations,17 true contracts, cancellation/detached zero-delta checks,14 normalized wire rows matching upstream ESM, correct headers/mutations/status/DOM/process/insertion/cleanup, no console errors, bodyUsed false→true. |

All modes used fresh processes and real IAB/HTTP evidence; candidate-classic's first GET was separately gated before its remaining matrix. No failed page was retried or reloaded. Full lifecycle traces and unread-before-response boundaries are operator primary observations; bounded final server JSON contains the final snapshots/contracts and raw HTTP receipts, not the entire lifecycle trace. [Native service record](artifacts/refinement07-native-service.md) preserves actual server commands, preflights, exits, port shutdown and frozen-byte checks.

## Preserved failures and repair history

- Initial58d readiness review found an ACK that could echo candidate method/status and path-scoped cancellation counting. Refinement01 corrected the real server-owned oracle and added protocol controls; neither finding established a product defect.
- Candidate c91 readiness required intermediate ctx/request identity and phase order. Prompt02 was superseded before dependent edits; prompts03/04 preserve one executing repair phase.
- Source58f's first actual upstream-classic action emitted wire/phases, then failed its ACK on undefined `phaseContract`. Its primary, raw receipt and CRC diagnosis remain in refinement04; no other mode/action ran then.
- Candidate0715 passed full source `make check`, but CRC's real Deno check and pinned native parser found its emitted observer syntax-invalid at activation catch. The raw parser failure, inputs, gate and frozen copy remain preserved; no0715 browser ran.
- Candidate41bd repaired observer syntax and passed its full source gate; upstream-classic completed its full native calibration. Its first candidate-classic GET produced config only, with no before-request/fetch/finally/HTTP/ACK. Actual kernel/direct output located an extra `if` operand that removed the call. Prompt07 fixed that product-source form arity without a compiler workaround.
- An early `make check` attempt lacked Deno/Cargo in PATH: Make reported Deno missing, then `ensure-binstall` attempted archive installation/extraction and failed `cargo: command not found` (recipe Error127; the recorded Make attempt exited2). Pre-run external-tool bytes were not captured, so no before/after or causal byte claim is made. Later gates used the explicit existing Cargo+Deno PATH. No cleanup or source change is inferred.
- Refinement07's first final-service preflight had sandbox curl exit7/HTTP000 and then three guessed unknown routes that caused actual404 entries. The contaminated process was stopped; a fresh process used known routes, matched bytes and confirmed zero ingress before browser actions. Both attempts remain in [execution](artifacts/refinement07-execution.md), [failed preflight](artifacts/refinement07-crc-http-preflight-failed.md), and [corrected preflight](artifacts/refinement07-crc-http-preflight.md). No browser event was inferred from these errors.

## CC row walk and independent verification

The canonical ledger has7 rows. CC proposes `done` for RF01–RF07 for this bounded increment, supported by the evidence above and the independent [CRC verification](crc-verification.md). CRC's final closeout report at `/private/tmp/lykn-p09-arc09-s01-scope-crc/final-independent-closeout-v1-4bcdf3c1.md` (SHA-256 `bc443c0c623509f5492e829fb1e8f6c68d7e6665fd7d3980db5f506aa1b9a29a`) independently recommends all7 rows pass. CDC retains ownership of the canonical ledger update and final close record.

| ID | CC proposal | Evidence and exact limit |
| --- | --- | --- |
| RF01 | `done` | Four real-mode method/action matrices and server receipts prove this subset's actual Fetch shape. Later request families remain excluded. |
| RF02 | `done` | Strict ctx/request/FormData identity, mutations and unread-before/consumed-response boundary observed across the relevant native stages. Full trace distinctions remain as recorded above. |
| RF03 | `done` | Four modes exercise bare, inherited, direct override and alias target/select paths with real DOM/receipt outcomes. |
| RF04 | `done` | Both cancellation paths, request-finally order, actual418 swap and204 no-swap verified with receipts and cleanup witnesses. |
| RF05 | `done` for the supported subset | Process-twice/one-request, inserted native control and removed-source cleanup pass. Single-task and settle-timing limits remain Slice06-owned. |
| RF06 | `done` for the staged development subset | Source build/dist, cold ESM import, staged Deno check, actual Deno IIFE, parser, full repository gate and ESM/classic native paths pass. No publication or complete public type/format matrix is claimed. |
| RF07 | `done` | CRC independently reviewed exact source/emission, parser, frozen manifest, all four primaries/raw receipts, historical failures, evidence retention and all seven dispositions. |

The final independent disposition is in [crc-verification.md](crc-verification.md); the CDC retrospective is [cdc-retrospective.md](cdc-retrospective.md). These documents complement this row walk and preserve reviewer/closer separation.

## Artifact inventory

Durable slice evidence is housed under `artifacts/`. The current record set includes the refinement07 CC/execution/native-service records, four mode primary/raw pairs, CRC readiness and final verification, candidate-classic first-GET/full-matrix reconciliation, clean and failed HTTP-preflight records, Deno bundle and esbuild diagnostic logs, full `make check` log,13 parser inputs/log, and16-file frozen manifest. Earlier readiness, failed iterations, actual root failures, raw receipts, source/kernel/direct evidence and previous manifests remain under the same artifact directory and retain their original identities. The initial `cc-prompt.md` and all seven numbered follow-ups remain first-class files in the slice root; iteration02 remains preserved as unexecuted and03/04 as one repair phase. Ignored source `target/lykn/arc09-s01/` has working logs and served copies; it is scratch, not a source or canonical planning deliverable.

## Bubble-up to Arc09

Slice01 delivered the bounded Fetch/request/selected-swap increment assigned by the Arc09 V4-core slice breakdown; the four-mode matrix demonstrates that the actual staged ESM and classic routes use the repaired request dispatch. The final repair corrected source-level conditional structure and required no compiler or dependency change. Scope-as-delivered matches the stated subset, with exclusions and Slice06-owned task-list/settle limits disclosed above; no silent ledger row or case omission remains.

Arc09 remains active. The next checkpoint is a committed Slice02 opening; no Slice02 implementation occurred in this turn. This close report does not advance beyond the approved Arc endpoint. No structural or scope amendment to the Arc plan is proposed from this evidence. The existing Autonomous Mode close authority applies; no additional Operator approval gate is invented. Source integration, publication and release remain reserved actions and are not requested here.
