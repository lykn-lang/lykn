# Candidate CC prompt — Slice02 v4.0.2 feasibility

**Prepared/unissued; execution is not authorized by this file.** CDC must
review and issue this prompt after CRC review. Do not start dependent work
before issuance. This prompt is proposed to preserve a concrete handoff and
does not amend the original v2 `cc-prompt.md` or its accepted results.

## Objective and boundaries

Complete four bounded, real-substrate feasibility sentinels for Project09
Arc01, using the exact upstream htmx v4.0.2 checkout at commit
`b3ad39a947fe6ee48dd5e9958959e24964dac430` and the assigned Lykn source home
`release/0.6.x` at `c12e0da7373079be16b7f06a6cf45687a486242c` (repin only by an
explicit CDC amendment). The four sentinels are: (1) native request/context,
mutable pre-encoding hook, fragment selection, sibling preservation,
cancellation and real error; (2) superseded response race plus browser
back/forward with server-proven history re-fetch; (3) finite POST SSE ownership
release plus distinct persistent GET named/unnamed behavior, cursor/reconnect
and cleanup; (4) actual Lykn build/dist, host interop and fresh staged package
consumers for no-import, root, root-plus-SSE and broken-sibling control.

The full operational observables, rationale and caveats are in the reviewed
`../artifacts/v4-feasibility-handoff.md`; use its four sentinel descriptions. This is a
bounded feasibility task, not full parity, general tree-shaking, CDN, complete
type-quality, every-format, application-adoption or release acceptance. No
external consumer identity/private path, source product edit, package
publication, release, push or remote CI is authorized. Preserve existing
concurrent changes. Work only in an explicitly owned scratch/feature location
issued by CDC; planning remains read-only unless CDC separately authorizes
planning import.

## Required reading and frozen inputs

Before authoring, inspect live worktree/branch/status and reread current
AGENTS.md and the current repository `skills/lykn/SKILL.md` and relevant guides
from the explicitly named source home/branch. Read project09 project, Arc01,
Slice01 and Slice02 plans/ledgers, the Slice01 v4 candidate close, manifest,
contract matrix and feasibility handoff, plus original v2 prompts, report,
CRC disposition and source identity inputs. Read Lykn package/module/build and
browser interop guidance. Record exact full identities and any change since
this candidate. Do not rely on `/private/tmp` persistence: reproduce required
identity directly from the pinned Git commit and registry asset supplied by
CDC.

Slice01 denominator readback: 88 configured runner files; 1,846 lexical
declarations (1,844 non-skipped and two explicit skips); two trigger loop sites
with two alternatives each counted as potential dynamic registrations
separately; 27 manual paths; three test/lib support files; 128 reference files;
30 docs/extension/navigation files; 17 source extension files; 73 shipped
registry files. These counts are different populations. The census does not
claim execution or outcomes. Preserve all original v2 HF-01–04 evidence and
source contexts without rewriting their status/history.

## Evidence method

Use the in-app browser and a real Lykn-authored loopback backend for native
network and browser observations. Preserve server receipts, exact request and
response data, browser DOM/event states, build/dist output paths and actual
command exits. Do not run upstream package installs. Do not use a mock/fake
server, test fetch mock, simulation of browser effects or handwritten JS as
acceptance evidence. Mocks may only be inspected as source-test provenance.
Keep every failed, inconclusive or partial attempt and leave affected ledger
rows open.

Use Lykn for all new helper, script, orchestration, validator, evidence
processing, JSON and command-construction logic. Native shell/CLI may perform
direct invocation and simple filesystem lifecycle only. No Python execution is
permitted; no temporary parity exception is authorized. No npm install or
manual JavaScript implementation is permitted. Do not conceal unsafe flags,
permissions, warnings, command failures or unrun gates.

For package claims, build and stage from the current assigned Lykn source with
actual `lykn build` and `lykn dist`, and preserve the actual binary/compiler
identity, invocation, generated files and errors. Test generated package output
from a fresh consumer. Require actual resolver evidence and retained/bundled
body or runtime evidence for no-import, root, root-plus-SSE and a broken
sibling control. Probe cold ESM, browser ESM adapter, classic global, extension
registration/order, duplicate behavior, repeated imports and separate
instances. Do not substitute historical v2 outputs. Root source Deno metadata
at the frozen Lykn commit exports only `./mod.js`; upstream README's cold ESM,
browser.js global and Deno IIFE commands are separate forms. Treat a new
fixture as a bounded proposed package shape, not an existing source feature.

## Required source discriminators

Core source cancels ordinary response flow when `before:response` is cancelled
(`src/htmx.js:596`), skipping `response.text()` and ordinary `after:request`,
then awaits `ctx.extensionPromise` (`:626–638`). SSE creates that promise and
returns false (`src/ext/hx-sse.js:382–398`); releaseOn/hx:release resolves
request ownership before stream completion (`:118–135`, `:290–327`). Use
directly observed indicator, queue, or finally cleanup effects for release;
do not use an assumed `after:request` event. Distinguish finite POST stream
message-before-EOF from persistent GET named/unnamed behavior. The server must
observe Last-Event-ID for ordinary, inherited, empty-reset, id-only and ignored
NULL-containing IDs. Empty ID clears the reconnect header; NULL is ignored;
server replay is server-owned. Do not infer client replay/deduplication from
mocked upstream test logic.

Source `registerExtension` returns false for blocked/duplicate, and successful
fallthrough is undefined (`src/htmx.js:230–238`); declaration says void
(`src/htmx.d.ts:733`). Preserve source/type difference. Cold upstream ESM
initializes against document before its guarded window adapter, so upstream
does not prove browser-global-free cold import. Preserve these distinctions in
the result.

## Close and evidence package

Map every actual observation to V4-HF-01 through V4-HF-04 and stable V4-* rows.
Record commands, tool/compiler identities, source hashes, environment and
actual outcomes. Separate proposed-done attestation from independently
reproduced verification. Leave any criterion unsupported by the real
substrate open; state precise gaps and re-entry owner. Do not change v2 row
statuses. Return the exact authored file list and freeze candidate output for
fresh independent CRC. CDC performs disposition and any planning import.

The source repository has no Makefile validation for planning packets. Source
`make check-cited-paths` scans committed source docs and AGENTS only; it cannot
validate this planning candidate. CRC must inspect changed relative planning
links and anchors directly. Do not create a replacement link checker.
