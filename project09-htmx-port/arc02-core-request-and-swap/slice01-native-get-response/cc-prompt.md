# CC — Arc02 Slice01 native GET product

Implement this first real `lib/htmx` increment now in Operator-authorized
Autonomous Mode. OpenAI Luna 6/high CC, Sol 6.1/high CDC, separate Luna 6/high
reviewer. Endpoint is Arc02; this prompt is Slice01 only, followed by the next
approved slice without a new permission pause. You are not alone: preserve
Arc08 and unrelated source/planning work.

## Identity, scope and intake

Planning slice:
`/Users/oubiwann/lab/lykn/lang/.worktrees/planning/project09-htmx-port/arc02-core-request-and-swap/slice01-native-get-response`.
Mutable product home:
`/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc02-core`, branch
`codex/project09-arc02-core-request-swap`, initially clean exact
`7c61da5c94f96a2a4323e43602ffdaa422357e1f`.
You own only the source allowlist in the slice plan, source index and owned
ignored target output; CDC owns planning/index. Reviewer reads stable source
only after freeze; root owns in-app browser and isolated full Make gate.

Required-full: this prompt, sibling plan/ledger, source AGENTS.md. Required-section
reads (do not expand them into unrelated full guides): collaboration-framework
3.2 Autonomous Mode/roles, prompt-authoring CC intake, work-verification evidence
strength/independent reviewer; testing Validation Gates; source Lykn skill
Bindings/Mutation, Functions, Types/Pattern Matching, Objects, Modules/CLI and
Kernel-vs-Surface. Source guides: core idioms ID-01 bindings and ID-08 modules;
project structure ID-03 package roots and ID-08/09 entry/reexports; CLI build/dist;
anti-pattern entries for surface forms, receiver-safe methods, cells, typed
boundaries and expression ? versus statement if. Apply only consequential
sections. JS guidance mutable-reference/boundary section applies contextually:
htmx's explicit public mutable details must remain mutable. Read the arc plan's
capability/boundary and validation sections and accepted Arc07 two-case contract.

Required immutable upstream sections at `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`
from `/private/tmp/lykn-htmx-baseline.nAtBUK1S/upstream-core` using git show:
`src/htmx.js` target/attribute helpers (~1300–1406), shouldCancel/native trigger
(~2381–2509,2574–2584,2723–2743), process/bootstrap (~3033–3079,5166–5203),
getHeaders (~3750–3767), request open/responseInfo/onload/send (~4450–4452,
4482–4508,4590–4695), makeEvent/triggerEvent (~3095–3185), response handler
(~4855–5035) and swap/settlement (~1924–2114). Recover complete needed function
boundaries, not the entire 170KB source. Upstream simulated-XHR tests are static
intent only, never execution evidence. Required evidence: Arc01 package gate
and Arc07 `slice02-htmx-caller-and-delivery-contract/artifacts/adoption-and-acceptance-contract.md`
protocol/observed outcomes/cancel distinction; no need to re-read every intake log.

Load the bounded contract visibly, recover truncations, then put a concise
actual readback/coverage in this slice artifacts/reproduction.md before edits.
Do not copy guessed line counts or claim a truncated read complete. No new
approval is needed after coherent preflight. Use normal require_escalated for
scoped outside-root writes/builds/loopback; default read-only roots are not a
categorical block. Model dispatch is explicit gpt-6-luna/high/fork none; backend
self-report may remain unknown, with no inferred substitution.

## Executable implementation spine

1. Use the freshly rebuilt real CLI
   `/private/tmp/lykn-p09-a02-toolchain.MPvGlT/target/debug/lykn` SHA
   `a925ff8b51e11e9d25a47af216f7f082d2941c9d16d6e84a0541cef8dfd749eb`;
   Deno2.9.6 `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, SHA
   `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
   Root's exact-pin native ADT and Arc01 two-entrypoint package preflights passed;
   actual product gates are still required. Keep 72c7 evidence historical.
2. Add actual `./lib/htmx` to root project workspace and contributor import map.
   Create package-root surface Lykn runtime, mod and browser entry. Metadata
   name `@lykn/htmx`, development version, runtime kind, exports `.`→`./mod.js`
   (NOT mod.lykn); no actual SSE export/stub. ESM default/named version/config/
   process and classic global must call the same real runtime. Guard nonbrowser
   initialization, bootstrap normal browser body once, process inserted nodes
   and prevent duplicate/stale activation on explicit process calls.
3. Implement native click GET with supported hx/data aliases, real asynchronous
   XMLHttpRequest and source-backed HX headers/MIME/null body, real target and
   select, source-backed native cancel conditions (a non-form button is not
   canceled; navigable anchors/form submitters are). Keep host references live.
   Partial request support is documented; later Slice02 grows forms/config/body.
   Do not substitute fetch, fake xhr or a fixture callback for product behavior.
4. Preserve the actual response pipeline on the selected plain200 path: normal
   beforeOnLoad/beforeSwap dispatch with live xhr and mutable details; canceled
   beforeSwap returns before flags, accepted mutations are reread, final boolean
   drives swap. Preserve kebab/extension short-circuit semantics where relevant,
   without inventing an extension host. Real DOM target/selection and innerHTML;
   source default added/swapping/settling classes, zero/default20ms settlement,
   inserted control processing. Use explicit return inside statement blocks;
   no unreturned Response helper. Ordinary boolean/control flow is recommended,
   no ADT unless actual source benefit warrants it; public details stay ordinary.
5. Add scoped source README/provenance and actual Lykn test/browser fixture paths
   from the allowlist. Preserve upstream pin and notice verbatim in source
   UPSTREAM and root README (dist copies root README/LICENSE); do not choose
   new licensing or hand-edit generated package files. Document implemented
   subset, missing SSE/full core/typings and normal Lykn user workflow honestly.
6. Compile/lint actual product early, then real lykn build/dist from task root.
   Copy actual stage into a fresh consumer; resolve generated package root and
   actual .js sibling, default/named API and cold safe import. Inspect actual
   declarations, do not promote forwarding shims to typed API proof. Real
   no-import/core resolver+bunder graphs show0 stdlib for none and no SSE for
   core. Product root-only acceptance is distinct from the platform SSE fixture.
7. Adapt shared Lykn-only HTTP/observer fixtures so actual pinned upstream and
   staged candidate ESM/classic use identical markup/projections and mode/counter
   separation. The app import/normal attributes must drive candidate behavior.
   Positive serverResponse mutation and fresh preventDefault cases match accepted
   Arc07 projections (selected fragment, unchanged sibling, no decoy, one GET,
   expected selected trace and canceled omitted flags). Capture real xhr identity,
   native click and repeated process properties. Exercise real fragment HTTP200
   before UI, then reset counters by fresh server. Send root early stable URL
   batches, interaction/ready expectations, PID/session and full served hashes.
   Keep failed attempts separate; do not inject outcomes or mix counters.
8. After focused real gates/source quality, commit the explicit actual source
   files with git commit --only and both contiguous trailers. Do not stage
   directories blindly. Freeze exact candidate and hand ownership for reviewer/
   root full gate. Canonical make check is mandatory on committed candidate in
   real Git checkout; root can run isolated exact-commit copy, coordinating output
   ownership. No broad corpus before candidate, no skipped staleness/citation
   gate. If repairs change source, preserve iteration and rerun affected gates.

No Python execution permitted. All authored helper/script/orchestration/
validator/evidence/JSON/command logic is Lykn, no handwritten JS/Node/alternate
scripting or shell-logic replacement. Native shell/CLI is direct invocation and
simple filesystem lifecycle only. No mocks/fake DOM/XHR/services, generated-byte
hand edits, Git identity edits, broad permission/bypass flags, unrelated Rust/
compiler edits, merge/rebase/push/remote CI/publication or other-arc implementation.

Return first compiling/staged product milestone promptly, then exact source
commit, explicit file list, actual commands/exits/warnings/failed attempts,
real root UI receipts/consumed hashes, graphs, row dispositions and blockers.
Write proposed closing report only once there is actual work to close. CC
claims remain attested until separate review; CDC handles acceptance/retrospective
and next-slice launch. A real blocker needs minimal witness/pin/owner, not a
speculative ticket or arbitrary deferral.
