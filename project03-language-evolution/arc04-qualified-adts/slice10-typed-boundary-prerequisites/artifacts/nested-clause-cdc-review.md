# Independent S10 nested object-clause verification

Verdict: ACCEPT this bounded increment at source
`d3e130c0e8bf1681f69748800d3829ebae5b083c`, tree
`22b5cdff5bde672d2f5bffb9fa29e0ebd73aaf1d`, parent accepted builtin
metadata pin `683a1cc4edf2a6f9be2020825daded2604c0331c`.

Reviewer: Sol independent CDC context `/root/s09_release_cdc`, separate from
Luna's implementation context. Actual workspace was
`/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering`, branch
`codex/adt-typed-boundaries`. Clean exact source/build lease returned to root
after all gates and final pin/hash/status capture, before report/packet work.
No source/planning edits, staging, commits, pushes or integration performed.

## Source assessment

Inspected all nine changed paths, surrounding native/public callable
initialization, pattern writer contracts, shared product oracles, materialized
test wiring and public facades/export map. Both required trailers are contiguous.
No material source finding remains.

The new native PreparedMultiClauseParam and public prepareMultiClauseParam
are used at the existing argument-binding site of selected multi-clause func
branches. Selection, arity, clause sort/overlap, no-match and fallthrough remain
unchanged. Each eligible object argument is captured once; ordered one-property
ObjectPattern declarations capture selected parents into separate generated
locals. Keys remain data keys; original aliases remain diagnostic labels.
Every user binding stays in the same existing clause block, preserving default
visibility, repeated occurrences and forward-reference TDZ. Descendant checks
retain their order; parent guards use their actual captures after initialization.

Generated names use the existing reservation/hygiene allocator. No callable
wrapper, stage block, proxy, phantom property, indexed iterator replacement,
new host reference or nominal behavior is introduced. Public helper export is
internal to the existing private compiler module; no declared package facade
or export map changed. The extracted simple-object-field helper preserves its
prior pattern/check construction. Single-clause, anonymous and generator
paths continue through the old parameter helper. Native stripped mode takes
the original intact pattern route. Array subtrees retain JavaScript binding
patterns, and typed selectors reached through array iteration retain their
previous lowering rather than being claimed repaired here.

## Exact product gates

- Fresh canonical make check at the exact final commit: exit 0. Authorized
  Deno subprocess access, owned DENO_DIR/XDG_CACHE_HOME, native M6 raw receipts.
  Build, cited paths (64 documents / 601 historical citations), Clippy, format,
  syntax, source lint and all Rust gates passed. Actual JS/Lykn 1732 passed
  (80 steps), zero failed; docs 485 passed, zero failed, 15 skipped blocks
  retained in generation output. No stale preflight or narrow clean required.
- Focused actual built imports: nested-clause-boundaries.test.js plus retained
  builtin-type-boundaries.test.js, exit 0: 2 tests / 4 steps. Each nested public
  and browser step asserts all nine observations; each builtin step retains
  its 31-row oracle. Existing public assertion/API policy is unchanged.
- Native integration in the canonical Rust gate asserts independent nine-row
  checked and stripped datasets. Additional direct CLI compilation/execution
  captured native checked/stripped source, generated output, warnings and raw
  nine-line JSON stdout; both exit 0, empty runtime stderr.
- Cold copied-CLI M6: real macro compile from standalone cwd with empty owned
  XDG compiler cache; all 20 canonical/embedded/materialized byte comparisons;
  dependency preparation; three separately retained strict populations:
  ordinary 103 passed (6 steps), builtin 1 passed (2 steps), nested 1 passed
  (2 steps), all zero failed. Complete commands/config/stdout/stderr/status
  receipts retained. Browser uses bare lang/ imports from the materialized map.
- Canonical/embedded/built bytes agree for classifier.js and surface-helpers.js.
  git diff --check passed; final source/tree/parent unchanged and checkout clean.

## Independent Source replay

Frozen root baseline files were copied and hashed before the lease. Their
original CLI SHA256 matches the independently verified 7a5db687 release binary.
No frozen source was rewritten. The staged Lykn-only compile-paired helper was
bootstrapped by the exact candidate CLI, then invoked actual built public and
browser compilers through project.json.

Four sources, each executed in native checked, native stripped, public and
browser routes: 16 candidate runs, all exit 0 and empty runtime stderr.

- Original object-clause witness: all four now return [early,early,early] with
  get:before,get:c,default:name,get:after,default:after,body, exactly matching
  original native stdout. This corrects the original public false rejection
  caused by unrelated outer c=0 without changing initialization order.
- Original repeated/TDZ control: all four match frozen native output exactly:
  [1,2], two separate get:c events, then original ReferenceError for following.
- Original iterator/foreign-error control: all four match frozen native output
  exactly: leaf:get, iterator:start, next:1, next:2, iterator:close, body. The
  second call reports true for identical foreign Error identity and appends
  only leaf:throw, with no iterator use after that throw.
- Independently authored wrong-selected sentinel: outer c is a misleading
  valid object but actual selected value is a string. Checked native/public/
  browser outputs agree exactly: TypeError probe: arg 'c' expected object,
  got string; trace only get:c,default:after. Native stripped yields the
  ordinary [null,null] JSON and get:c,default:after,body. This proves guard
  placement after initialization and before the body on actual selected data.

Four fresh baseline-CLI stripped compiles/runs of these same sources also
exit 0 with empty stderr. Every baseline stripped stdout compares byte-for-byte
with its candidate stripped counterpart. Raw comparison exit and all generated
output are retained. Repeated positive occurrences are separately captured in
source; root owns the additional distinct-value repeated-selector differential,
which is supplementary and is not relabeled as this reviewer's execution.

## Provenance and boundaries

Actual bin/release CLI SHA256:
`b8183b58c35fbbb92ceb18aa0fec56edb5d491216bfc85eadd7685f7275e7b37`.
Actual Cargo-built debug CLI SHA256:
`c22618f246228e300878988a4121191f563977f531beec6a810edc3a1c79dad3`.
Module triples and source/generated/runtime hashes are retained in this packet.
Complete canonical logs retain warnings and documentation omissions. No new
failed command occurred in this independent exact pass; frozen historical
failed-attempt artifacts retain their original names and status.

This accepts selected multi-clause object-path projection only. TB-02 remains
open for formal-parameter/signature and iterator-crossing typed selectors;
TB-03 void, wider S10 composition/Book/API/close, S11 nominal activation and
Arc06 obligations retain their owners and gates. No unsupported grammar,
dispatch parity, wider callable fix or full S10 completion is inferred.
