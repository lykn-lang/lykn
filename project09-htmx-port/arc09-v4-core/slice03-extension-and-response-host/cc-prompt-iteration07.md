# CC prompt — Project09 Arc09 Slice03 iteration 07

Date: 2026-12-18

## Objective

Correct one fixture-only defect in the A cancellation controls, then provide fresh, immutable evidence for the affected cancellation pairs and the complete candidate A lifecycle. This is the fourth of at most five actual CRC software returns. Read the independent report `artifacts/controls-a-candidate-cancel-crc-review.md`; preserve that review and all prior reports, prompts, failed attempts and source history unchanged. Execute from canonical `arc09-v4-core/slice03-extension-and-response-host/cc-prompt-iteration07.md` only. Predecessor is iteration06 (B directive); this reactivates the existing A owner under iteration04 while B continues06 separately.

## Roles and boundaries

- CC owns the single authorized source file below and its compile/build/emission packet. Do not edit runtime, server, upstream, package, or unrelated fixture files. Preserve B work in its separate `response-*` ownership.
- CDC owns fresh server roots, launch commands, process lifetime, receipts, and stopping each server. CC must not start a server. Each required guard and native run uses the exact immutable root/argv that CDC provides.
- CRC independently reviews the frozen source/emission, then performs only the CDC-authorized known GET asset and all-zero guard. CRC does not edit implementation, start servers, send application requests, or use the in-app browser.
- Root alone owns IAB actions and records the literal observed trace. Internal assigned-role coordination is authorized; no external-service messaging, publication, push, rebase or integration. Existing A CC `/root/htmx_v4_cdc/v4_a09_s03_cc` and independent CRC `/root/htmx_v4_cdc/v4_a09_s03_crc` remain explicitly selected GPT-6 Luna/high; CDC is the requested Sol6.1/high. B's distinct `/root/htmx_v4_cdc/v4_a09_s03_b_cc` keeps its existing scope.

## Exact finding and required change

The prior candidate ESM A run stopped after one cancel-false action. In `examples/htmx-v4-host/fixture/controls-host.lykn`, the two native cancellation click handlers assign `disabled=true` after the actual core finally restoration; `verify-cancellation` later measures that same property and then writes `disabled=false` on success. The stopped trace has the core `finally-restored` readback true before the host's click handler and the 752.7 ms settled readback false afterward. Treat this as a fixture contaminating its measured state, not a product restoration failure.

Make only these changes in `examples/htmx-v4-host/fixture/controls-host.lykn`:

1. Remove the manual `disabled=true` write in each of the cancel-false and cancel-detail click handlers.
2. Remove both manual post-success `disabled=false` writes from `verify-cancellation`.
3. Retain the pre-request startup enablement and the failure-only disable behavior. Keep all actual cancellation predicates, including the elapsed >=750 ms, same context, exactly one finally, zero tail delta, no before/after DOM request events, no response/raw capture, non-aborted signal, actual timeout handle, zero app attempts, and settled disabled restoration. Do not loosen any checks or add a replacement mock/state shim.

Do not change `lib/htmx/v4-runtime.lykn`. The observed source scheduling differences remain explicitly unresolved: candidate finally awaits extensionPromise only when present, whereas upstream's optional-chain await yields even when absent; candidate non-loading initialization processes synchronously while upstream schedules it with setTimeout. Neither trace isolates these as the cause of listener order. Carry absent-promise yield to S04/S10 and initialization scheduling to S09/S10; do not claim parity or expand this repair.

## Intake and immutable inputs

Required-full before edits: this prompt, current S03 plan/ledger and `artifacts/controls-a-candidate-cancel-crc-review.md`. Required-section iteration04: Confirmed defect and bounded repair; Required source and emission evidence; Root-only A native acceptance; Limits and retained evidence. Read complete current `verify-cancellation`, both native cancellation click handlers, startup/failure control writes, and the stopped 12-line candidate primary named in the review; compare both upstream cancellation trace portions. Read complete upstream finally623–639 and constructor155–183 plus candidate corresponding issue-request/initialize functions for the qualified handoffs. Reuse only unchanged already-loaded AGENTS/Lykn/domain intake; reload unavailable binding material and record actual loaded extents. Other issued prompts remain preserved history, not a requirement to reread unrelated B code/guide chains. Record changed-input readback in the existing owned intake: passive measurement, same predicates, exact limited replay and unresolved timing owners.

Expected base source state is commit `8b75483d4c26658869a4c6a460ca8e404b333ab4`, tree `b05614c1db574f62453a7d59a43eaa57fdf48086`, in `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`; verify before edits and preserve B/unrelated work. The one owned source file is `examples/htmx-v4-host/fixture/controls-host.lykn`. B is keeping incomplete drafts in owned scratch through A's actual example build; coordinate that short window, do not delete or hide its files. Preserve prior frozen host/runtime/emission and stopped evidence; do not overwrite them.

## Required implementation evidence

1. Freeze the edited host source and emitted JavaScript under new scratch paths. Record source/emission SHA256, exact diff, compiler/tool identity, cwd, argv, exit codes, stdout/stderr hashes and relevant output. Run the focused Lykn check, compile, and actual example build required by the prior assignment; verify the example-built host bytes match the frozen emitted file. Run the pinned native esbuild parser on the emitted host using the already-owned recipe and retain its exact command and output. Do not re-run unrelated package, runtime, or S2 gates.
2. Return the corrected source/emission/build/parser packet and a local one-path commit to CDC promptly; CC launches no server. CDC prepares a fresh immutable root containing the corrected host and exact unchanged server/package/upstream inputs. CRC verifies only the actual mode-specific graph, exact served bytes and pre/post zero state. Root runs upstream ESM cancellation PAIR only, then upstream classic cancellation PAIR only, each fresh process/page/nonce. Both valid>=750ms records, real restoration/no ingress and no fixture success-property writes are required. Final server remains allzero; do not require a cleanup terminal for these two-action runs. No other upstream A cases need repeating.
3. CDC may reuse that identical frozen root for a NEW zero-state candidate ESM process, then another genuine-IIFE classic process; each gets its own mode graph/zero guard. Root runs the COMPLETE candidate A tranche from the first action in both modes using the assigned eight human actions plus automatic retained-node click, held gates and all predicates. Expected full-mode final counts remain3attempts/3arrivals/4control attempts/2states/4ACK; record actual fields and real canceled-stream branch without demanding EOF/streamClosed=true. Do not resume or count the stopped candidate as a pass. No new IIFE/runtime rebuild or package proof is needed when exact input bytes match.
4. For every run preserve literal IAB trace, final raw receipt/views, HTTP statuses/headers, server counters, process start/stop, page URL/nonce, and exact input manifest. Keep source-local UI event order distinct from browser/server request ordering. A cancellation result must show actual cancellation-settled validity after at least 750 ms; do not infer it from a finally event alone.

## Retained evidence and limits

The unchanged runtime, server protocol, package, upstream assets, and already accepted finite/S2 evidence remain applicable only where their exact input bytes are verified. Do not overwrite or re-attest old evidence. The prior candidate ESM run was stopped after one action and is not complete. It records zero app ingress; preserve it as the failed fixture attempt. `artifacts/controls-a-freeze02-evidence.tar.gz`, SHA256 f7e3c094df9bbbe7f4a450c68b02648fd800cd213508aeae47b45b3cbe8067c8, preserves exact source/served root, gates, transport history, both upstream native primaries/raw and candidate stop. CRC must compare the four removed writes and unchanged noncancel functions/shared state explicitly: prior upstream abort/reject/cleanup is retained by bounded impact review, not a false claim that the whole changed observer module is byte-identical.

Upstream ESM/classic abort, extension rejection, cleanup, and unrelated candidate/package/S2 proofs are outside this fixture-only diff and are not to be rerun solely because of this correction. Fresh complete candidate ESM/classic A runs are required because the candidate A sequence did not complete. All eight S03 rows remain open until their complete assigned criteria have independent evidence. This iteration does not claim S04/S09/S10 scheduling parity or close those handoffs.

## Source-only policy

All authored research and evidence processing, including JSON, validators, orchestration and command-construction logic, must use surface Lykn. No Python, handwritten JavaScript/Node/Ruby/Fennel, jq programs, shell-program logic, fake services, mocks, or second implementations. Native shell/CLI may be used only for direct commands, hashing and simple filesystem lifecycle. No Python execution is permitted. Keep generated files under ignored `target/` or owned `/private/tmp`. No dependency/lock/compiler edits, weakened gates, canonical planning writes, publication or server launch. Commit ONLY the one owned source file locally with git commit --only and BOTH ADJACENT AGENTS trailers in a body file. Preserve B/unrelated staging and actual source lineage; no rebase/push.

Informational label erratum for B06, with no test/behavior change: `completed`
is its deliberate fixture-defined non-issuing sentinel, not a claim that the
pinned runtime assigns that lifecycle value. Issued05/06 wording calling it
native/existing was inaccurate and remains preserved. The branch test still
sets exactly that value and tests the actual `issuing` guard; B already recorded
the corrected label in intake. It does not add another software return.
