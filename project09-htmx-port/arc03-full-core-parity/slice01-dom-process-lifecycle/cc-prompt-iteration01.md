# Iteration01: preserve source timing boundaries

This additive directive resolves two easily confused details in the issued
prompt, before the first candidate. All original scope/allowlists/gates remain.
Read this whole directive before affected implementation and record intake in
`artifacts/reproduction.md`. No original prompt is replaced.

## Binding process state

Upstream `maybeDeInitAndHash` computes and stores the attribute hash BEFORE
`initNode` emits mutable beforeProcessNode. Preserve that timing. If the callback
changes `/fail` to `/success`, the next process sees a genuinely different hash
and may initialize once more. Check stable unchanged idempotence on a separate
unmutated control or after stabilization; do not refresh the saved hash after
the callback merely to make its first reprocess quiet. Live action values must
still be read after the callback for the actual request.

## Binding startup observation

A normal initial ESM script can run at `readyState='interactive'` before
DOMContentLoaded. Non-loading state alone cannot choose immediate process.
Wait for real DOMContentLoaded on initial load, process BODY in that ready path,
then defer BODY load by actual zero timeout. Preserve already-working late import
once DOMContentLoaded has genuinely occurred and separate after-complete import.
A recommended browser-native discriminator is the real navigation entry's
`domContentLoadedEventStart` combined with readyState; inspect its actual presence
and use one-shot ready state, not a fixture-defined signal or elapsed guess.
Do not claim universal timing APIs from one browser; document fallback limitations
and escalate a genuine supported-host ambiguity before inventing semantics.

The real fixture must attach passive lifecycle observers before either asset,
record readyState, process/DCL/BODY-load order and BODY event target, and include
an actual after-complete import route. Do not call process to prove auto-init.
No fake timers or replacement ready implementation is evidence.

## Case identity

The immutable case index's exact row identifiers govern, rather than approximate
line numbers: core/api.js405 (verb re-init), 667 (Text); core/events.js495
(callback mutation), 889/905 (targetError value); security.js11/20/30/40/56/
100/117 (ordinary disabled own/ancestor/dynamic/re-enable); hx-target.js11/20/29/
96/104 (ordinary/this/error/data alias). Read full bodies before recording any
assertion disposition. api.js423 involves hx-trigger=load, which remains a
Slice03 dependency; do not mark that complete merely from ordinary reprocess.
Process event outer-swap assertions need their actual inserted-content path or
remain explicitly pending. This list allocates relevant assertions; it is not a
claim they have already run or an exclusion of catalog obligations.

Research/helper/script/orchestration/validator/evidence/JSON/command logic must
be Lykn; direct shell/CLI lifecycle only. No Python execution is permitted; no
temporary parity exception exists. No mocks, fake XHR/DOM/time or exploit proofs.
Five correction iterations remain the bound; this pre-candidate clarification is
preserved as iteration01 and any remaining corrections continue numbering.
