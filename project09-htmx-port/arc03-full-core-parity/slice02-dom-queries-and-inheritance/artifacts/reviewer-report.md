# Independent S02 review — DOM queries and inheritance

Date: 2026-12-14  
Reviewer: independent S02 reviewer  
Source branch: `codex/project09-arc03-core-parity-verified`  
Reviewed source: `388ce36794c6cf5127f8db61d6faa3ad1a717d96`  
Baseline: `1539449b40084f9973a742a71a456ed20d790a6a`  
Frozen upstream: `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`

## Verdict

I accept all six bounded S02 ledger criteria (DQ-01 through DQ-06) at the
scope written in the ledger. This accepts the S02 slice's query and
inheritance contract; it does not accept the full Arc03 arc or the 862-case
full-core denominator. In particular, later owners retain trigger-dependent
`hx-disinherit` case 84, boosted cases 100/117/131, and the other capabilities
explicitly assigned by the arc plan.

The final candidate is clean at the reviewed SHA. The independent root receipt
records exact final `make test-suite` and canonical `make check` success:
1,662 tests and 76 steps in both; `make check` also reports 482 documentation
tests. The final browser receipt contains 101 native clicks and 101 direct
receiver reads across frozen attempts. These are separate forms of evidence;
the test totals are not a substitute for the native behavior map.

## Criterion findings

### DQ-01 — target selectors

Accepted. The 17 frozen `hx-target.js` declarations retain individual
assertion dispositions in the case map and root receipt. The source mapping is:

| Upstream line | Behavior disposition |
| --- | --- |
| 11 adjacent element | Retained applicable S01 witness; not counted as a new S02 click. |
| 20 parent element | Corrected S02 `target-parent-css` pair at `0b02925c`; pre-click actual button parent and own CSS target were inspected, and the independent `swap-target` competitor stayed unchanged. |
| 29 `this` | Retained applicable S01 witness. |
| 38 closest | Positive extended closest pair; intended closest DIV receives the response. |
| 47 closest wrapper | `query-closest-wrapper`; intended closest DIV receives the response. |
| 56 find | Positive plain `find span` case `query-find-plain` at `1a64a514`; the first matching descendant receives the response and the competitor remains unchanged. |
| 67 find wrapper | Corrected positive `find <span/>` pair at `2ebc3d21`; actual descendant is selected and competing descendant is unchanged. The earlier no-descendant attempt remains a negative-only failure, not positive evidence. |
| 78 inner CSS | `query-inner`; selected inner DIV changes, competitor stays untouched. |
| 87 inner wrapper | `query-inner-wrapper`; selected inner DIV changes, competitor stays untouched. |
| 96 invalid target | Retained applicable S01 negative targetError/no-request witness. |
| 104 data alias | Retained applicable S01 witness for the `data-hx-target` alias. |
| 113 next selector | Corrected `query-next` pair; only selected next target changes, before/after competitors remain unchanged. |
| 132 next wrapper | Corrected `query-next-wrapper` pair with the same competitor controls. |
| 151 previous selector | Corrected `query-previous` pair; immediate previous target changes and competitors remain unchanged. |
| 170 previous wrapper | Corrected `query-previous-wrapper` pair with the same competitor controls. |
| 189 next without selector | `query-next-plain`; selected next element changes and competing siblings remain unchanged. |
| 208 previous without selector | `query-previous-plain`; selected previous element changes and competing siblings remain unchanged. |

The first parent attempt under `1a64a514` was sibling-shaped despite its route
name; the receipt explicitly withholds it. The later `0b02925c` correction
uses an actual parent and is the evidence used here. Likewise, the first
`query-find` attempt under `fd1e256a` had no matching descendant. It remains a
recorded negative-only attempt; `2ebc3d21` supplies the actual positive and
separate negative routes. Query ordering is separately witnessed: a special
query wins over an earlier CSS candidate, and the CSS candidate remains
untouched. The native `window` target case is a deliberate non-Element
request-boundary negative: targetError, unchanged DOM, zero requests.

### DQ-02 — disinherit and local values

Accepted. The first five ordinary disinherit declarations have source-shaped
native outcomes: baseline, single attribute, multiple attributes, all
attributes, and same-element own-value behavior. The baseline/single/multiple/
all source-shaped cases were observed at `268508ba`; the own-value route first
failed because a duplicate Lykn fixture match returned an older response.
That failed observation remains recorded. The stale response match was removed
at `ed5888b9`, and a fresh upstream/ESM pair then verified that the own-value
case keeps its own selection and swap attributes. A further `388ce367` pair
places an independently targetable farther SECTION above the nearer
disinheriting MAIN. Both upstream and ESM target the action itself and leave
both ancestor targets unchanged, distinguishing the terminal `unset` result
from continuing to the farther target.

The two-level closer-ancestor, local-override, and live ancestor mutation
routes also show lookup precedence and that a changed inherited target is read
at request time without reprocessing. The earlier weak unset observation is
preserved but not used for acceptance. The tested stop condition came from
`hx-disinherit="hx-target"`; there was no literal `hx-target="unset"`
markup test, and no claim is made that there was.

### DQ-03 — opt-in inheritance policy

Accepted. All five frozen `hx-inherit` cases were exercised against upstream
and the actual ESM package: disabled inheritance, wildcard inheritance,
matching-name inheritance, wrong-name rejection, and multiple inherited
attributes. The receiver target and selected/full response placement expose
the live target/select/swap consequences. Own local values remain effective.
This is behavioral evidence for `disableInheritance` and name matching, not
just evidence that a configuration property exists.

### DQ-04 — query roots and shadow boundary

Accepted. Native open-shadow-root cases distinguish local CSS selection,
`global` document selection, and `host` selection; the host-attribute case
shows ancestor inheritance stops at the shadow boundary. The report retains
the static contract for generic `root`/`document`/`window` query results:
these values remain useful to their real trigger/from or extension consumers,
but non-Elements are not claimed as successful swap targets. A real
`window`-target miss validates the request target guard. This row does not
claim full wildcard-event or shadow-event parity.

### DQ-05 — package and existing request/swap path

Accepted. At `1c3aaea6`, the independent reviewer built and staged with the
pinned CLI, imported `@lykn/htmx` through a fresh Deno workspace using the
generated package manifest, checked and ran a compiled Lykn consumer, and
checked a no-import consumer whose graph contained only its own file. The
actual Deno IIFE bundle also succeeded. These checks were reproduced in an
owned scratch checkout; they did not use a hand-mapped `mod.js` import.
Runtime, package manifest and browser entrypoint sources are unchanged from
`1c3aaea6` through final `388ce367`; the later source changes are fixture-only,
so the package proof applies to the final product artifacts. The final exact
source SHA separately passed root-owned no-dist `make test-suite` and
canonical `make check`. Native ESM and representative genuine classic IIFE
request/swap cases are reported with their exact source applicability.

### DQ-06 — assertion map and ownership boundaries

Accepted at the criterion's scoped requirement. The assigned denominator is
27 declarations/cases (17 target, five inherit, first five ordinary
disinherit), not 27 individual assertions and not 27 native clicks. The case
map above, the two inheritance maps in the root receipt, and the source case
IDs preserve individual outcome assertions and competing targets. The receipt
preserves exact source commits, asset hashes, direct request reads, the initial
fixture failures, the corrective runs, and final gates. The compiler-output
candidate is separately documented as a narrow follow-up and is not treated as
a product runtime blocker or as S02 behavior evidence.

The following cases remain assigned elsewhere and are not included in the
accepted 27-case denominator: `hx-disinherit.js:84` (trigger composition) is
owned by S04; boosted disinherit cases at lines 100, 117, and 131 remain in the
navigation lane. Literal root/document/window successful consumer paths remain
with their actual trigger/extension owners. Full core parity remains open at
the Arc03 level.

## Corrections and limits preserved

- The early `fd1e256a` query-find route had no matching descendant; its zero
  request is only the negative route. The corrected positive/negative pair is
  attributed to `2ebc3d21`.
- The first `1a64a514` parent route selected a sibling and is not credited.
  The corrected actual parent and competitor witness is `0b02925c`.
- The first `268508ba` own-disinherit response failed due to the duplicate
  fixture response. It remains a failure; only the fresh `ed5888b9` rerun
  satisfies that assertion.
- The first unset route lacked a configured higher ancestor and did not
  distinguish stop from skip. Only the `388ce367` farther-target discriminator
  is accepted for that assertion.
- I previously raised a possible `ShadowRoot.parentElement` undefined-value
  crash. DOM source semantics and the actual generated parent helper did not
  support that inference; I retracted it. No native crash was established.
- The reset/inline-if compiler-output candidate was independently reproduced
  in a labeled reconstruction scratch. Since the original exact pre-repair
  source expression is not retained as a frozen input, keep the narrow
  compiler follow-up and its provenance caveat; it does not block these six
  S02 criteria.

