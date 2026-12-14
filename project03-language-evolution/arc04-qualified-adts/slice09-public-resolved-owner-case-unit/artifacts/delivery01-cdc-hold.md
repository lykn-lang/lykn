# Independent S09 candidate review: hold

Reviewer: Sol 6.1 High, independent CDC context from Luna CC.
Candidate: `29ef52d9cd5b055dd74856d029a86841a738be8e`.
Tree: `a6480cfe7a0d88026c2725353573f0aa9d414634`.
Base release: `7fb021a320762b9cfc7059081071ae29d6b7d015`.
Composition: `c63a9aed` is patch-equivalent to accepted PO-01 `592465fc`;
`git range-diff 1435a806..592465fc 7fb021a3..c63a9aed` reports equality.
Exact source/tree were clean before and after checks. No reviewer source,
planning or external Git writes. Source/build lease returned to root after
all source gates; remaining report/packing work was scratch-only.

## Verdict and consolidated material findings

HOLD PO-02/03 and full S09 acceptance. Existing PO-01 evidence remains accepted
at its original checkpoint; green current gates do not close the three
source-meaning gaps below. Root confirmed F1 and F2 as material in this review.
F3 was separately reproduced and supplied for the same correction's precise
role handling. Preserve all ordinary source/output admission and guard policy.

### F1: non-binding atom initializers become owner aliases

`surface-type-context.js::isLexicalOwnerName` and `prepareSourceBinding` admit
literal and special non-binding atoms as lexical owner reads. Actual source:

```lykn
(type true TrueCase)
(bind alias true)
(bind :alias observed (read-value))
```

The closed actual Source unit reports `true/bind-rhs/resolved:true` and
`alias/bind-annotation/resolved:true`. The initializer is the boolean literal,
not a lexical owner reference. The same occurs for false, null, this and super;
the compiler writer gives these literal/special expression roles. The source
is legacy-admitted; do not introduce S11 owner-name admission diagnostics to
hide the metadata issue. Preserve undefined, NaN and Infinity as ordinary
Identifier spellings in this writer. See literal-owner and atom-owner probes.

### F2: an actual macro-expanded direct owner initializer misses alias capture

```lykn
(type Packet (Packed :number value))
(macro owner-name () `Packet)
(bind direct Packet)
(bind produced (owner-name))
(bind :direct first (Packed 1) :produced second (Packed 2))
```

The direct annotation resolves its original owner; the produced annotation
misses. Alias candidacy currently examines the raw Source RHS before its actual
expansion. Root confirmed this admitted, compile-time-expanded plain identifier
is in scope, matching native expanded-initializer semantics. Capture against
the incoming frame using the actual once-expanded initializer; preserve
computed, literal, statement-valued and barrier negatives. No second macro
expansion or emitted-kernel intent scan is authorized. See macro-rhs-owner.

### F3: builtin annotation precedence suppresses valid RHS identifiers

```lykn
(type number ProbeCase)
(bind alias number)
(bind :alias observed (read-value))
```

There is no bind-rhs request and alias annotation resolves null. The shared
makeRequest builtin-name filter is applied to initializer value roles as well
as keyword annotation roles. Source identifiers number/string/array/any/promise
all reproduce this miss. They are valid value identifiers, unlike F1's special
atoms. S01 lexical owner lookup is independent of capitalization. Builtin
precedence must remain for annotation keywords while a direct lexical owner
read can still be aliased. See atom-owner-attempt03.stdout.

## Independently reproduced green evidence

- Standard workspace package-narrow clean and rebuild, then authorized
  `make check`, exit 0. No alternate target directory, skip flag or live
  source patch. Narrow clean is logged; all exact raw canonical output is kept.
- Canonical cited-path gate: 64 documents, 601 retained historical citations;
  build, Clippy, format, syntax/lint (231 files), Rust gates all pass.
  JS/Lykn: 1726 passed (76 steps), 0 failed. Documentation: 485 passed, 0 failed.
- Cold copied-CLI M6: raw strict materialized Deno output is 99 passed
  (6 steps), 0 failed. Its source-trigger compile, cache preparation, normal
  materialization and canonical/embedded/materialized mirror byte receipts
  all pass. Census is observed from actual Deno output.
- Separate focused public owner/context and actual latest-release scoped-let
  tests against fresh standard built imports: 21 + 12 = 33 passed, 0 failed.
- Standard rebuilt release binary SHA256 is
  `f10d541b152c250632d85e932516f49004436903e9e11616fbe26608788fb3ad`,
  matching the CC rebuilt exact binary. CC prior failures are retained in
  cc-attempts.txt, distinguished from this reviewer's successful attempt.
- Frozen ordinary witness: actual public, browser compiler, whole kernel,
  fragment kernel, and JSON-round-tripped whole/fragment output all execute
  successfully after unrelated success/failure and macro re-entry. Caller
  Set remains unchanged; real named guard rejection, field getter/wildcard,
  clause guard and body order agree with release7fb. Six runtime artifacts
  plus two real let artifacts: eight executions passed, empty stderr.
- All fifteen frozen generated JS, kernel JSON, ownership compile-only,
  macro-event and let artifacts compare byte-for-byte against fresh release7fb.
  The same returned macro syntax is used in two lexical contexts with exact
  evaluation counts and unchanged original syntax.
- Adapted private paired actual Source witness passed: alias/group/field/case
  owner and payload join, real request membership, foreign/forged misses,
  prelude/zero distinctions, forward declaration versus later-alias miss,
  ordinary barriers, exact spelling, header/parameter/recursive/nested scopes,
  source clause ordinals, let restoration, same macro object with distinct
  handles/occurrences, fragment caller Set, and empty unit.
- Enumerated all six declared package-export paths via actual dynamic import;
  private context/preparation names are absent and export-name artifacts
  compare exactly with release7fb, including compiler.js.

## Scope and attempt accounting

The final diff changes ten authorized paths: four public implementation modules,
their embedded mirrors, established context tests, and M6 census. Public facade,
package export map, documentation and source grammar were not changed. S10 owns
guard/boundary changes; S11 owns qualified admission and nominal runtime; later
API/ABI, guide/book/human and Arc06 obligations remain. Concurrent Project11 is
a downstream proposal, not an implemented dependency or source-scope expansion.

The frozen private witness initially attempted post-seal lookupOwnedCase and
resolveCase. Final candidate intentionally rejects these operations; its tests
assert that closed-unit rule. The adapted witness instead joins the authentic
closed request resolution and checks actual request handles, while existing
preseal tests cover case lookup. Both attempts and helper sources remain.

The first atom matrix helper's native-compiled arrow object expression was
syntactically malformed. The retry replaced only the scratch callback with
explicit nested iteration; both raw source/generated helper attempts remain.
The first facade probe granted read only to deno.json; dynamic imports require
reads of the owned package files. Retrying with owned-root read permission
passed; both denied attempts remain. None caused a production edit.

The packet excludes full source archives/packages and build caches. Reconstruct
the exact compiler sources with the pinned git archive commands in commands.txt.
Frozen helper sources, native-compiled helpers, generated golden/candidate
artifacts, hashes and raw results are included. Findings are source-reproduced;
the successful gates are independently reproduced, not acceptance attestation.
