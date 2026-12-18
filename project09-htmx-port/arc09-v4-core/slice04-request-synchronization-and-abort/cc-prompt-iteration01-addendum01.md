# Phase B active instruction correction — confirmation is async

2026-12-18. Companion to the preserved issued cc-prompt-iteration01.md at
planning73a67c95. This corrects its instruction before a Phase B candidate was
frozen; no code-review return or budget reset, all eight rows OPEN. Same approved
CDC/CC/CRC profiles and runtime-only source ownership, source basea337eede,
root-only IAB, no publication/integration/other arc or fixture authoring yet.

Root's direct pinned source read resolves a mistaken coordinator inference:
src/htmx.js:568 calls __executeJavaScript(elt,{ctx},js,true) with FOUR arguments,
and its definition at:911 defaults the FIFTH isAsync argument to TRUE. Therefore
the phrase 'synchronous expression' in the issued prompt is superseded. Actual
confirmation uses the native AsyncFunction expression path. Call existing
execute-guest with expression=true AND async?=true; resolve(actualGuestPromise)
lets the genuine confirmation Promise assimilate it. Preserve actual rejection/
finally/queue behavior. Do not rewrite the helper or fabricate a resolved value.

The future native confirmation batch includes literal supported feature stimulus
`hx-confirm="js:await true"` alongside its actual assigned true/false/callback/
dialog cells, so synchronous compilation cannot false-pass on simple js:true.
This is a direct source-derived extra discriminator, not an upstream test count
(the pinned hx-confirm tests113–130 only exercise js:true/false). The literal is
the guest feature input; all authored fixture/helper/runtime/validator logic stays
SURFACE LYKN. No Python execution/exception, handwritten JS/Node/Ruby/Fennel/jq/
shell-program helper, mock/fake Fetch/DOM/host/clock/service or generated edits.

Separate existing parser boundary: pinned src/htmx.d.ts:400 declares request
timeout number|string|null. Candidate parse-interval returns undefined for a
Boolean/object; pinned non-null non-number attempts .match and can throw native
TypeError. Those out-of-contract inputs remain an explicit S04→existing S09
malformed runtime/public-validation handoff, not exact parser parity or a new
S04 helper change. Supported number/string/null, including invalid strings,
retain this slice's exact late-default/nullish/native-timer obligations. General
__apiMethods/htmx:scope evaluation-argument parity also remains S09.

CC must inspect actual normal generated confirmation AsyncFunction invocation,
expression and true async flag before freeze; CRC independently verifies the
same source/emission. Keep original prompt/draft-error provenance. No browser,
server or source scope beyond the current one-path assignment is authorized here.
