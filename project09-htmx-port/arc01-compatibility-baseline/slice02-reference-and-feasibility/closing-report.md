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
