# S04 correction 5 — update the historical arithmetic contract test

**Active on CDC dispatch after lead's complete full-check outcome/go-ahead.**

Project21 / Arc01 / S04. Luna 6 High CC implements this test-only refinement and
returns to Sol 6.1 High CDC. It follows
[iteration04](cc-prompt-iteration04.md) and the preserved initial/correction01–03
assignments. Current candidate is
`154f9fcad3d5d66782f9ab6467331b46bdfa7ca6`, Book remains
`bf316209b6f28d79e959cf0849319338074c300b`. This is the fifth and final allowed
substantive correction when dispatched. No further pass or scope expansion is
authorized by this packet.

## Independently reproduced stale assertion — SC-03/11

The full check found `test/forms/contextual-callback-throw.test.js:84–99` still
claims callback arithmetic only proves addition/subtraction and expects
`(* n 1)` to reject. That contradicts S04's approved finite nonzero literal
profile. Multiplying a proved number by 1 preserves non-NaN numeric evidence;
this is a legitimate newly accepted case. Multiplying an arbitrary number by
zero still lacks proof because the input may be infinite.

CDC copied the unchanged historical test to isolated
`target/p21-cdc/s04/post05/test/forms/contextual-callback-throw-before.test.js`
and ran it against copied staged Public/browser packages at 4015f809. That
product test does not execute the native CLI; 66cb5cf1 is retained for the
separate four-route controls. The test file reports four passes and one failure:
`AssertionError: Expected function to throw` at the old negative assertion.
See `post05/initial-test.log`. The pre05 final 424-route capture remains unchanged.

## Authorized test-only delta

In `test/forms/contextual-callback-throw.test.js`:

1. Update the test title to describe proved arithmetic, including bounded
   nonzero literal multiplication, rather than the obsolete addition/subtraction
   exclusivity claim.
2. Use an explicit positive table of expression and expected value:
   `(+ n 1)` → **7**, `(- n 1)` → **5**, `(* n 1)` → **6** for the existing
   Result:Ok 6 source. Compile and execute each through the same existing
   protected/contextual Result consumer path on both Public and browser routes.
   The identity multiplication must actually be called; a trailing constant or
   compile-only assertion cannot establish 6.
3. Replace only the old negative `(* n 1)` with `(* n 0)`. Retain `/ 0 0`,
   `+ n n`, incompatible if and cond result negatives and every other existing
   test/assertion. Do not loosen diagnostic checks, skip/filter failures away,
   or change compiler behavior to make the old assertion pass.

No compiler, lesson, Book, declaration, package/import/grammar/effect/API or
arithmetic-policy change is authorized. Lead completed the full run: 2,478 Rust
tests passed; the JS/Lykn suite had 1,994 passes plus 121 steps and this sole
stale assertion failed. A further unrelated failure requires explicit
lead/CDC disposition, not a guessed extra edit. The test title/table repair is
not evidence that every arithmetic operation now supplies proof.

## Search and intake

Required-full before edits: this prompt and the entire affected test file.
Required-data: CDC post05 `contract-search.log`, `arithmetic-search.log`,
`coercion-search.log` and `initial-test.log`. These are complete bounded query
results, not a claim of semantic inspection of every file. CDC recovered the
initial broad search's truncation by excluding the unrelated vendored
`docs/ecmascript-2025` corpus and rerunning focused test/guide queries.

The related `parametric-type-construction.test.js` unsupported arithmetic case
uses `/ 0 0` and remains a valid rejection. `parametric-type-callable.test.js`
already expects ordinary primitive match multiplication to execute, which stays
valid. New direct generic product/equality rejections in parametric-callables
remain valid outside exact callbacks. The other guide examples found are ordinary
untyped/host callbacks, not obsolete precise rejection assertions. No other stale
assertion was identified by these queries; lead's complete full-check outcome is
still the acceptance bar.

Record loaded extents and a short contract readback in existing CC intake before
the one-file edit. Report any additional stale arithmetic/coercion assertion
encountered; retain its exact source and reason. Do not launch a broad rewrite.

## Focused verification and return

Lead released the focused window explicitly for this dispatch. Use a distinct new
CC attempt, with optimized unchanged compiler
`66cb5cf1fdf951e60843c5ccce263efb2f03e5f422abbd94646efd627fa6b05c` and expander
`4015f809b6be03652a9fd073bdfdf954ae1509354680a28a9059863a8ac3eb63`.
Run the complete affected contextual-callback-throw file on both entries via its
normal repository Deno test command, relevant format/lint checks, and the existing
parametric-callables file as a nearby contract control if the released window
permits. Preserve the initial red and new green evidence; a zero-test filtered
run is not proof. No Cargo/Rust rebuild is needed or authorized.

Return the one-file diff/hash, actual counts/commands/exits and explicit
re-freeze/window handoff immediately; report prose afterward. CDC will use separate
`target/p21-cdc/s04/post05` evidence to replay the changed contract, retaining the
pre05 final capture. All new research tooling, fixtures, command construction,
orchestration, JSON and scoring is Surface Lykn; no Python execution or scripting
substitute. No Git/release/main/shared lead or CDC evidence writes. Lead owns Git,
all full gates/history/citations/size/Book/publishing/archive and supplies the final
committed pin. Independent closure remains held until those gates pass.
