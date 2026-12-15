# S08 delivery 06 — remaining native nested regions

Follow up [delivery 05](cc-prompt-iteration05.md) and the
[accepted header checkpoint](artifacts/native-header-owner-cdc-verification.md).
Use the dedicated `.worktrees/contract-predicate-lowering` checkout on
`codex/adt-native-nested-forms` at
`ba2c6d8d6760b7caae99bdbf82f8a04bbb8ec7f7`, tree
`3eb6a89b1b3c16c494c0c28235ad47d770cc4a44`. Luna 6 High implements, Sol
6.1 High reviews independently, and root owns planning and GitHub actions.
Begin only after release integration and explicit source/build lease
handoff. Apply the established Autonomous Mode.

Read [the slice](slice-plan.md), [ledger](ledger.md) and
[executable-region design](artifacts/native-nested-region-design.md)
with Rust, testing and repository Lykn guidance. This increment advances
NO-03/04. NO-05 retains its full closure obligations. There is no new
runtime owner or case activation.

## Implement

1. Extend the private owner traversal to actual classified executable
   children, including module roots, and selected raw expression regions.
   Reuse the existing owned paths and shared nested classifier. Start with
   bound/computed and ordinary calls, independent conditions and arms,
   async and export payloads, and actual raw function parameters/defaults
   and body. Capture injected or expanded source only at its retained
   original occurrence. Preserve the source vs explicit kernel root split
   and function header-before-params rule. Keep grouped initialization
   source-ordered and existing genuine raw shadow barriers.
2. Apply the same walk to loops and blocks, genuine try/catch/finally,
   if-let/when-let, and classified or raw class/method forms. Reuse
   `lexical_regions`, `binding_occurrences`, classified pattern/member
   structure and existing semantic roles. Respect consumed field,
   superclass and selected handler slots. A genuinely bound head stays an
   ordinary call. Stable property keys, names, pattern data and quoted
   content do not become evaluated source. Avoid a generic raw list descent
   or an extra parser. Extract a small private role projection only where
   the existing owners cannot give the consumer its slots. Keep scope
   snapshots confined and the source-facing change private.
3. Preserve previously verified field and function DTS, hints, checked and
   stripped JS/kernel JSON and raw/interoperability behavior. Runtime
   guards keep their current policy. S08 private facts are proof of
   prepared occurrence routing. Future runtime consumers and qualified
   case/pattern admission are separate. Don't add nested Type semantics
   or change parse diagnostics to force a witness.

## Verify

- At the exact base and candidate, rerun the linked typed region specimen
  across check, checked/stripped file compile and checked/stripped kernel
  JSON. Run the separate ordinary executable in both modes and retain
  byte comparisons and warnings. Repeat focused prior header/field DTS
  and raw head controls and the released sole-function-statement fix.
- Add discriminating owner tests by actual covered family. Use original
  raw syntax recovered from the successful analyzed unit, reclassify it
  through the real nested classifier when applicable and read the actual
  resulting annotation at its original locator. Include active owner,
  explicit shadow, restoration, sibling isolation, a bound form head
  and an opaque/data negative. Prove class member parameter shadow vs
  another member, raw callable scope, catch binder vs try/finally, and
  loop binding or if-let scope vs their incoming operand. Preserve
  short-circuit or branch structure and same-span occurrence identity.
- Run focused native owner/DTS/resolver/CLI checks and exact canonical
  `make check` on the standard workspace target. Use the documented
  workspace path for the CLI and narrow network authorization for real
  cold JSR tests. Run committed citations. Report paths, gates, exact
  denominators, artifact comparisons, attempts and remaining boundaries.

Commit only named source paths. Keep the two mandatory trailers
contiguous in one message paragraph. Return the clean exact source/build
lease promptly after validation, then report and archive in scratch.
Use Lykn for any authored evidence machinery. No Python execution is
permitted. Do not use Ruby, Fennel, handwritten JS/Node or another
scripting language as a substitute.
