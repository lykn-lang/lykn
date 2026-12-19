# S05 ordinary parser-corpus preflight

Read-only comparison of the current authoring draft of trigger-host.lykn
against pinned upstream b3ad39a947fe6ee48dd5e9958959e24964dac430
test/tests/unit/__parseTriggerSpecs.js:1–309 and src/htmx.js:320–331.
The source worktree remained under active authorship. File SHA changed
from eb96bf789c468ab7281d1d5c25863762592e9ba337d8ca3f2082e1699b5af162
on the first source view to
3515277741498ac38fc246a6f4a6effc569d320744b954d33f95bf9c453f25f7
on the second. Both observed corpus tables had the same literals/labels.
No source edit, compiler/runtime execution, browser or backend action here.

## Actual scope

All 45 decoded input literals in order agree with the upstream file's
44 `it` declarations, including both source101 inputs and the three spaces
in the whitespace-only case. I did not identify an input substitution,
missing literal, different escaped content or conflicting expected value
in the 44 successful structure cases. The draft adds sensible full-shape
oracles where the source unit reads only selected named properties. This
is static analysis of the literal values. Actual production parser output
remains untested by this preflight.

The existing tags carry 44 incorrect numbers among 45 input rows. The
first row is correctly at3. Use this sequential old tag to real `it`
line map. The two inputs of101 retain separate labels as its variants.

| Draft tag | Exact pinned source line |
| ---: | ---: |
| 3 | 3 |
| 10 | 9 |
| 18 | 16 |
| 26 | 23 |
| 34 | 30 |
| 43 | 39 |
| 51 | 46 |
| 59 | 53 |
| 67 | 60 |
| 75 | 67 |
| 83 | 73 |
| 91 | 79 |
| 99 | 85 |
| 110 | 94 |
| 118 (both variants) | 101 (both variants) |
| 131 | 110 |
| 138 | 115 |
| 145 | 120 |
| 152 | 126 |
| 160 | 133 |
| 173 | 146 |
| 181 | 153 |
| 188 | 159 |
| 196 | 166 |
| 204 | 174 |
| 211 | 181 |
| 219 | 190 |
| 226 | 195 |
| 233 | 200 |
| 240 | 205 |
| 247 | 211 |
| 254 | 217 |
| 263 | 224 |
| 270 | 231 |
| 277 | 237 |
| 286 | 245 |
| 293 | 251 |
| 300 | 257 |
| 311 | 266 |
| 318 | 273 |
| 325 | 280 |
| 332 | 287 |
| 339 | 294 |
| 346 | 302 |

## Predicate and receipt separation

- The current malformed-row catch accepts any truthy throwable and logs
  only String(thrown). This meets the original generic assert.throws at120
  but does not establish pinned throw type/contents, and would also pass
  on an unrelated TypeError. Pinned src:328 and candidate private parser
  both specify the primitive string `unterminated:click[ctrlKey`.
  For the exact fixture require the actual caught primitive typeof string
  and equality to that literal. Preserve the type in the row. This does
  not require a new failure mode, product seam, mock or public export.
- Whole JSON comparisons on these expected literal structures do compare
  enumerated normal property order and primitive values, but drop
  enumerable own undefined keys and do not directly witness Object.keys.
  In particular source101 explicitly asserts the ordered own keys name/1s.
  Compare and retain actual Object.keys against each expected spec,
  with array/type readback and the dotted-key source205/211 undefined
  nested property assertion. Preserve the nested object for source217.
  This adds only direct observations of the actual function result and
  avoids treating a lossy serialization as exact own-key evidence.
- The existing passed counter increments only for 44 successful
  structure inputs, while the expected error is separately checked and
  not incremented. Name the result accordingly: 44 source declarations,
  45 literal inputs, 44 structured successes, one expected exact
  throwable, 45 accepted outcomes. Do not label 44 as the execution
  denominator or claim a native browser pass from this source review.
