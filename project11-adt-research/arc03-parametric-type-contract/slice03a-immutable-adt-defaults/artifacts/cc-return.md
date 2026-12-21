# Proposed CC return — S03a immutable ADT defaults

**Subsequent evidence.** The [integrated tests](controls.md) and
[independent replay](independent/replay.md) cover the current/frozen
comparison that was unavailable to the author. The [expanded census](migration.md#expanded-census)
also identified the Chapter 14 example. The record below preserves the
original contribution and its limits.

**Status:** research contribution; not an implementation or operator decision. The pinned runtime ABI is preserved by this work. CDC and operator review remain open.

## Findings

1. **The current ABI is concretely mutable.** At release `c2fdff160fb5e300373de03630dc3b5181bb5b9a`, `test/forms/public-adt-exports.test.js` runs both strict Public and browser compilers, asserts a fielded case's `count` descriptor is writable, mutates it, and observes the new value. The same fixture asserts `tag` is non-writable and singleton case values are frozen. Therefore “cases already frozen” is true only for the tested zero-field singleton case values, not all instances.
2. **Mutation is part of real proof-boundary examples, not just incidental API use.** `test/forms/public-adt-subject-evidence.test.js` mutates a field through an alias and observes it. `test/forms/qualified-adt-guards.test.js` uses bad-field and nested/replacement writes as controls. Book §10.7 (`src/part2/chapter10/7-exhaustiveness.md`) shows a foreign function changing an escaped ADT payload and reconstructs a fresh case after validation. Book §10.8d (`src/part2/chapter10/8d-callable-relationships.md`) shows a captured alias write while a numeric callback runs. These four locations need deliberate preservation or revision for any breaking default.
3. **A targeted tracked-source search is incomplete by construction.** Direct Lykn member writes exposed two Book lessons and mutation-focused test controls. Many other tracked writes are host/plain-object use and were excluded. Dynamic member names, JS package consumers, reflective writes, helper-hidden effects, and dependency code were not censused. The search is useful for concrete migration breakpoints, not a proof of no additional consumers.
4. **Freeze does not solve the accepted S03 type problem.** A shallow-frozen case stabilizes its own declared slots against ordinary assignment but not nested object mutation, foreign side effects, callback impurity, brand fabrication/shape issues, or stripping. Owner membership, static instance and current payload validity remain separate. Arc10 S02 likewise does not promote payload writes into type-argument evidence.

## Proposed disposition

Keep this as a design question until the operator chooses the intended guarantee and compatibility boundary. If the objective is to prevent direct replacement of ADT fields, shallow freezing is the narrowest runtime candidate, but changing all fielded case constructors to return frozen instances breaks an explicitly tested ABI and the current Book examples. Require an explicit version/default or opt-in design before enabling it. Do not call the result deeply immutable or infer callback purity.

For any future implementation slice, the minimum contract should state: which producers freeze (qualified, legacy, local, exported and packaged); whether policy attaches to constructors, instances, modules or compiler version; strict/sloppy JS write behavior; identity and alias semantics; nested/foreign-object behavior; checked/stripped and Rust/JS compiler parity; declarations and mixed producer/consumer expectations; and how users construct updated cases. The update pattern should be tested through the real constructor and should explicitly say the outer identity changes.

## Evidence vs inference vs deferred work

| Category | Claim |
| --- | --- |
| Existing pinned evidence | Writable descriptor/update assertion for fielded public cases; frozen singleton; alias-observed mutation; corrupt-field boundary rejection; Book's captured/foreign mutation examples. See `migration.md` for concrete paths. |
| Inference from JS semantics | Shallow `Object.freeze` blocks ordinary own-property replacement, does not recursively freeze referenced values, and may throw vs silently ignore assignment depending on strictness. A paired Lykn probe was authored but not executed: the pinned release wrapper reported that Deno is unavailable in this environment. |
| Deferred validation | CDC should run the same real constructed case through freeze/current controls, then test strict and sloppy callers, reflective writes and `Object.assign`, qualified/legacy/export/package lanes, both compilers, checked/stripped behavior, nested/foreign objects, update reconstruction and mixed versions. No performance measurement or claim is made. |

## Receiving gates

- CDC independently repeats the bounded search, inspects the real constructor emission and executes the current/frozen semantic pair without mocks or a simulated compiler.
- The operator accepts or rejects the chosen guarantee and compatibility/version policy before S04 consumes it.
- If accepted, the receiving runtime/compiler, declarations, guides, Book, package migration notes, and real tests are named explicitly. Preserve a mutable/foreign boundary witness for the S03 callback and invalidation rules.
