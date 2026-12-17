# Paired Lykn Book plan for local qualified ADTs

Baseline is Book `main` at `37cf4340380adfa5a78416467f90a446bdf2b6c8`.
Pair the eventual Book task revision with the exact accepted compiler.
Luna 6 High is the planned author and Sol 6.1 High the independent
reader and reviewer. Follow the [Project11 Book delivery requirement](../../../../project11-adt-research/project-plan.md#lykn-book-delivery)
and retain the edition's separate [acceptance](../../../../project02-language-toolchain-alignment/arc16-book-0.6.0-edition/arc-plan.md).

## The reader's path

Follow a small `Label` family with a missing case and a text case, and
an `Envelope` holding a `Label`. Show the complete declarations in
each executable program that needs them. Start from a plain value
arriving at the application, show what has to be validated, then
construct a nominal value and match it. Explain why two owners can
have identically spelled cases and why comparing a tag string alone
is insufficient. Describe the contract before introducing any compiled
representation.

| Book file | Planned update and illustrative evidence |
| --- | --- |
| `src/part2/chapter10/2-type.md` | Replace the flat-constructor walkthrough with qualified values and calls. Explain why the zero-field case is a value, why a detached fielded case can be passed as a function, what happens to mutation and tags, and how a typed payload failure appears. Include one direct before/after spelling migration. |
| `src/part2/chapter10/3-match.md` | Teach qualified case patterns, preserved case/payload binding and one nested declared owner. Show separate matches on two owners with the same case name and the fallback when the value belongs to the other owner. Keep the description of plain structural object patterns accurate. |
| `src/part2/chapter10/4-guards.md` | Migrate the false guard and next-arm example. Give the actual diagnostic for a guarded-only case where the native family is proved closed. Distinguish a checked named-type boundary from a source `:when` condition. |
| `src/part2/chapter10/5-structural.md` | Explain why a plain tagged object is still a structural subject, and how validated construction transforms it into a nominal value. Keep an executable direct `:any` fallback example. |
| `src/part2/chapter10/6-match-expression.md` | Qualify the statement, binding, tail and nested expression examples affected by the migration. Keep value-context behavior and negative tests aligned with the actual candidate. |
| `src/part2/chapter10/7-exhaustiveness.md` | Qualify the examples and emitted diagnostics. Explain the difference between an established owner and a case-shaped payload. Retain the current bounded coverage and recursive analysis limits and the documented route differences. |
| `src/part3/chapter14/3-library-patterns.md` | Add a complete foreign-data validation and reconstruction example. Show that JSON or an enumerable copy loses nominal membership, then demonstrate that a validated constructor restores it. Retain the existing nested selected-value lesson from S10. |
| `src/part7/chapter33/4-three-phases.md` and `6-parallel-compiler.md` | Check the explanation of local type classification and lowering on both routes. Update the owner/case explanation and the tested route claims without enlarging public static-coverage claims. |

## Migration-dependent pages

Review §§10.1 and 10.8 alongside the core chapters. §10.1 currently
uses flat cases and a broader compile-error claim than the closure
proof supports. §10.8 claims auto-imported runtime Option and Result
constructors. Replace affected examples with explicit local types and
qualifiers, and describe the optional library only when a real package
exists. Cross-reference the separate Project11 runtime issue.

Check `src/part3/chapter13/5-nil-safe.md` and
`6-if-let.md` for qualified conditional examples and the claim that
PascalCase or a tag lookup establishes identity. Plan a positive
`if-let`/ `when-let` case, foreign-owner fallthrough and a preservation
witness for the ordinary nil-binding form. Check
`src/part4/chapter18/6-obj-vs-type.md` for flat cases and the local
versus structural distinction. Audit the additional type and case
examples in Chapters 2, 5, 9, 13 §8, 17, 20, 29, 33 and 36–38. Use the
semantic migration census to establish which fences and surrounding
claims actually change. Any teaching example that the migration breaks
belongs in the paired delivery.

## Paired verification

- Run `lykn test --fence lisp` with one `--docs` per affected file
  against the accepted compiler. Record exact Book and compiler SHAs,
  number of fences exercised and skipped, and commands.
- Execute the complete examples and assert the exact output for the
  happy paths, equal-spelled foreign owners, false guards, zero-field
  values, typed-annotation rejection and validated reconstruction.
  Run the nominal matching example in both checked and stripped
  builds. Pair rejected examples with actual exit and diagnostic
  checks for wrong arity, zero-case calls, mixed root owners, and the
  known native closed-family/open-value coverage contrasts.
- Verify affected examples in native, public Source and representative
  browser compiler and real embedded paths. Use a separate, explicit
  expected-failure population for diagnostic examples. Markdown block
  compilation alone cannot establish a runtime effect or error claim.
- Run `make test-build` and the configured HTML and EPUB builds.
  Independently read the passages in context, including links,
  example/diagnostic placement, and whether the migration explanation
  answers the reader's next question. Keep the Book gate open until
  the paired revision is reviewed and retain actual edition-level human
  acceptance as a separate obligation.
