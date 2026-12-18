# Iteration08 — full-ledger bound blocks the detached check

2026-12-17. All eight S2 RFs and ten arc composition rows remain open. The
exact [approved patch](fixture-audit07-proposed.patch) landed at source
`30628452200b627b474c8df677cd47da5a994450`, tree
`0c92b2b61d3cfffdeabb716a0b23cc51b76db832`, on
`codex/project09-arc09-core`. Only its two authorized fixture files changed;
source remains clean. The new blocker is in fixture receipt consumption, not
an observed htmx product failure. No further edit, test, server/browser rerun,
S03, push, integration or silent cap reset is authorized.

## Checks, frozen bytes and real native boundary

[CC return](iteration08-cc-return.md) and [independent corrected readiness](iteration08-readiness-crc.md)
identify the actual checks. Source check/lint, a real standalone example build
from a full byte-identical isolated workspace, and pinned esbuild0.25.5 parse
of its two changed JS outputs all exited0. Product/compiler/package inputs
were unchanged; retained gates keep their original revisions/strengths.
Built main is8c5a705985d0c4ab21e218f2df680d505c8b5062fec54025a9e2bebfb63398df,
observer49a1bc93d333c9f3f0367b1d5a65c4e0e90d7513556ea12ec3cb214cb1d73db4.
Root04 has27 files, exactly those two JS replacements versus root03; its
manifest SHA-256 is
`7757fee93380057b4a2a476cb6842533afba61e8bd872d1e6425d12d8b2f7f79`.
All14 intended JS routes and pristine baseline were independently verified on
the final correct server before root IAB.

This observation is CDC's transcription of root's firsthand IAB transcript,
backed by the original raw server receipt. Root exclusively operated tab168,
upstream ESM runId `33fc1b34-2210-43ff-9cb7-ca49529eb585`. Default rows1–40
passed:30 application entries/completions,38 accepted ACKs,31 finally witnesses
and two setup-only actions. The late-query case and six cleanup-protected
no-request cases passed. Row30 independently showed scoped chosen text
`actual response for /request/inherited`, absent decoy and retained outside
identity. Application418/204 both yielded accepted ACK200.

Row41's UI control was clicked once. It failed inside its FIRST receipt read:
`RangeError:receipts-response: receipt body exceeds 65536 bytes`. The retained
source node was NOT clicked, and no row41 ACK or new application request ran.
Full received JSON was152364 UTF-8 bytes. Final counts remain30/30/38,
settledCutoff30, last accepted source `inserted-button`. Only the expected
malformed-HCON console diagnostic appeared. No profile or other mode ran.

Raw body SHA-256 is
`d72a502e8202695a5a3d1b645a748c50ad7aa7a707e0731cdf6e5e331a6f750e`;
headers SHA-256 is
`90e63c86913d283d17d41eb7cef2e5cd824fba1f323cc6ba9eb91094395eeeb7`.
The [evidence packet](iteration08-evidence.tar.gz), SHA-256
`dfbc2bbb085e9bb22c46289e4f4d658dff54433f8327f09c492d90f1cfce63a0`,
retains original bytes, gate/launch records and prior guard incidents. Its
nested original packet remains unchanged. The [provenance addendum](iteration08-provenance-addendum.md)
distinguishes original saved files from tool-transcript evidence: no separate
raw server stdout/stderr file was saved. Listening/bind/interrupt output and
the workspace comparison command/result are transcribed, not reconstructed
raw logs. Correct server
PID66865/session45201 was stopped after capture, actual Ctrl-C exit130; port8139
is free and root04 inventory/source remained unchanged.

Readiness-only incidents are preserved without calling them native failures:
default-sandbox bind denial; an escalated README launch from the wrong cwd,
stopped before HTTP; and an incorrect classic argument that served the ESM
browser entry. CRC's premature mapping-based CLEAR was withdrawn; the process
was stopped before app/browser action and the final guard checked the intended
IIFE versus module separately. None changed source or approved fixture bytes.

## Independent cause and audit limitation

[The independent finding](iteration08-ledger-bound-finding-crc.md) traces
`verify-detached-source`→`read-receipts`→bounded-json-body. It fetches the full
cumulative `/receipts?runId=...` before and after a retained-node click but
consumes only `applicationEntryCount`. The server serializes every entry,
completion and verbose ACK snapshot; the unchanged reader enforces65536 bytes.
At the real full-order checkpoint152364 exceeds65536, so the first read fails
before product behavior can be exercised. The prefix profile reuses this same
helper after the default sequence and would face the same growing ledger;
that is prospective, not an observed profile failure.

**Our prior44-row source audit missed this producer/consumer size interaction.**
It accounted for individual stimuli/oracles and the count comparison but did
not reconcile cumulative serialized ledger growth with the shared reader's
resource bound. The preserved audit's no-gap assessment for this shared path
is superseded by this actual evidence. Keep the prior record; do not describe
the failure as detached cleanup, source-click, candidate parity or full-matrix
failure. The first40 passes do not close S2 or establish candidate behavior.

## Prospective bounded fixture plan — not implemented

If separately approved, change only the existing receipt producer/consumer
contract in fixture main/observer:

1. Add an opt-in `view=count` branch on existing `/receipts`, retaining the
   ordinary full JSON route EXACTLY for archival. Compact view requires an
   existing runId, echoes that validated runId, and returns the same authoritative
   GLOBAL `applicationEntryCount` scalar. Do not compute a filtered/deduplicated
   per-run count, duplicate state, use `/baseline` after traffic (it correctly
   returns409), reset counters or raise/remove the65536-byte read limit.
2. Only the shared detached-check reader requests this compact view. Keep the
   existing timeout/bounded transport; validate response200, exact echoed runId
   and nonnegative safe-integer count before use. Missing, malformed or wrong-run
   data must fail, never become a zero/default success. Preserve both real reads,
   actual retained-node click,250ms window, zero-ingress comparison and server
   ACK delta oracle. Prefix still waits for its first accepted ACK and requires
   the second real accepted ACK; labels/helper resolution are not proof.
3. Preserve all44 actions, case IDs, mode order, literal wire/DOM/phase checks,
   source/project/tool pins and raw full receipt capture. No product, body-reader,
   protocol fake, package, dependency or broader API change is proposed.

Recovery acceptance should require the real full-order upstream run to retain a
full archive STILL larger than64KiB while the compact response is small and
contains the matching actual counter. Row41 must then perform its real click,
show unchanged traffic count and accept the missing default ACK (39 total,
30 applications/completions,31 finally). On that same mode process the prefix
profile must accept its first ACK, perform the real detached check, and accept
its second ACK with no extra ingress. Remaining profiles and all other full
modes must pass the unchanged matrix (planned43 ACKs/33 applications per mode).
New counter-view code needs exact independent source/emission/real-wire and
fresh served guard checks; unaffected evidence may be retained only by identity.

This is a precise plan for an Operator decision, not another implementation
assignment. Do not fabricate large history, replay a mocked ledger, widen the
read bound or seed/reset state to avoid the real cumulative case. All native
data and accepted first40 observations remain available; row41, all12 profiles,
the three other default modes and independent RF/arc acceptance remain pending.
