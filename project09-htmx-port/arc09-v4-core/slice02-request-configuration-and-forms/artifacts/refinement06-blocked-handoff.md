# Post-cap HTML pass — second native oracle stop

2026-12-17. The Operator-approved [iteration06](../cc-prompt-iteration06.md)
authorized exactly four HTML targets and the full existing upstream-first IAB
matrix. That one exception is consumed (original five passes plus one); it did
not authorize another repair. All eight S2 RFs and Arc09 composition remain
open. No further edit, retry, S03 activation, integration or publication follows
from this handoff.
The [independent factual handoff review](refinement06-handoff-review-crc.md)
clears this stopped-state record, not S2 implementation acceptance.

## Delivered correction and retained proof

Source is `c1fd1b50857146d716f44fd5749bab266d2e9077`, branch
`codex/project09-arc09-core`, tree `1ee3e6430a3b8df280f6d3bc08e94a2253a4ffff`.
CDC and distinct Luna/high CRC independently checked its complete diff from
`408960e4`: exactly four `hx-target="#advanced-result"` additions on truthy-action,
empty-action, late-config and novalidate in `examples/htmx-v4/fixture/index.html`.
No other source change; whitespace/trailers/status checks passed. HTML SHA-256
is `6288f904de75c47a6d47e0da7024e89f37bee2d47f79a48d43c3279e84bde5b5`.

Per explicit iteration06 authority and independent input-applicability review,
the original full gate, compiler/package/staging/classic/parser evidence retains
its ORIGINAL source identities and limits in the [prior evidence handoff](refinement05-blocked-handoff.md).
There was no new full check or package rebuild on `c1fd1b50`. The four HTML
attributes do not change those source/JS/lock inputs. Prior incomplete invocation
records and frozen-option attestation remain qualified; they were not repaired
by guessing or silently relabelled as a fresh run.

The new ignored served-root-03 contains exactly 27 files, with only fixture HTML
different from root02; the other 26 files are byte-identical. Its external
manifest SHA-256 is
`fb946f43b26044d1bbe637b1031a0b1c4953457d667ca496babae29507f6a8b6`.
CRC [independently checked](refinement06-source-served-clearance-crc.md) the entire inventory, corrected templated HTML, all 14
actual allowed JavaScript routes (200/type/body identity), health and a pristine
default baseline/empty receipts before release. Guard runId
`cc4dc79a-dce6-4056-b0c4-bfe006ff3d4a` is distinct from the native run below.
Root alone operated IAB; CC/CRC performed no application action.

The [author return](refinement06-cc-return.md) and [complete evidence archive](refinement06-evidence.tar.gz)
retain the source patch, whole root03, manifest, actual guard, raw final receipt,
server log and unchanged previous gate archive. Archive SHA-256 is
`241e5ae6acb361616dafc57b8c131ec950117edec8b8cf91539f924fc7c65804`.

## Actual upstream ESM observations

This is CDC's transcription of root's firsthand IAB transcript, backed by the
preserved original server receipt. No separate operator file or screenshot is
claimed. Tab 166, runId `ca3377f5-4869-4ca7-bc70-f6840d5c9a64`, used exact official
4.0.2 ESM. Startup left the fixture ready.

Ordered rows 1–12 produced eleven matched HTTP 200 ACKs/application entries/
completions plus the separate File-preparation zero-ingress setup action.
These include actual GET/POST/PUT/PATCH/DELETE and both multipart requests,
the repaired truthy/empty-action targets, literal QUERY and early-config.
The two repaired button cases now used `div#advanced-result`; novalidate was
not reached. These are upstream-only observations, not candidate parity or RF
acceptance.

Row 13 late-config was clicked exactly once. The actual request was POST
`/request/late-config?runId=ca3377f5-4869-4ca7-bc70-f6840d5c9a64&tag=early`,
with empty request body and `HX-Target: div#advanced-result`. Response 200 swapped
the actual advanced result; all ten expected phases, strict context/request
identities and `observerChecks` passed. The real server ACK was 409 solely for
`query.tag`. Final entries/completions/ACK records were 12 each: 11 matched and
one failed, settledCutoff 11. Browser warning/error query was empty. No later
action, profile, mode, reload or retry ran.

Final raw receipt body SHA-256 is
`37cf343bb614da5ae6b171b393ace3806dce20e4c037fa44359272e2610488bc`;
headers SHA-256 is
`9c810c72d0a4e50eb9752e3899194a3ceb35f4312aa50c00ba1f87a41700f375`.
Both are retained unmodified inside the archive. PID 68103/session 1874 was stopped
after capture by Ctrl-C, actual session exit 1; port 8139 is free and all 27
inventory entries still verify. Source is clean and no edit/retry followed.

The firsthand CUA calls were “Opening the repaired upstream fixture”,
“Verifying verbs, multipart and repaired targets”, “Checking configuration,
validation and form collection”, and “Capturing the query assertion failure”.

## Independently established cause and scope

Read the [independent exact finding and proposed audit scope](refinement06-late-query-finding-crc.md).

In unchanged fixture `main.lykn:42`, late-config selects `queryKind="late-query"`
without `tagValues`. Its exact URL oracle at 133–134 correctly requires
`runId=R&tag=early`, but the independent tag predicate at 162–166 sees missing
`tagValues` and requires `get("tag") === null`. These two assertions cannot
both pass for the intended request. Upstream ESM line 481 captures the query channel
from initial GET before the config mutation; lines 523–539 preserve that channel
while the method changes to POST and body becomes null. The observed request
is therefore intended upstream behavior; this failure is an internally
contradictory fixture oracle, not a product/runtime defect.

Same-discriminator static siblings are consistent: GET's tags-three row supplies
a/b/c and DELETE's tag-one supplies delete-query; late-query alone introduces
tag without its matching `tagValues`. Other queryKind branches introduce no
tag. Their static reconciliation is not a native pass. A likely minimal future
repair is to declare `:tagValues #a("early")` on the late-query case, preserving
both exact URL and ordered tag assertions. No such repair has been made.

## Decision and remaining scope

The existing exception says no further repair if a new blocker appears. The
Operator can authorize the concrete query metadata correction and dependent
native checks, or leave the arc at this open checkpoint. An optional broader
source-only review before any further correction could reconcile the finite
existing case-spec parameters and every consumed server predicate with fixture
HTML/config stimuli and observer witnesses across the default/profile cases.
It would report confirmed contradictions and timing/evidence risks separately,
use exact upstream witnesses, and propose one consolidated fixture-only scope;
it would create no second implementation, validator/harness, browser stimulus
or product change. This is an unexecuted proposal, not a new gate or permission.

All four default packets remain incomplete (upstream ESM stopped at row 13;
three modes unrun); all twelve startup profiles and candidate S2 native behavior
are unrun. Retain all earlier failures, bounded positive observations and the
existing 1846/128/23/static356 owner dispositions, including the exact selector
split. The full native matrix, independent RF reconciliation, closing report,
CDC retrospective and subsequent S03 opening remain pending. Scope has not
been reduced to make this partial run pass.
