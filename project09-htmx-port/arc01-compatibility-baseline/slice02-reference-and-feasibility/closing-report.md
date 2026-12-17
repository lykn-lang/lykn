# Slice02 closing report

The approved [reference and feasibility proof](slice-plan.md) is complete.
The Luna/high implementation receipt and the coordinator's browser run cover
the same pinned inputs. All four rows passed under
[independent review](crc-verification.md).

| Row | Status | Observed result |
| --- | --- | --- |
| HF-01 | done | Real upstream 2.0.11 and SSE 2.2.4 performed a native-click GET, selected-fragment swap, named SSE message and terminal close in-app. |
| HF-02 | done | The Lykn ESM and classic IIFE specimens performed the same bounded flow. The staged compiler and emitted browser modules passed the valid-source checks. The failed callback emission is retained. |
| HF-03 | done | Actual `lykn build` and `lykn dist` staged `./lib/htmx`. A fresh Deno consumer resolved root and SSE via the generated Deno map and used the compiled helper. The missing-sibling control failed at real resolution. |
| HF-04 | done | No import, core only and core plus SSE retained 0, 2 and 3 package bodies. Runtime outputs and raw resolver graphs distinguish all three. |

The [reproduction recipe](artifacts/reproduction.md) indexes the fixture
sources, resolver receipts, generated export maps, retained-body and compiler
diagnostic excerpts, browser receipt and per-run hashes. The comparator
accepted the original expectation and rejected a changed expected fragment.
The [retrospective](cdc-retrospective.md) records the planning follow-through.

## Bubble-up to the arc

Arc02 can use compiled `.js` sibling specifiers. The package gate does not
require the Project08 #11 fix for `.lykn` spelling. The generated Deno manifest
supports the planned root and opt-in `./sse` shape. The separately generated npm
manifest has only the root export. Arc05 owns final distribution, declaration,
global API and build verification and should consider that observed difference.

The compared flow is one real browser interaction, plus a local package
proof. Browser evidence covers the in-app surface. Downstream application policies,
extension registration against a ported core, release browser coverage, and
upstream suite execution remain in the later parity and consumer gates. No
source, registry or live downstream application change is part of this slice.

## V4 iteration07 accepted close

2026-12-16. The historical v2 close above is preserved as its exact2270-byte
prefix (SHAe6b07b28fcc99e6766084aded504ee5ed9fe0b1f875f2a6a46fcd9c99a68d076).
The doer proposal below is retained verbatim; its pending language describes
its issue state. Assigned independent CRC accepted all four HF rows in the
[close review](artifacts/v4-feasibility/iteration07/independent/records/proposed-v4-close-review.md),
SHAf291f60cd526b2ac0a856119af63de6220e8ce361ff9068a79b6262de9d7e5dc,
with [current row/correction disposition](artifacts/v4-feasibility/iteration07/independent/records/final-disposition-addendum.md).
[The durable packet](artifacts/v4-feasibility/iteration07/README.md) contains
all source/output/primary/raw evidence and lossless reconstruction checks.

Precision at adoption:1/3/4 are TOTAL Deno graph modules;0/2/3 are PACKAGE
modules, not body counts. Original retained complete IIFEs are72/266/400bytes.
No new consumer measurement is claimed. The cwd incident refreshed ignored
generated outputs in another checkout; tracked source was unchanged, prior
output bytes are unknown, and nothing there was cleaned or used as evidence.
[Slice retrospective](cdc-retrospective.md#v4-iteration07-closure-follow-through).

# Slice02 proposed v4 closing addendum — iteration07

**Status: doer-proposed complete; independent acceptance and canonical close are pending.** This is a proposal for CDC/CRC review, not a canonical planning edit. The historical S02 `closing-report.md` is preserved byte-for-byte as the original v2 close. Append this as a clearly dated v4 addendum only after the independent Arc01 CRC signs the affected row and composition dispositions. Preserve iteration01–06, all failures, rejections, cap history, and the single explicit post-cap iteration07 authority. This does not authorize an iteration08, source/product integration, publication, push, or next arc.

## Final candidate and reproduction record

The composed iteration07 candidate is the 32-input final union, with full source/build/dist manifest SHA-256 `fa9c36adade61e8b12bd3dd04a818b7735d20cb06b026ce1a056d929b210a0f5`. It comprises 32 inputs (28 Lykn), 33 generated build files and 63 dist files: 128 files total. Independent CRC re-copied and verified all 32 inputs, independently ran `lykn build` and `lykn dist`, found the build tree byte-identical, and found only the two time-varying generated `.build-stamp` differences in dist. No shared reader/library, accepted marker source/build output, or marker package code changed.

The author checks and raw logs remain under the separate B/D and C candidate roots; root's six D and four B/C browser receipts and direct JSON cutoffs remain in the in-app and run-record roots. Preserve those original roots immutably. The independent source/build/runtime reviews are under `/private/tmp/lykn-p09-v4-s02-iteration07-crc.20261216/records/`: `final-union-generation-review.md`, `c-protocol-runtime-review.md`, `d-besm-cclassic-runtime-review.md`, and `final-disposition-addendum.md`. The final union review notes a corrected command-output wording incident and an accidental dist invocation from the canonical checkout; both are transparently retained in the CRC addendum and were not cleaned or rewritten. No source tree or tracked canonical source was changed by that event.

Primary runtime evidence retained by root (SHA-256): B classic receipt `1658db8f7db718b5a37b5f4e04e9c7aa5390c867de0c476ac3d477bf3a9504e2`; B ESM `2263b70aa06aa5e0d787dacbd459ef0602242254871ba6053ba68496403f3a56`; C classic `1d6b1f4a8bffc5074c490c6d5f2bcc5574c352a654cf525264ad92f888cc3f7f`; C ESM `0b233d9b0001e3b3821d4040850dc51a5f4768dc691b67b1dae2c2a66ecd212c`; D six-case receipt `c0e60e62499da11b2582db3e679c07fd7854e207ebffcfca2c5c59e86ce5c61f`. Their full paths are `/private/tmp/lykn-p09-v4-s02-iab.3aedx0zw/hf01-iteration07-b-classic-iab-receipt.md`, `hf01-iteration07-b-esm-iab-receipt.md`, `hf01-iteration07-c-classic-iab-receipt.md`, `hf01-iteration07-c-esm-iab-receipt.md`, and `hf04-iteration07-d-six-cases-iab-receipt.md`. CRC independently verified their primary/raw pairings as described in its reports. The final union complete inventory is 128 lines at `/private/tmp/lykn-p09-v4-s02-final-workspace.iteration07.20261216/records/complete-file-inventory.txt`; its source-input manifest is 32 entries with SHA-256 `6ec78cab933a49299114d461d51d22eb207b561d2842061013fa23546e59bf47`.

Proposed canonical artifact inventory (copy or link only after CDC/CRC approval):

| Proposed directory | Contents |
| --- | --- |
| `artifacts/v4-feasibility/iteration07/bd-candidate/` | Frozen 120-entry B/D manifest and inventory, intake/command record, generation failure disclosure, exact native-ready packet, final raw gates and source/build deltas |
| `artifacts/v4-feasibility/iteration07/c-candidate/` | Frozen C source/output manifest and inventory, protocol client/source records, bounded command logs and exact native-ready packet |
| `artifacts/v4-feasibility/iteration07/composed/` | 32-input final union manifest, 128-file complete inventory, independently reproduced generation and changed-byte/applicability comparisons |
| `artifacts/v4-feasibility/iteration07/runtime/` | Primary B classic/ESM, C classic/ESM and D six-case receipts; direct JSON cutoffs; actual C client/server wire output and receipts |
| `artifacts/v4-feasibility/iteration07/independent/` | Independent CRC reports and final row/applicability/composition disposition, including disclosed limits and corrections |

Keep raw provenance paths, SHA-256 values, command stdout/stderr/exit, warnings and actual denominators with each archived record. Do not replace source or output trees with abbreviated prose. The original v2 close, original review, issue01 and numbered refinements remain unchanged historical evidence.

## Proposed HF row disposition

| Row | Proposed iteration07 disposition | Evidence and limits |
| --- | --- | --- |
| HF-01 | **Doer-proposed satisfied at the exact bounded iteration07 specimens; independent row acceptance pending.** | B classic and ESM receipts show the actual held-A readback before B, actual A abort/no response and B 200, distinct request identities, one-pane/sibling retention, ordinary history actions and native Back/Forward refetch. C classic and ESM show finite POST control, a single held first persistent GET released once, named/generic dispatch, cursor/reconnect, UTF-8 rendering, targeted close, drain and cleanup. The actual C protocol run exercised both `/streams/receipt` and `/streams/ack`, recorded server-side five-second reader `TimeoutError`, awaited cancel settlement, lock release and unlocked body, with no cleanup errors. The actual wire response was HTTP 500 with `Internal Server Error`; the bounded TCP read timed out. The helper's `eof:true` conflates timeout with EOF, so this is **not EOF/disconnect proof**. Browser receipts do not establish browser read segmentation or `waitUntil` behavior. B's late-A evidence is the server-side response attempt only, not delivery to the client. Keep B modes and each C mode as separate specimens/services. |
| HF-02 | **Retain independently accepted done status at exact candidate03 scope, subject to final byte/dependency applicability.** | The original accepted four native interop probes and source/served module evidence remain applicable because their exact source and dependencies are unchanged. No iteration07 HF-02 rerun or expanded htmx/SSE implementation claim is made. Preserve the original candidate03 manifest and receipt. |
| HF-03 | **Retain independently reproduced done status at its exact package/consumer scope; iteration07 final-union generation independently reproduced.** | The prior marker graph has its original 1/3/4 module counts, total 0/2/3 package body counts, and 72/266/400-byte original bodies. Those consumer/runtime observations were not rerun and remain attached only to the exact original inputs. The marker source/build are byte-identical; the marker dist difference is generated stamp-only. The final union has two generated dist stamps that vary while staged code/metadata match. No broader declaration quality, package format, registry or publication claim follows. |
| HF-04 | **Doer-proposed satisfied for the bounded iteration07 delivery cases with the recorded external native error-class/order guard; independent row acceptance pending.** | Six fresh-tab cases have actual native `Window` error counts `0/1/1/2/0/1`, six unique run IDs, one action and one receipt per case, zero receipt errors, matching successful real request/finally/cleanup, and no success marker on the three deliberately unexpected-error variants. The early SSE `ReferenceError` came from exact same-origin `/upstream/hx-sse.js` before core load. Each injected error was an actual `Error` with marker `delivery-unexpected-error-marker` and exact same-origin `/browser/delivery-error-stimulus.js`; the three additional-error policies rejected after cleanup. The source waiter itself matches marker and full URL but does **not** enforce Error class. The independent/root raw-event guard establishes actual class and ordering for these runs; do not attribute that guarantee to the source helper. Arc05-owned product/API/declaration/notice concerns remain separate. |

Retain previous accepted package/HF02/A evidence only at exact-byte and dependency applicability. Do not rerun or broaden unchanged proofs solely because a neighboring fixture changed. The old package's 1/3/4 graph, 0/2/3 output, and body-size measurements above remain historical original-package observations, not new final-union measurements.

## Higher-scale evidence, open limits and routing

Preserve the prior HB-01 disposition at **static composition only**. HF specimen receipts do not establish a combined router. HB-02/HB-03 and Arc01 closure remain subject to the fresh independent Arc01 review of exact composition and criteria; no row becomes accepted from this proposed author report alone. Route remaining HF/HB evidence or unresolved closure criteria back to the **assigned Arc01 CDC/CRC**. Bubble up any finding through that owner with source, affected criterion, evidence strength and re-entry condition; do not silently drop it or pre-assign it to Arc02/Arc05/Arc09. Arc05 ownership remains relevant only to its separately named package/API/declaration/notice gates.

The four operator-authorized fixture remediations have actual native observations and final-union generation evidence. Their row disposition remains **proposed** until the independent CRC explicitly accepts each affected HF row and signs the final composition. Keep the one post-cap authority and five-refinement history intact. No reset, extra pass, product/source integration, release, publication, push or next-arc work is implied.
