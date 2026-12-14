# CDC read-only Book batch recipe

CDC inspected the COMPLETE source bodies of the22 files below in the dedicated
Book worktree at c76ab71 before dependent edits. This is author design/read-only
assistance, not a Sol implementation handoff or independent acceptance. Luna CC
still owns every source change; the distinct Luna reviewer accepts final pins.
Initial prompt and iterations01–04 govern. Source lessons, annotations, host
behavior and original comments remain authoritative; do not repair unrelated
legacy forms discovered in these chapters.

All listed console sites are ordinary logging calls: namespace migration plus
one explicit import per independent runnable fence/module applies. There is no
reason to retain native console: calls in these22 files. Existing JavaScript
host prose using console.log is separate from paired emitted-code displays.
These chapters have no replaced-console/eval output-pair gate; baseline Book
coverage is compile-only unless independently executed as a real module.

## Straightforward first batch

| Book source under src/ | Concrete route and preservation reason |
| --- | --- |
| part4/chapter18/3-object-methods.md | Import in the entries-loop and has-own conditional fences, rename their lone calls. Keep the two-argument key/value entry one native entry; preserve loop/conditional lesson. |
| part4/chapter18/4-prototypes.md | Import in Object:create fence; rename the one call inside parent.greet. Keep inherited invocation and object/function structure unchanged. |
| part4/chapter19/5-iteration.md | Rename the single call in each for-of/for-each/for example, add fence imports. Do NOT replace these explicit loops with line helpers: the three iteration mechanisms and early-exit discussion are the teaching point. Indexed call remains two arguments. |
| part4/chapter21/1-iteration-protocol.md | One import/lone two-argument entry log inside for-of; preserve protocol/destructuring example. |
| part4/chapter21/4-genfn.md | Single calls inside three generator-consumer loops. Keep consumer loops and generator definitions. Refresh affected JS display with actual emitted code, or explicitly identify an abridged generator-only portion; the typed range display currently omits its consumer and has older guard layout. |
| part4/chapter22/1-map.md | Import once in Iteration fence, rename its three separate LOOP calls. They are three distinct iteration demonstrations, not adjacent log statements in one loop. Keep key/value two-argument call. |
| part4/chapter22/2-set.md | Import once in Iteration fence; one call per loop body, keep loop lesson. |
| part5/chapter24/6-lookaround.md | Import once in the affected combined fence. The first lone match print and later loop are separated by pattern/variable definitions; retain order and loop, rename only calls. |
| part5/chapter24/7-common-patterns.md | Import once in the large pattern fence, rename the one loop call. Do not rewrite duplicate illustrative text bindings or regex guidance outside this task. |
| part5/chapter25/1-dates.md | Two separate formatting fences each need import/context. Keep lone formatting calls and native Intl/Date receivers. Date examples/now are existing context; do not claim current-clock values equal old illustrative April comments. |
| part5/chapter25/2-json.md | Import in error-handling fence, lone catch consl:error with original two arguments. Keep error/control flow and Result illustration; existing JSON serialization-summary issues are outside this rename. |
| part5/chapter26/1-what-is-proxy.md | Import in first fence, rename one call inside get trap. Keep Reflect:get after logging and all trap arguments. Update paired JS display/import if still presented as emitted code. |
| part5/chapter26/2-traps.md | Import in with-logging fence; rename lone call inside apply trap, preserve Reflect:apply afterward with receiver/args. No batching across invocations. |
| part5/chapter26/4-patterns.md | Import separately in reactive-state and logging-wrapper fences; each callback/trap owns one call. Keep old/read/set/on-change ordering and reflection exactly. |
| part8/chapter36/5-cli.md | One import at start of the complete entrypoint fence. Rename error branch and write-output branch calls; they are separate control/function boundaries. Keep stderr, exit1, async I/O and missing definitions/context honest; no actual server required for this namespace-only edit. |
| part8/chapter37/6-server.md | One import at start of routing fence, rename lone startup message. Preserve serve/route order and no unrelated HTTP/CORS edits. Do not claim a compile-only snippet proves the running full server. |

## Small explicit grouping batch

| Book source | Concrete recipe |
| --- | --- |
| part4/chapter23/1-what-symbols-are.md | First fence lone equality log→consl:log with import and matching JS display. Property-key fence's adjacent get-user-id/Object:keys results are known pure reads of the explicitly constructed object; group as log-lines over those two values, preserving per-value comments and native array inspection. |
| part4/chapter23/3-global-registry.md | After s1/s2 definitions, group equality and Symbol:key-for result as log-lines over the two values; both inputs are pure and valid for the explicit registered symbol. Update JS display to import/default helper call, not two direct native calls. |
| part5/chapter24/4-methods.md | For digits:test twice use log-lines-with a unary typed callback `(fn (:string text) (digits:test text))` over #a("42" "hello"). Do NOT pass unbound native digits:test as formatter: RegExp receiver matters. For the later two explicit captures, log-lines over get m0/get m1 is a pure-read group. Keep match-all's one-call loop. |
| part5/chapter24/5-groups.md | Group numbered captures m1/m2 and named capture fields separately with log-lines arrays; all are reads of the just-created fixed match. Keep the final destructured year/month/day as ONE three-argument call; it is one native console entry. |
| part5/chapter25/3-math.md | Floating-point fence becomes log-lines over equality and addition values, preserving false and0.30000000000000004. BigInt fence stays one consl:log. Do not fix the existing unsafe Number-to-BigInt illustrative literal as part of logging migration. |
| part4/chapter21/3-genfunc.md | Consumer loops each own one call, retain them. The FOUR manual r:next calls are stateful: never eagerly evaluate them in an array before logging. Either retain the explicit direct manual-step calls with the pedagogy/error-order reason in inventory, or use a unary `(fn (:number _) (r:next))` formatter over four literal step indices with log-lines-with, which calls next with no argument immediately before each log. The latter is a recommendation, not permission to change generator definitions. Keep infinite-generator break after logging/counter update. |

This concrete16+6 file split lets ordinary import/namespace batches proceed now,
while the six grouping cases get focused diffs/native output checks. Required
package source is the actual staged consl root (cabc519a…468f), with generated
metadata-derived mapping. Runtime proof remains the real module path; no fake
console, second compiler/parser oracle or new tool project is needed.
