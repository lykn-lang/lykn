# Independent scalar setter order correction

Issued after fresh independent review of exact source
`ecb1f3de53d56e03994e585294ed71b906bdfa1d`. The current property set trap
uses FormData.set for scalar assignment, preserving an existing key's first
position. Pinned upstream formDataProxy deletes that key then appends the
replacement, moving it to the end. The prior push/new-extra case does not
exercise existing-key replacement. This is a real source finding against
ordered public request semantics, not a request to redefine the oracle.

Repair only the property set trap with delete+append. Keep the exposed native
FormData.set method's normal behavior unchanged. Extend the real mutation
callback with an existing note assignment and compare exact ordered wire
against upstream, staged ESM and representative true classic. Retain earlier
push, status, native form and no-swap receipts as separate observations; do not
call the new revision fixture-only because runtime code changes.

Compile/lint/build/dist, generate the genuine IIFE after staging into the
dedicated fixture output, verify actual HTTP200/body/hash, and freeze a scoped
source commit while the server/bytes stay unchanged. Git commit itself does
not require stopping UI. Send full native Git SHA immediately so independent
delta review and root's no-dist/canonical gates run during targeted UI. If a
further defect appears, preserve it and make another scoped repair commit.

The intermediate observer-only source was
`d5fede2a5b9d2a595db712ad6091170b268b9ea7`; root did not dispatch its proposed
Make gate. Prior ecb gates are real provisional evidence, not final revision
acceptance. All RQ rows still require separate independent/CDC reconciliation.

No Python execution is permitted. All authored helper/orchestration/validator/
evidence-processing/JSON/command logic is Lykn, no handwritten JS/Node,
alternate scripting or shell-logic replacement. No mocks/fake DOM/XHR/service/
CLI, generated-byte or identity edits, permission/safety/staleness/citation
bypass, unrelated compiler/Rust/license changes, merge/rebase/push, remote CI,
publication/release or other-arc implementation. Preserve concurrent work.
