# Proposed first compiler checkpoint — private case occurrences

This draft is contingent on the independent migration gate. It grants no
authority on its own. The planned first production checkpoint is private
preparation for the coherent S11 delivery. All emitted JavaScript,
companion declarations and kernel transport retain their exact behavior
at this checkpoint. Construction, matching and guards still land
together at activation.

## Native recipe

Use the existing classified source and lexical region traversal.
`analysis/local_types.rs` already owns unit-tagged OwnerRef and CaseRef
handles, per-owner constructor order, exact declaration occurrence,
and rejection of foreign handles. It needs a same-unit lookup of a
case spelling relative to a resolved owner by joining that owner's
constructor order. Keep the old TypeRegistry bare-case projection
unchanged for this non-emitting proof. It is a current compatibility
consumer and cannot establish qualified ownership.

Extend `analysis/lexical_owners.rs` along the existing module/form
observation and raw/classified match and callable routes to capture
source-produced qualified uses. Keep exact Source spellings and preserve
scope snapshots under immutable direct aliases, ordinary local
shadowing, and post-expansion declarations. Key by the owning source
occurrence and positional path where reconstruction occurs. A span or
source-name string alone cannot isolate two macro-produced occurrences.
Keep a typed distinction among a callable case, a case value, a
qualified pattern, and an ordinary member operation. Preserve the
actual qualifier syntax/read for a later consumer. Return prepared facts
through the owned `AnalyzedUnit` without adding a public API that can
construct, clone across units, or forge those handles.

## Public recipe

Use `surface-type-context.js`'s existing private requests, scope facts,
owner-addressed case lookup, and actual Pass 2 declaration records. A
qualified value/case request resolves the owner in the captured value
scope. The built-in annotation filter only reserves keywords in
annotation resolution. Capture the qualifier and case spelling plus
actual occurrence and role. Record the request at its original
expanded/consumed occurrence. During existing settlement, resolve
owner first, then its owned case. Keep the existing flat request and
compatibility branch separate. Use the existing expansion run and
`seal()` lifecycle rather than adding a second macro expansion.
Only private facts may carry the new identity. Distinguish an ordinary
or unresolved qualifier from a proved owner with an absent case. The
latter is evidence for a later `Owner:Unknown` diagnostic. Keep foreign
or forged handles empty and ordinary member code, including computed
reads, out of the qualified plan.

## Verification boundaries

The [macro occurrence replay](witnesses/qualified-occurrence-replay.lykn)
already passes native check and native/public Source compile at
`124945c1`. It contains the same macro-template member use under a
known case owner, an owner with that case absent, and an ordinary
shadowing parameter. The public kernel fallback currently remains an
ordinary member call. Treat this separation as a private fact oracle.
The native JS SHA-256 is
`e9cf50fcc41a62db773eeebc3e3b0e66a892ba99f51c29a56c1e164b3fb93616`,
native DTS
`d44a50c5c59f15ae6cc866e9349a8f89e6adac979b928dc4331f19a5c3ce2d94`,
and public JS
`5d1285879a981060741a9673c23c2a66120984fedecd2d01cd8e70cb838c1de3`.
These are compile-only controls. The old release supplies no owner
namespace to run this candidate source.

- The occurrence proof must enter through the real source preparation
  paths. Keep any as-yet unconsumed production state out of the
  checkpoint. A focused feasibility test can use the actual private
  pass and local unit APIs. If a production change cannot be used
  until the next real semantic consumer exists, return a tested
  mechanism and exact integration points without adding an unused
  parallel registry, fields or no-op reads.
- Focused tests must distinguish exact local versus foreign same-shaped
  handles. Cover one legitimate owner, a lowercase immutable direct
  alias, shadow and dynamic member negatives, and same-template twice
  expanded occurrences in different lexical regions. Include builtin
  spelling as a value-qualifier request independently of its existing
  keyword precedence. Include a closed known-owner/absent-case probe.
  Cover a fielded call, zero-field value and root
  and nested qualified pattern facts wherever the current preparatory
  traversal admits those forms. Any required changed classification
  diagnostic or output is a reason to return for design before
  introducing a behavior change in this checkpoint.
- Compare emitted checked/stripped JS and declarations for the existing
  two-module export control, ordinary members and retained public
  structural fallback. Rebuild canonical and embedded mirrors and use
  actual macro-produced examples, check, public/browser prepared
  entrypoints and the approved project test commands.
- Keep the follow-up for closed preparation consumers, nominal
  namespace and representation, dispatch and checked guards, user
  migration, and paired Book. Inline export ABI activation stays
  dependent on S12 integration. No new compatibility aliases or
  flags are introduced.
