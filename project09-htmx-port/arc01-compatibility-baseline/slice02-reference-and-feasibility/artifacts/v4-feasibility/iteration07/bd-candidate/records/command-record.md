# Iteration07 B/D command record and intake

Date: 2026-12-16. Owner: B/D CC. Candidate root:
`/private/tmp/lykn-p09-v4-s02-bd.iteration07.20261216`; source candidate:
`/private/tmp/lykn-p09-v4-s02-bd.iteration07.20261216/source-workspace`.
Immutable baseline:
`/private/tmp/lykn-p09-v4-s02-final-workspace.20261216/source-workspace`.

## Intake and authority

The complete iteration prompt is
`/Users/oubiwann/lab/lykn/lang/.worktrees/planning/project09-htmx-port/arc01-compatibility-baseline/slice02-reference-and-feasibility/cc-prompt-iteration07.md`
(203 lines, read in bounded portions). The complete S02 slice plan (424 lines),
ledger (61), open handoff (144), final handoff CRC (58), assembly packet (186),
and native route source map (95) were read. Baseline manifest verification from
its proper root returned 115/115 `OK` (29 inputs, 29 build outputs, 57 dist
outputs); the earlier wrong-CWD attempt returned missing paths and was a
path-scope error. See `intake-readback.md` for the full source-cited contract
readback. Only B/D fixture Lykn sources were changed; no C files or shared body
reader, planning/source checkout, browser or server were touched.

Source guidance read: Lykn `skills/lykn/SKILL.md`,
`docs/guides/09-anti-patterns.md`, and `docs/guides/07-async-concurrency.md`
from source worktree `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, branch
`release/0.6.x`, commit `c12e0da7373079be16b7f06a6cf45687a486242c`. The applicable
installed JavaScript/Deno async guidance was read at
`javascript-deno-guidelines/guides/07-async-concurrency.md`, lines 1–420,
448–560, and 690–875 (event-loop ordering, timer tasks, async sequencing,
cancellation, and Web Streams). Error guidance was read at
`javascript-deno-guidelines/guides/03-error-handling.md`, lines 1–110,
238–421, and 617–735 (Error objects, selective catches, rethrowing, cleanup in
finally, promise rejection handling, fire-and-forget, and boundary validation).
This generated JavaScript is inspected output only; no JavaScript logic was
authored. Work-verification, testing validation-gate, and prompt-authoring
guidance informed the evidence and freeze process.

## Contract readback

1. **B — native Response and after:swap dispatch.** Prompt §B and open handoff
   condition 1 require the awaited file-serving path to resolve to a native
   `Response`, with the generated route accepting it, and require every used
   asset/module GET to be checked by status, content type, and exact body SHA
   before browser work. The replacement node can detach the original trigger;
   the core dispatches `htmx:after:swap` on `document` in that case. Both B
   after:swap listeners therefore bind to `document`, preserving the other
   history/race identity, request and ACK oracles. Native held-A/ACK/B/late-A/
   retained-pane/back-forward checks remain root-owned and stop on wrong or
   missing ACK, wrong flow, or the stated deadline.
2. **D — actual native error events and terminal gate.** Prompt §D and open
   handoff condition 4 require clean classic/ESM runs to have zero actual
   `Window` errors and the early SSE negative to have exactly its source/order
   verified `ReferenceError`. For each completion policy, the separate fresh
   unexpected-error route must finish the genuine request and cleanup, then
   schedule a compiled Lykn callback that actually throws an `Error`. The
   actual event must match its exact marker, Error name/message, and full
   same-origin source URL; the common terminal gate runs before observer
   disposal. Bounded timeout or mismatch is a failure diagnostic, never clean
   success. Negative receipts retain the real successful request result and
   cleanup evidence alongside the terminal rejection/policy fields. No event
   or receipt is synthesized.
3. **Preservation and limits.** Original accepted oracles and source-only Lykn
   fixture logic remain intact. No Python, handwritten JavaScript/Node, mock,
   generated edit, install, server, or browser was used. Existing B/D evidence
   does not close any arc/slice criterion; independent CRC and native browser
   checks are still required.

## Commands and outcomes

All compiler commands used the pinned Lykn binary
`/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn`
(SHA-256 `0691ccafa38fbfdd188d7b1f70c8a7f76f9d0ec5ff3a379d06d2542b317d3dbc`,
version 0.6.0), with target `htmx-fixture` inside the candidate. Explicit
`DENO_DIR` was under `records/deno-dir`. Raw stdout, stderr and exit files are
retained per command. Final candidate outcomes: `fmt --check`, `check`, `lint
.`, `build`, and `dist` all exit 0; pinned Deno checks for changed server,
observer, stimulus, classic and negative outputs exit 0. The direct browser-root
ESM check exits 1 with TS2307 for the intentionally browser-served
`file:///upstream/htmx.esm.js` URL; exact raw evidence is in
`deno-check-browser-esm.{stdout,stderr,exit}`. It is a known browser-route
resolution limitation and not represented as runtime evidence.

During iteration, one emitted-JS Deno check found invalid output from a
conditional nested in an assoc field. The Lykn source was corrected to build
the cleanup error list with the supported concatenation expression, then
reformatted/rebuilt and the final focused Deno checks passed. Preserve this as a
real corrected generation failure, not as a final candidate failure.

Pinned Deno is `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, version 2.9.6,
SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.
Upstream assets: classic `htmx.js` SHA-256
`2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3`, ESM
`htmx.esm.js` SHA-256
`de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83`, and SSE
`ext/hx-sse.js` SHA-256
`e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39`.

The complete source/build/dist inventory and SHA manifest are
`tree-inventory.txt` and `source-output-manifest.sha256`; manifest check records
all 120 entries `OK`, exit 0. Source input comparison confirms exactly seven
existing B/D Lykn files changed plus new `fixture/delivery-error-stimulus.lykn`;
the shared reader and library inputs are unchanged. Build/dist diffs are retained
as evidence. The immutable baseline is unchanged.

## Native authority boundary

Do not start a server or browser until root records the independent CRC release.
Root owns native execution and the in-app browser. The exact commands, routes,
asset-verification requirements, ordered cases, markers, and stop conditions are
in `native-ready-packet.md`. There is no authority here to publish, push, or
integrate.
