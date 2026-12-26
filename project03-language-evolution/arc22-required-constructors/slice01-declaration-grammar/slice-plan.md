# S01 · Declaration grammar

[Arc](../arc-plan.md) · [Checks](ledger.md) · [Starting points](../artifacts/impact.md)

Opened 2026-12-26 at `ac262de0` after the [release gate](../../arc21-lexical-composition/release-ac262de0.md).
See [assignment](cc-prompt.md) and the arc for roles and endpoint.

1. Pin the refreshed compiler revision. Trace direct, exported, generic
   and expanded declarations from read forms to checks and emission.
   Identify the earliest role-aware place to decode each declaration
   and all readers of the resulting constructor sequence.
2. Specify the positive and rejection cases below in focused tests for
   both compilers. Keep the type head and field parser. Decode exactly
   one `:constructors` keyword and one nonempty list. Retain spans
   for the clause, constructor names and fields. Do not flatten the list
   recursively or reinterpret a missing list as a single constructor.
3. Exercise real source on native checked and stripped paths, Public
   and browser. Compare values, selected arms and appropriate diagnostics
   for each profile. Include exported declarations and the ordinary
   parametric expansion path. Record module work for S02.
4. Have CDC reproduce the focused results independently on a fixed
   revision. Document remaining dependencies. Keep the full arc open
   until first-party consumers, teaching material and full checks agree.

An actionable diagnostic can show
`(type Name :constructors (First Second))`. Point at the offending
keyword or value when present. Preserve specific existing errors for
bad type parameters, duplicate names and invalid field declarations.
Bound negative tests to complete S-expressions so they test declaration
validation directly.
