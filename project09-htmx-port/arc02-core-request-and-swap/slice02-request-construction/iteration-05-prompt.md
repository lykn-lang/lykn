# Preserve callable returns and complete submitter donor order

Issued after independent source review and root's partial splice wire proof.
The generic callable wrapper still returned the native method result; pinned
upstream discards that result and returns undefined. Correct it and capture
returnedUndefined as an actual scalar in both existing splice witnesses.

The submitter repair also needs the complete ordered donor semantics. For
non-GET, initial FormData already contains all related-form ordinary controls
in order; append the clicked submitter only. Do not capture/delete/reappend
ordinary same-name values. GET alone deletes same-name base values before
appending the submitter priority. Move the ordinary colliding intent=draft
control before differently named controls, so POST proves interleaving and
GET proves priority replacement. Preserve earlier adjacent-field receipts as
their narrower evidence, without inferring this missing condition.

The source-backed related-form fallback may be folded into the same helper:
elt.form or closest form, guarding absent non-control name/value. Do not
advertise wider trigger coverage or expand full validation/form policy.

Freeze the minimal corrected S02 snapshot before larger swap edits. Root
replays the changed native cases while independent source/package delta and
exact no-dist/canonical gates run. Conditional S03 source preparation remains
authorized, with frozen S02 assets held during UI. No S02/S03 acceptance until
their actual ledger conditions close; no new Operator confirmation is needed.

No Python execution is permitted. All authored helper/orchestration/validator/
evidence-processing/JSON/command logic remains Lykn, no handwritten JS/Node,
alternate scripting or shell-logic replacement. No mocks/fake DOM/XHR/service/
CLI, generated-byte or identity edits, permission/safety/staleness/citation
bypass, unrelated compiler/Rust/license changes, merge/rebase/push, remote CI,
publication/release or other-arc implementation. Protect concurrent work.
