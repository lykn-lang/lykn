# D08 Book independent CDC review

2026-12-17. Sol 6.1 High. Reviewed original migration commit
8e01f305f3191ef1d66e6a4e74f3ecad3675ce9c and exact one-paragraph repair
4e4ef4c6950e0bcb8cc291553d7272e222a75ac0 in the private Book checkout.
No product/plan/ref writes, reverts, commits, Python, mocks or promotion.
All new reviewer inputs are Lykn processed by the real compiler.

## Verdict

Source semantics and teaching changes are accepted at corrected 4e4ef4c6
within D08's scope. One identified overclaim was repaired and independently
reconciled. A separate EPUB navigation defect remains: new internal .md links
are not rewritten to existing .html resources. Do not claim working EPUB chapter
navigation or full artifact acceptance until it has an explicit disposition.
Root was notified with exact affected targets; this appears to be existing EPUB
transformation behavior exposed by new links, not an ADT compiler defect.
Release/promotion, S11 activation, S12/S13 and edition human acceptance remain held.

## Source coverage and readability

Read the full D08 assignment, Book delivery map and boundary disposition,
fresh D07 Book census, author receipt, all 37 changed path deltas, and substantive
Ch10/13/14/33/36/37 pages in context. Verified the D07 populations against the
actual edit scope: declared families and qualifiers replace ambient constructors;
zero cases are values; ordinary nil binding and obj patterns remain structural;
Ch29's nested continuation example remains continuation text; Ch33's native
closed-family policy is distinct from Public/browser runtime behavior.
Declaration-only Circle/Option/ShortUrl examples remain classified as such.
The unchanged Ch10 §§2–4 and Ch38 pages remain the prior D02–06 accepted
checkpoints rather than being counted as fresh D08 work. Their prior claims are
not independently re-certified by this review. The opening/closing narrative
pages do not introduce an ambient runtime provider.

The reconstruction passages explain the reader-visible distinction clearly:
visible fields permit structural matching, a same-shaped foreign value falls
through nominal patterns, and accepted constructor calls restore local ownership.
Ch36 puts Block, parser and renderer in document.lykn and exports only a string
function. The renderer retains an explicit open :any fallback. Omitted list,
blockquote and paragraph parser helpers are disclosed as excerpts; heading/code/
Empty evidence must not be described as the complete project. Ch37 owns ShortUrl
inside storage, converts to/from plain validated records, preserves createdAt and
short_url spellings, and retains the ordinary HTTP/module boundaries.

## Source finding and repaired commit

Original 8e01f30 src/part8/chapter36/2-the-ir.md:21 said adding Table meant the
local renderer's "proved match" must account for it. The actual renderer takes
:any and has a wildcard; this does not receive that missing-case proof.
Independently copied the actual assembled document-api.lykn, added only a Table
case to the actual Block declaration and a caught render-block call. Native
compilation succeeds; runtime prints <h1>Hello</h1> then
"render-block: value is outside Block". Retained document-table.lykn/.js.

The exact repair 4e4ef4c6 changes only that paragraph: it explicitly says the
renderer stays open with runtime fallback and needs a new Block:Table arm;
a separately proven fresh-constructor match may receive the native diagnostic.
Read the full repair and confirmed it appears in the final HTML. This resolves
the semantic overclaim without changing the program or broadening proof scope.

## Personally executed checks

Archived exact original 8e01f30 src with git archive into this directory before
replay; the later repair changes prose only. Used accepted D06 optimized binary
../lykn-d06, SHA-256
436c26752278613ed7b85eaffe62da1385fd89af54e40970167a86607304727c,
and actual Deno 2.9.6 at /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno.
Canonical Public/browser driver ../public-compile.lykn imports the actual source
modules through ../public-config.json; it is Lykn orchestration of maintained
compilers, not a substitute implementation.

- structural-contrast.lykn copies Ch10 §5's complete new fence. Native checked
  and actual Public print exactly: structural hello / outside Label / rebuilt hello.
- conditional.lykn combines Ch13 §6's three independent complete family examples.
  Native, actual Public and actual browser print found Ada / loaded loaded /
  local local / foreign owner fallback. Native/Public stdout byte equality checked.
- reconstruction.lykn copies Ch14 §3's complete new program. Native checked,
  native stripped and actual Public print the exact five documented lines:
  text: hello / outside Envelope / outside Envelope / text: hello / outside Envelope.
  Native/Public stdout byte equality checked. Root separately records its full
  four-route reproduction; this receipt does not relabel that as an independent
  browser reconstruction run.
- missing-none.lykn copies Ch10 §8's source. Native check and stripped compile
  both reject with non-exhaustive match: missing 'None'.
- guarded-family.lykn copies Ch10 §7's guarded-only source. Native check rejects
  with missing '(Filled _)' and missing 'Empty', as its prose describes.
- any-fallback.lykn copies Ch10 §7's ordinary direct :any subject. Native check
  rejects with the exact explicit :any fallback diagnostic.
- storage-boundary-runtime.lykn is the actual author extraction of Ch37's full
  storage fence, inspected against the Book: only open-kv changes to :memory:,
  with real appended save/increment/get/malformed/close calls. Independently
  compile with D06 and execute real Deno KV (--unstable-kv -A). Exact output:
  https://example.com 41 1 true / false. No fake storage, network or harness.
  Root's independent checked/stripped/Public/browser KV matrix remains separate.

Representative commands (cwd this directory; DENO_DIR as below for Public):

```
/private/tmp/lykn-s11-migration/cdc/lykn-d06 compile reconstruction.lykn -o reconstruction.js
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run reconstruction.js
/private/tmp/lykn-s11-migration/cdc/lykn-d06 compile --strip-assertions reconstruction.lykn -o reconstruction.stripped.js
DENO_DIR=/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run -A --cached-only --no-lock --config ../public-config.json ../public-compile.js public reconstruction.lykn reconstruction.public.js
/private/tmp/lykn-s11-migration/cdc/lykn-d06 check missing-none.lykn
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run -A --unstable-kv storage-boundary-runtime.js
```

Used the same actual commands for other retained witnesses; browser route
selection is `browser`. Positive stdout/stderr and diagnostic files are retained.
No fresh whole-Book fence or build was run here because root and author own those
real gates. Inspected the final root doctest log at
/private/tmp/lykn-s11-migration/latest-book-final-doctests.log: 471 passed, 0 failed.
That is inspected root evidence, not a personally executed independent gate.

## Rendered HTML and EPUB inspection

Read generated HTML content in context for Ch10 §7 diagnostics, Ch14 reconstruction
program and adjacent exact output, Ch36 repaired paragraph, Ch37 validation fields
and Ch33 route table. Checked HTML reconstruction crossrefs resolve to the actual
relative .html paths. Inspected corresponding EPUB resources and paragraph/code/
output structure with unzip -p. Final EPUB archive unzip -t passes. This is direct
rendered-content/structure inspection, not a graphical screenshot/EPUB-reader QA
claim. The earlier expected headless Chromium path is unavailable; no visual
screenshot was fabricated or claimed.

Final root render inspected:
/private/tmp/lykn-s11-migration/latest-book-final-render
(root reports composition tree b07ccfaf7782c12f6bd37384aab9f569fecafc41).

Concrete remaining navigation defect in final EPUB:

- OEBPS/part3/chapter14/3-library-patterns.html:140 retains hrefs
  ../../part2/chapter10/5-structural.md and ../../part2/chapter10/2-type.md.
- EPUB archive contains OEBPS/part2/chapter10/5-structural.html and 2-type.html,
  and no corresponding .md resources.
- OEBPS/part2/chapter10/5-structural.html retains reciprocal
  ../../part3/chapter14/3-library-patterns.md rather than existing .html.
- HTML renderer correctly rewrites those same links to .html.

Exact verification used real `unzip -p <final epub> <resource>` and `unzip -l`;
no ZIP errors does not prove those href targets exist. Route the link-transform
behavior to the Book tooling owner with these witnesses and retain the limitation
until disposition; do not paper over a tool defect with prose or claim links
verified merely because their text is present.

## Final link correction — PASS at 385e35fa

The coordinator identified existing approved discovery D-2612-BEIL for this
exact EPUB relative-link failure. Read its recorded scoped workaround and then
independently read full correction commit
385e35fa0058c3e9afa7c9367c7d669100ddad4f: only ten D08-added references in eight
already owned files change from broken relative Markdown links to precise chapter/
section names. Existing links and the renderer/backend remain untouched. The
complete D08 added-line diff now contains no new Markdown chapter link.

Inspected actual rebuilt final HTML AND EPUB at
/private/tmp/lykn-s11-migration/book-author/render-final. Ch10 §5 now names
Chapter 14 §3 as text; Ch14 names Chapter 10 §§10.5/10.2 as text; the native
coverage cross-reference names Chapter 33 §§4,6. They preserve usable location
information without generating the nonexistent .md hrefs. Final EPUB unzip -t
passes. The earlier navigation finding is resolved for the exact new D08 scope;
D-2612-BEIL remains the owner of pre-existing unresolved links/backend behavior.
No source programs changed after the runtime evidence above, so it remains valid.

Final Book D08 verdict: PASS at 385e35fa, with root's newest-tip composition gates,
prior edition human acceptance, compiler activation/export policy and browser
budget still distinct. This supersedes the opening pending-navigation disposition
for the ten newly added links only; it does not claim a whole-EPUB link repair.
