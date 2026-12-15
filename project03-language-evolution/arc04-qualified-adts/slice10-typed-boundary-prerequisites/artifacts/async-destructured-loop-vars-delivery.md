# Async destructured and loop-header vars

Delivery 07 starts from [release promotion at 14ead3cd](release-async-hoist-promotion.md)
on `codex/adt-typed-boundaries-09` in the existing task worktree.
Separate Luna 6 High contexts implement the native and public
compiler paths. Sol 6.1 High independently reviews the integrated pin.

Each admitted original var declarator becomes one assignment using
its original complete pattern and initializer. Exact binding leaves
seed the single body hoist environment, including parameter copies
where needed. This preserves property/default order, array elisions,
iterator closing, partial assignments on failure, and the separate
bindings captured by defaults. A C-style initializer updates the
body's var, so closures from different iterations still read the
same final binding. A bare scalar initializer has no effect.
Suspension and promise adoption remain in the original async
callable.

The frozen native writer emitted membership without grouping in a
C-style initializer. Deno then rejected the header as a for-in
declaration with an initializer. The native writer now groups the
initializer where membership would otherwise be parsed at that
boundary. Direct, nested and concise-arrow membership examples cover
the checked rewrite and stripped declaration routes. Public Source
already generated valid headers in these examples.
[ECMAScript ForStatement grammar](https://tc39.es/ecma262/2026/multipage/ecmascript-language-statements-and-declarations.html#sec-for-statement)

During integration, a mixed object pattern with one valid binding
and a computed member target exposed a public admission error.
The original program rejected the member as a declaration binding,
while the intermediate rewrite accepted it as an assignment target.
The final public plan validates the complete writer binding pattern
against its recorded declaration leaves before rewriting. The
public/browser negative fixture retains the syntax error. The
native route rejects that pattern during compilation. Initializer-less
destructuring, expression-slot vars and lexical collisions retain
their original rejection.

The first exact canonical run reached Rust integration and
reported an older debug CLI artifact in two native test fixtures.
The independent reviewer retained that run and the artifact
timestamps. A narrow clean of the debug `lykn-cli` package
rebuilt the artifact for a canonical rerun at the same source pin.

## Independent verification

Sol accepted source `308a161ee6da19bbed00327af93c7df581c63aff`,
tree `69dec7d16be21800b17307639395c2535b1045b0` with current
release parent `14ead3cd`. The same-pin canonical rerun passed
the full Rust gates, including 1,310 native library tests.
JS/Lykn passed 1,741 tests and 89 steps. Documentation passed
485 tests, with 15 skipped blocks recorded. Cold M6 passed
its five populations and all 20 comparisons. Five compiler
mirrors matched, and the browser bundle measured 70,213
gzip bytes against the 81,920-byte hard limit.

The independent Lykn replay recorded 28 route results across
native, stripped native, public and browser. It checked partial
writes before a getter throws, iterator close after an elision,
empty pattern effects, repeated binding names, rejection at the
actual selected parent, rejected member and nested-init cases,
and membership inside a nested C-style initializer. The
focused corpus also exercised the source fragment path.

Repeat `make check` and `make bundle-size-check` from
`308a161e`. An absolute `LYKN_MACRO_DEPENDENCIES_EVIDENCE_DIR`
captures raw cold embedded receipts. The native debug freshness
check may require a fresh `lykn-cli` build if reusing older
profile artifacts.

The [replay packet](async-destructured-loop-vars-replay.tar.gz) contains
1,442 files with SHA-256
`160cdbdfbcc9c0975676b0d70a8d13e758b8cc821d94c7ee3fcb4c0f8d8e625b`.
Extraction reproduced the packaged files byte-for-byte. The
independent verdict is in `sol/review.md`, beside the original
and rebuilt gate receipts.
