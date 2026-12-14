---
status: planned
version: "0.1"
---

# DOM queries and inheritance

Planning preparation while Slice01 executes; this is not an issued assignment.
Entry requires independently accepted Slice01, its exact committed source/CLI
pin recorded here, and the complete ledger/prompt open set before CC starts.
Current inspected source is opening fede5999 and provisional Slice01 62c534d0;
that provisional snapshot is not the accepted entry pin.

## Useful capability

Let normal `hx-target`, `hx-select` and `hx-swap` declarations find the intended
DOM owner under the frozen selector/inheritance policies. Add extended target
queries and exact disinherit/inherit rules through the actual request/swap path.
Complete configuration defaults/meta/styles, wildcard event evaluation, trigger
parsing and full shadow event behavior remain later named Arc03 increments.
A property/default alone is not implementation of its consuming policy.

## Source-grounded design

Binding oracle: upstream fa978b24 `getRawAttribute`/`getAttributeValue`,
`parentElt`/`getRootNode`/`getClosestMatch`,
`getAttributeValueWithDisinheritance`/`getClosestAttributeValue`,
`normalizeSelector`/`querySelectorAllExt`/`querySelectorExt`,
`scanForwardQuery`/`scanBackwardsQuery`, `findAttributeTargets`,
`findThisElement` and `getTarget`. CDC and the independent reviewer have read
these exact functions; no new architecture decision is delegated.

1. Replace current `closest-attr` with source-equivalent ancestor policy.
   Distinguish raw hx||data lookup, truthy inherited search, non-null this-owner
   lookup and literal `unset`. Ancestor-only disinherit returns sentinel `unset`
   for `*` or exact names. `disableInheritance` instead allows an ancestor's
   value only when its own `hx-inherit` is `*` or names the requested attribute;
   that branch precedes disinherit handling. Split lists on literal spaces as
   upstream, not a broader tokenization guess. Local own values still apply.
2. Centralize root/parent and extended query helpers used by actual target
   selection, retaining native DOM return shapes and errors. Parse comma parts
   without splitting commas within `<.../>`; trim/unbox selector wrappers.
   Implement closest/find, next/previous with/without selector, their sibling
   aliases, CSS, host/root/body/document/window and leading `global ` according
   to source. Special results accumulate first; combined ordinary CSS results
   append in native document order. Do not sort or deduplicate beyond source.
3. Ordinary shadow-local lookup uses the local root; `global ` queries the
   composed document; `host` returns the shadow host Element. Ancestor attribute
   inheritance stops at the local ShadowRoot instead of crossing the host.
   Do not conflate outward query selection with inherited configuration.
4. Use native Element targets to demonstrate actual request consumption:
   shadow-local CSS, `global #outer-target` and `host`. Literal root/document/
   window result consumption belongs to real trigger-from/extension callers in
   later slices. Do not add private test exports or swap into non-Elements merely
   to reach a private helper. Public API helper overloads remain separately owned.
5. Preserve Slice01 targetError value/no-request behavior and existing basic
   mutable request/selected swap path. Shared policy must be observed through
   inherited select/swap as well as target, not merely private source presence.

## Planned acceptance groups

- Full remaining hx-target source cases: closest/find/next/previous, wrappers,
  plain inner target and data alias, with untouched competing targets.
- All five hx-inherit cases using actual runtime disableInheritance; disinherit
  first five ordinary cases (baseline, single, multiple, all, same-element).
  The sixth disinherit case depends on parent keyup versus child click and is
  explicitly retained to the trigger increment; boosted interactions remain
  navigation composition. Native evidence must not label whole files complete.
- Two-level local/ancestor precedence, unset and empty hx/data ownership boundary,
  real select+swap consequences, local shadow/global/host distinction.
- Actual ESM and representative genuine classic artifact, real build/dist,
  fresh generated-manifest consumer, graph/cold import and affected regression
  applicability; final no-dist test-suite plus canonical Make gates by root.

Durable evidence belongs in this slice's `artifacts/`. Source ownership and
complete allowlist will be frozen with the issued prompt after Slice01 closes;
reuse the actual Lykn fixture as a passive observer/real HTTP service, preserving
old receipts at their exact commits. All authored helpers/JSON logic are Lykn;
no Python, mocks, fake substrate, second behavior engine or exploit proof.

## Version history

- v0.1, 2026-12-14: Prepared source-grounded compact successor during Slice01;
  entry pin and dispatch remain pending Slice01 independent acceptance.
