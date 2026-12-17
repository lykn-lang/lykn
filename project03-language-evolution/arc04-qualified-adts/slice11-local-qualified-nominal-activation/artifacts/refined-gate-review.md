# Refined S11 gate review — source and private preparation

2026-12-17. Independent CDC follow-up to `independent-gate-review.md`.
Planning source reviewed at canonical `8b54f44ce6095c67f2a0f93ad98c1c9641ae6705`.
Compiler and Book pins remain `124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb`
and `a83053c500fed491f9fe17c513179dd235c55ac9`. No tracked files changed.
No Python execution or authoring. The preliminary HOLD is preserved as history.

## Final checkpoint disposition

**PASS for issuing D01 private occurrence preparation**, after review of the
Book census together with root's corrected `book-boundary-disposition.md`.
The source, annotation, export and Book scope is now concrete for that
non-emitting checkpoint. Preserve the correction supplement in the canonical
gate record before issuance. This review establishes phase-one readiness;
root retains assignment authority. It does not accept nominal activation,
final Book delivery, S12 ABI composition, integration or publication.

The first combined review held the incomplete Book map; the exact omissions
and their later resolution are preserved below rather than silently rewritten.

## Newly inspected source population evidence

Luna's committed-source seed records 18 direct declaration occurrences in 12
files and 191 uppercase-type-form seed lines across 44 source/test paths.
The seed now names direct local examples, use-only embedded test sources,
implementation/comments, native/public behavior tests, getter controls, macro
hygiene and explicit compatibility populations.

Root added actual production-reader coverage over all 333 tracked .lykn/.lyk
files. I read the helper and scoped output. The first pass records exactly the
same direct 18 declarations/12 files, no errors and only five files with actual
Some/None/Ok/Err atom nodes. Root's extension separately parses relevant source
strings, tags literal declarations distinctly, and reports another 17 embedded
declarations across seven suite files (one overlaps), with no parse errors.
This is actual reader inventory, not a second parser. It intentionally does not
claim JS/Rust string or macro-expansion coverage; the source seed groups handle
those separately.

I then independently rebuilt the final Lykn helper with the exact binary,
generated a fresh tracked .lykn/.lyk manifest from the clean exact release and
ran it against every file and the selected nested strings using the actual
reader. Compile/runtime exit0; helper compilation warned root/paths unused
despite their use. My `parsed-source-with-literals.ndjson` is byte-identical to
root's (`cmp` exit0). The 333-file parser census is now independently reproduced,
not merely inspected or root-attested.

My independent lowercase-name query identifies additional occurrences within
already inventoried paths that the uppercase seed alone omits:

- `analysis/lexical_owners.rs:2567,2595,3127`: owner `let`, testing raw declaration
  shadow barriers.
- `analysis/local_types.rs:534`: `lower-case` and `lowerCase`, normalized-owner
  collision preparation tests.
- `test/forms/surface-type-context.test.js:394–444`: number, undefined, NaN,
  Infinity and literal/contextual owner-name preparation requests.
- `test/forms/reserved-binding-output.test.js:204–206`: rejects case `package`
  but currently accepts erased owner name `package`.

Root will retain these explicit name-policy groups and default legacy behavior
at phase one. Before activation, the new runtime owner namespace must reconcile
these existing tests with Arc05 exact Source binding policy and S01's stable
public data/export-key collision rules. Phase one must not change their
admission or output merely to accommodate new private facts.

## Independent reruns of annotation geometry

Copied root's exact `scalar-local-annotation-sites.lykn` and
`selected-local-annotation.lykn` into this review directory and processed them
through the actual exact-pin compiler and actual public/browser modules.

Six compile/runtime pairs independently passed (all compile/runtime exit0):

1. Scalar direct sites, native checked.
2. Scalar direct sites, public Source.
3. Single selected object formal, native checked.
4. Single selected object formal, native stripped.
5. Single selected object formal, public Source.
6. Single selected object formal, browser compiler entrypoint.

Both scalar runs print:

    param local local
    param plain plain
    bind local local
    bind plain plain
    return local local
    return plain plain
    field local local
    field plain plain

All four selected-formal runs print:

    accept hello accepted:get,body
    plain plain plain:get,body
    throw Error true throwing:get

Native compile warnings are unused Label/Holder for scalar and unused Label
for selected checked/stripped. The getter is selected once, before the body;
the original throwing sentinel survives. These are the direct/simple-object
geometries the initial local feature needs. No iterator, default, rest or
formal/body overlap is present. The future nominal test must accept actual
instances, reject plain inputs before the body in checked mode and preserve
plain behavior after stripping. This is not proof of future nominal output.

I read root's recursive getter witness. Its exact future expectation
`hello payload,value,guard,payload,value` correctly distinguishes one read of
each reached field per attempted clause, false-guard retry and later success.
Its throwing payload accessor has an identity oracle. Current qualified roots
miss, so current fallback/no-events output is a before oracle, not evidence
that nominal matching already has the required ordering.

## Corpus migration controls and concrete follow-up tests

- Preserve native/current flat export JS and companion declarations and the
  actual two-module consumer at the private checkpoint. Planning now names the
  S12 composition dependency explicitly. No temporary flat compatibility API.
- Keep the public/browser multi-case inline-export failure as an existing
  defect that S11's promised same-unit behavior must repair at activation;
  do not relabel historical preparation as successful runtime parity.
- Retain unregistered strict-public Legacy positional fallback separately from
  declared local ADTs. Also retain/classify `surface-type-context.test.js:46–58`:
  registered prelude Some metadata selects named `value` rather than positional
  `decoy`, while emitting no runtime prelude binding. These are different
  compatibility populations.
- Existing local owner/getter tests use plain tagged specimens. Move their
  nominal read-order positive to actual instances with configurable payload
  accessors, and retain separate plain/foreign fallback negatives. Explicit
  structural `obj` patterns remain structural.
- `adt-pattern-correctness.lykn` uses Option.Some's `:any` field with both
  nested InnerValue and scalar/null payloads, plus structural object children.
  Root will preserve those distinctions or split the nominal typed-wrapper
  oracle before activation. Do not silently narrow Some to InnerValue. Private
  preparation should capture explicit nested qualified occurrences without
  assuming every parent field already has nominal annotation metadata.

## Review of the first-checkpoint draft

Read `/private/tmp/lykn-s11-execution/docs/draft-occurrence-preparation.md`.
It correctly preserves old TypeRegistry compatibility, exact output, one
expansion/settlement lifecycle, typed owner/case handles, source occurrence and
reconstruction paths, actual qualifier syntax and cross-unit separation.
It does not claim to deliver construction/matching/guards separately.

One authoring clarification was sent to root: preserve separate private request
outcomes for ordinary/unresolved owner versus resolved owner with missing case.
Collapsing both to 'unowned' would lose the fact later needed for the accepted
unknown-case diagnostic. Phase one records the distinction without changing
existing diagnostics. Add an exact fact-level unknown-case test beside valid
fielded/zero/pattern cases.

Recommended phase-one verification:

- Fact tests for local owner, lowercase immutable alias, builtin-spelled value
  qualifier, fielded call, zero value, qualified root/nested patterns, unknown
  case on a known owner, dynamic/computed member non-ownership, shadowing,
  same-template macro occurrences in different regions and cross-unit handles.
- Existing inline-export matching/emission/DTS test plus the exact two-module
  baseline consumer; checked/stripped output, declarations and kernel transport
  must retain behavior. Test ordinary members and both registered/unregistered
  structural compatibility controls.
- Exercise real macro expansion, repeat/fail/recover, public/browser preparation,
  native check and canonical embedded mirrors, then the required real repository
  combined gate. No snapshot auto-acceptance or weakened validation.

Final activation still needs construction representation and descriptors,
closed owner/case dispatch and static diagnostics, field checks, all required
migration edits, promised route composition, final compiler/Book tests,
configured HTML/EPUB and independent rendered reading. S12 precise ABI,
S13 purity, Arc06 graph/package identity and edition human acceptance remain
separate. None is discharged by this checkpoint.

## First complete Book artifact review — remaining concrete omissions

Read `/private/tmp/lykn-s11-execution/book-census/book-census.md` in full when
it first became available. Its refined denominator distinguishes 473 actual
standalone Markdown lisp fences from 476 headers selected by the pinned CLI,
including three nested illustrative blocks in Chapter29; this distinction is
useful and preserves the real extractor's limitation.

The artifact still filtered actual families through Option/Result vocabulary.
Its statement that Chapter37 has no such tokens does not classify its ShortUrl
family. The combined gate remains HOLD until these exact groups are added:

- Chapter2/3 Shape declaration, flat patterns and representation claims.
- Chapter5/2 Circle declaration-only field-check example.
- Chapter20/6 Shape calls/patterns, retaining the separate class example.
- Chapter36/2 Block family; Chapter36/3 Empty/Heading/CodeBlock construction;
  Chapter36/4 all Block patterns; related project/summary/coverage claims.
  `(Empty)` in the parser is a zero-case call that needs explicit migration.
- Chapter37/2 ShortUrl.Entry family; Chapter37/3 Entry producer/pattern uses;
  Chapter37/5 Entry producers/consumers and related project/shape claims.
- Chapter33/6 is an explicit route-claim review/preservation row from the
  accepted Book map even though it has no Option token or code fence.

I read the affected Chapter2,5,20 pages and Chapter36/1–4,7 and Chapter37/1–3,5
in full. Chapter36 names separate parser/renderer modules; Chapter37 names
storage/routes modules. Both distribute these nominal-looking families across
the lesson modules without an exported owner/import. They need an explicit
paired Book boundary disposition just as Chapter38 does: structural records at
module crossings, or a clearly documented complete same-unit nominal lesson.
Do not infer imported owner support or silently leave broken flat examples.
No Arc06 implementation is demanded by this census finding. The full Book
artifact is being corrected before a combined entry-gate verdict.

## Book correction supplement — combined gate ratification

Read the current `/private/tmp/lykn-s11-execution/docs/book-boundary-disposition.md`
in full. It explicitly supplements the 473 standalone/476 CLI-selected fence
population and the all-owner query (24 declaration/sketch lines in 16 Markdown
pages). It supplies the missing Shape/Circle, Block and ShortUrl dispositions.
I independently inspected the actual declaration query and all affected source
contexts named above. The original Option/Result filter is not treated as a
whole-Book semantic census.

The corrected, concrete paired authoring contract is coherent:

- Chapter2 and Chapter20 qualify local Shape uses and retain open fallbacks and
  ordinary class comparison. Chapter5's Circle example is declaration-only.
- Chapter36 keeps its type-driven Block IR lesson in one `document.lykn` owner
  unit, combining declaration/parser/renderer excerpts. A separate CLI consumes
  only an ordinary string-to-string function. Migrate Empty's expression call
  to the qualified value and all patterns to owner-qualified cases; update the
  diagram, imports, summary and bounded coverage explanation together.
- Chapter37 keeps ShortUrl.Entry private to storage. Routes, storage exports
  and KV exchange explicitly validated structural records with preserved field
  names. Constructor checks removable by stripping cannot be the sole foreign
  validation. This establishes an honest local owner boundary without inventing
  imported nominal identity.
  Root subsequently reproduced this finite boundary against real in-memory
  Deno KV in native checked/stripped and public/browser output; each prints
  `https://example.com 41 0` and `false` for malformed input. I inspected the
  witness source but did not replay this KV run. The exact record key is
  `createdAt`. Preserve `book-storage-dashed-key-failure.lykn`: an earlier
  native structural pattern tested literal `created-at` while construction and
  reads used `createdAt`, so the record was not stored and the later read
  failed. This existing general structural-key normalization defect is a
  separately tracked discovery; the paired Book uses explicit actual wire
  keys and does not silently fix the compiler as part of D01.
- Chapter38 retains real separate API/app modules using explicit structural
  success/error records and fallback. Root's finite real two-module witness
  tests those shapes through native/public/browser and prints saved abc,
  failed offline, unexpected response. This is root-attested execution and my
  source inspection, not my runtime replay; it makes no HTTP/fetch claim.
- Retain Chapter33/6's existing explicit native/public analysis scope caveats
  from the accepted Book map; no wider parity claim follows from activation.
- The one tracked standalone Book Lykn tool, `tools/book-audit/fences.lykn`,
  is labeled unverified. Root records current native check/compile rejection
  at receiver syntax lines54,59,66,84. Its Block/Scan families are classified
  separately as an existing broken contributor-tool draft with future repair
  and migration, not silently counted as an accepted program or fixed in S11.

These dispositions resolve the material census scope omissions and show a
concrete route to paired lessons within local S11. No further Operator design
decision is intrinsically required before D01. The full final activation gate
is still open: actual nominal representation/dispatch/guards and diagnostics,
all migrated positive/negative and effect-order cases, required compiler route
and combined tests, exact paired Book fences/outputs/negatives, configured
HTML/EPUB and independent rendered reading, plus separate human acceptance.
Changed public ABI promotion remains dependent on S12; S13/Arc06/Project11
obligations retain their owners. A passing private checkpoint closes none of
the six LQ delivery rows by itself.
