# S01 supplementary assignment — canonical alias spelling and source examples

Preserve the initial assignment and complete its remaining scope.
Duncan's 2026-12-19 amendment explicitly includes source examples,
guides and the Book. During the Book audit on published main
56ccd982b6496b936205dbc4351da780d147253c,
src/part3/chapter16/5-alias-everywhere.md teaches the universal
rename form `alias`; 2-import.md shows ordinary import
`(import "./utils.js" ((alias add my-add)))`.
Current macro import only uses `as`, as actual
test/expander/import-macros.test.js demonstrates. The common
portable macro interface shall consequently admit:

```lykn
(import-macros "./fs.lykn" ((alias read-file fs:read-file)))
```

Use the same private parsed imported/local binding and validation
as `as`, preserving that existing spelling as compatible. Do not
invent another namespace syntax or reinterpret ordinary calls.
Both native and public admit both exact three-part forms and
reject malformed lengths, names and duplicates consistently.
Exercise a simple direct and qualified alias using macro modules
with actual explicit exports, including cached and fresh paths,
public strict Source and native check/compile/run. Add a runnable
idiomatic source example if practical in existing examples/surface
structure; if it depends on staged package placement, retain the
fixture and document the later composition gate. Teach `alias`
as the canonical macro import spelling and record compatibility
in the appropriate guide/SKILL. Book edits retain their later
Arc04 ownership. Independent reviewer will verify exact changes
and scope. Other initial S01 requirements remain.
