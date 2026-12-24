# Constructor availability on c69dbae3

Project03 [R1](../../../../project03-language-evolution/artifacts/parametric-delivery.md#library-and-language-consumers)
owns prelude migration. Keep [D-2612-SOME](../../../arc01-adt-capability-audit/slice01-current-support/artifacts/deferred-work.md#runtime-constructor-reproduction-from-slice-26)
and RP-07 open.

The historical record at 5718221306e695cb4cc4d126e5c3e570d6d1f2a7 shows a
successful native check followed by an unbound Some in Deno. We recovered
that exact example with git show and compared its bytes, then tested it
unchanged on the promoted compiler. We did not rebuild the old compiler.
The second full program is the current examples/surface/data-types.lykn.
Each program has one native check and four separate compile/run routes.

| Input | Native checked and stripped | Public and browser checked |
| --- | --- | --- |
| Historical program | Native check and both compilations stop at five explicit :any fallback diagnostics on lines 10, 26, 43, 59 and 78. No execution. | Both compile. Both stop at the first unbound Some. |
| Current program | Local declarations, qualified uses and explicit fallbacks work. | Same complete stdout. |
| Bare Some, None, Ok or Err in four tiny programs | Pass check and compile. All eight runs fail with the corresponding ReferenceError. | Same eight runtime failures. |
| Real local bindings with the four spellings | 42 0 42 local | Same |
| Qualified Option and Result declared here | 42 local | Same |
| Other family with Ok and Err | 42 | Same |

All 36 observations matched their expected **current behavior**. The
16 bare-name failures survive independent of the old program's new
exhaustiveness issue. Missing-import diagnostics remain unimplemented.

## Inventory

- Native analysis registers Option and Result at crates/lykn-lang/src/analysis/mod.rs
  line 797. The cases, synthetic module paths and tests live in
  analysis/prelude.rs. Registration supplies no callable or constant.
- Public packages/lang/surface-type-context.js lines 11–16 and 343–351
  supply case facts. Lines 885 and 959 distinguish prelude entries from
  resolved declarations. Neither compiler supplies runtime values here.
- The [packet](README.md) includes lead/census.txt and lead/book.txt,
  193 and 300 matching lines respectively. The search selected whole
  words Some, None, Ok, Err, Option and Result in surface Lykn examples,
  guides, skills, the two registration files and Book src Markdown.
  These are candidate lines including prose and unrelated uses.
  The first shell search interpreted word boundaries differently and
  returned empty files. Repeating with POSIX character classes produced
  the retained inventory.
- Examples data-types.lykn and result-pipeline.lykn now define their
  families. Preserve local declarations and qualified patterns in guide
  03 on modeled absence, guide 05 on type discipline and the runnable
  parcel in Book §10.8. Review Chapter 16 and imported examples when
  actual packages exist. Migration must leave valid lexical bindings
  untouched. A name-based global rewrite would break the shadow control.

R1 and S03 need source diagnostics with import guidance for genuine
missing constructors, the historical control plus its migrated version,
real imports and separate dependency graphs. Keep unrelated JS and
local bindings legal. No new prelude or imports shipped in this slice.
