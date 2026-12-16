# Iteration02: keep fixture context in Lykn

Project09 Arc03 Slice04, 2026-12-14. Read fully and record concise intake.
Preserve the original prompt and iteration01. The current committed engineering
candidate is20bd42045ddb818c33349a7d6105b607eaa2e154, with corrected runtime
source2673e56ece27c3833ee52d9e93e33f83675a66a1b81767e236eba6dbecb9ab4b.
Root took no browser actions on its advertised preview. This is corrective
iteration02; the five-iteration cap is unchanged. All six rows/45+15 obligations
remain open, roles/models and source allowlist unchanged.

## Actual finding and binding repair

Exact20bd examples/htmx/arc03-trigger/server.lykn:29 builds a new executable
inline script assigning window.__arc03Mode and window.__arc03RunId from raw
query strings. Lines35–38 also interpolate query values into action attributes;
line49 accepts them without mode/identifier validation. This is authored
JavaScript fixture glue, contrary to the explicit Lykn-only helper rule.
It is not an immutable original upstream contract string. Root identified it
by static inspection before any CUA. Preserve this committed input and the
withdrawn preview, without claiming a browser failure or exploit demonstration.

Remove the inline executable glue entirely. Read mode/run using URLSearchParams
inside the actual compiled Lykn runner/driver, or use validated nonexecutable
HTML data read by Lykn. Validate the supported mode enum and a harmless bounded
identifier shape at the direct server boundary before constructing reflected
attributes or count keys. Case IDs are owned literals or validated against the
actual defined cases. With explicit valid identifiers, retain proper HTML query
separators and encoding. No generic security framework is requested. No exploit
payload, proof or browser injection is authorized or needed.

Keep the actual URL and receipt identities aligned. Explicit fixed root URLs
with known run IDs are sufficient. A random fallback must not create an identity
invisible to the real browser URL/compiled runner; either require the explicit
run or use an ordinary real redirect/nonexecutable data flow. No handwritten
JS bridge, Python, Node or other replacement logic may solve it. Use no-store
on the controlled fixture responses where needed to prevent stale counters or
asset mixtures; this is the real origin's policy, not a fake network substrate.

The current record-case phase still says “after native DOM events” while Run
calls programmatic .click/dispatchEvent. Make the actual receipt explicit:
one native CUA Run input, then the observed programmatic DOM actions. Keep the
page/receipt labels consistent. A four-count500ms smoke is scoped engineering
evidence, not native default/focus proof or complete per-assertion acceptance.

## Coalesced original-scope presence correction

Distinct frozen-c0 review also found the external submit-control tracking gate
at runtime.lykn:960 uses truthy getAttribute('form') instead of source
hasAttribute(elt,'form'). Preserve actual raw type='submit' and attribute presence,
including an existing empty value and the source helper's alias behavior.
This is already within TR-05's original contract. Fix the guard without changing
callback ownership, adding fake forms or taking the full values/validation05 lane.
Retain an explicit source/behavior disposition for the edge; the first four
smoke cases do not test it. The two iteration01 runtime repairs remain required.

## Fresh actual package and native handoff

Root explicitly held CUA and the owned8586 preview has been retired. Recompile
changed actual Lykn modules with the audited CLI, inspect emitted expected arms
and real browser-bundle syntax, then actual lykn build/dist. Serve staged mod/
runtime, a genuine IIFE from staged browser.js in separate fixture output,
and the audited unchanged upstream asset. Keep all fixture extras out of package
build/dist. Record stage inventory, source/compiled/served hashes, actual exits
and warnings. Preserve unaccepted20bd identities rather than reuse their claims.

Start a fresh owned8118 server and provide stable upstream/ESM/classic URLs and
run/mode/case keys with all twelve smoke counters0. Ordinary health/page/asset
HTTP200 and local/served hash equality must precede Ready. After any desired
plain validation check, reset through a new owned run/server, not hidden count
mutation. Freeze a new explicit scoped Git commit and send SHA promptly so root
can overlap exact gates with the native Run batch. Hold actual served bytes until
root releases them; leave unknown8116 untouched. No previous preview has a CUA
result. Continue the remaining real45+15 matrix after this narrow correction;
do not pause for routine Operator approval or promote smoke into row acceptance.

All authored helper/script/orchestration/validator/evidence/JSON/command logic
must use Lykn. Native shell/CLI is direct invocation/simple filesystem lifecycle
only. No Python execution is permitted; no temporary parity exception exists.
No handwritten JS/Node/Ruby research helpers, mocks/fake substrate/second behavior
engine, generated patches, identity edits or safety bypass. Immutable original
upstream filter/handler strings remain contract data only. Preserve concurrent
work; use explicit-path local git commit --only and plain-text file messages
with both contiguous Codex/Billo trailers. No merge/rebase/cherry-pick/push/
publication/release or unrelated work. Independent judgment owns acceptance;
full core, timed11/queue06/API09 obligations remain explicit.
