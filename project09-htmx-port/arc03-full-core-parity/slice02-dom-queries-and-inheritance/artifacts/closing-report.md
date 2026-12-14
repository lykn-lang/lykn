# Proposed close: DOM queries and inheritance

**Status:** proposed by CC; independent review and CDC disposition remain authoritative.

**Exact final source:** `388ce36794c6cf5127f8db61d6faa3ad1a717d96` on
`codex/project09-arc03-core-parity-verified`, source worktree
`/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc03-core`. The runtime
implementation/package bytes are unchanged from `1c3aaea63fd488da95505192a02602e43274a0b4`;
subsequent commits refine only Lykn browser fixtures/observer. The exact native
record is `root-ui-receipts.md`; its cumulative 101 native actions and 101
independent HTTP receiver reads include preserved failed fixture attempts and
corrective replays, so that total is not a passed-declaration count.

## Proposed DQ dispositions

| ID | Proposed disposition | Evidence and boundary |
| --- | --- | --- |
| DQ-01 | **Partial; retain specific declaration gaps for reviewer** | Native real requests/swaps cover closest, wrapped closest, positive plain/wrapped find, inner plain/wrapper, next/previous plain/wrapped/no-selector with same-type competitors, actual CSS parent case20, and CSS-special-before-CSS ordering. The exact upstream `this` action case29, `data-*` alias case104, simple adjacent CSS case11 as separately asserted, and invalid CSS `bad` target case96 are not all separately established by the current root packet. `window` is a distinct non-Element targetError witness. Retain any S01 evidence only if the reviewer finds exact assertion applicability. |
| DQ-02 | **Proposed pass** | Real source-shaped baseline/single/multiple/all/own first-five disinherit cases, two-level inherited precedence, local own override, and terminal unset with a farther configured ancestor. The duplicate-response failure and both repairs are preserved; final same-element pair passed at `ed5888b9`, final unset-stop pair at `388ce367`. |
| DQ-03 | **Proposed pass** | Native actual-config cases cover default/disabled, `hx-inherit="*"`, named, wrong-name negative, and multiple-name behavior with target/select/swap effects. See 1c receipt table. |
| DQ-04 | **Proposed pass within the bounded query boundary** | Real open ShadowRoot actions establish local, global, host Element behavior and show host attributes do not cross into local inheritance. No full shadow event, auto-discovery, or wildcard-event parity is claimed. Generic document/window/root returns remain source-inspected where no real Element consumer exists. |
| DQ-05 | **Proposed pass; reviewer to confirm retained package evidence** | Real pinned CLI build/dist and genuine browser IIFE were established at1c; actual ESM and representative classic routes ran. Root ran standalone no-dist `make test-suite` and canonical `make check` on exact388ce367, both exit0 (1,662 tests/76 steps; canonical 482 docs), with a clean detached checkout. Product/runtime/package bytes did not change after1c. No generated file was edited. |
| DQ-06 | **Proposed disposition pass for assertion-level map, not blanket execution** | The 27 assigned lexical declarations are mapped below as observed, partially witnessed, or unclosed. Source case counts, native action counts, shared witnesses, and future owners remain separate. Independent reviewer determines final status. |

## Assigned 27 declarations

The first17 rows are `test/attributes/hx-target.js`, then5 are
`hx-inherit.js`, then the first5 are `hx-disinherit.js`. “Observed” refers to
actual paired native routes recorded at the cited commit; “partial” means the
route supports only a neighboring or negative assertion, not the full named
upstream assertion.

| File line | Assertion | Proposed disposition |
| ---: | --- | --- |
| hx-target.js:11 | Adjacent CSS target | Partial: CSS target selection and precedence are observed, but a separate source-shaped simple adjacent case is absent. |
| hx-target.js:20 | Parent CSS target | Observed at0b02925c: button owns `#target-parent`, which is its actual parent; separate `#swap-target` stays initial. |
| hx-target.js:29 | `this` target | Not separately native-witnessed in this S02 record; retain only if exact S01 evidence is accepted. |
| hx-target.js:38 | Closest CSS | Observed atfd1e256: actual closest DIV receives response. |
| hx-target.js:47 | Closest wrapped selector | Observed at1a64a514. |
| hx-target.js:56 | Find CSS | Observed at1a64a514 with first child selected and competitor unchanged. |
| hx-target.js:67 | Find wrapped selector | Observed at2ebc3d21 with two descendant spans; first selected, second unchanged. |
| hx-target.js:78 | Inner CSS selector | Observed at1a64a514; target receives response and inner competitor remains initial. |
| hx-target.js:87 | Inner wrapped selector | Observed at1a64a514 with competitor unchanged. |
| hx-target.js:96 | Bad selector target | Partial: a missing/wrong target and generic `window` non-Element targetError/no-request controls exist; the literal invalid selector `bad` was not separately replayed. |
| hx-target.js:104 | `data-*` target/action alias | Not separately native-witnessed in the current root packet; retain only if exact S01 evidence is accepted. |
| hx-target.js:113 | Next CSS selector | Observed at0b02925c; nearest match selected, same-type competitors on both sides unchanged. |
| hx-target.js:132 | Next wrapped selector | Observed at0b02925c with competitors unchanged. |
| hx-target.js:151 | Previous CSS selector | Observed at0b02925c; nearest match selected, same-type competitors and swap target unchanged. |
| hx-target.js:170 | Previous wrapped selector | Observed at0b02925c with competitors unchanged. |
| hx-target.js:189 | Next without selector | Observed at0b02925c with competitors unchanged. |
| hx-target.js:208 | Previous without selector | Observed at0b02925c with competitors unchanged. |
| hx-inherit.js:13 | Disable inheritance | Observed at1c3aaea6: action target receives response; configured ancestor target stays initial. |
| hx-inherit.js:25 | Inherit all | Observed at1c3aaea6 with selected fragment and outer swap. |
| hx-inherit.js:39 | Inherit named attribute | Observed at1c3aaea6 with target inherited. |
| hx-inherit.js:53 | Wrong name, no inheritance | Observed at1c3aaea6; action target used and parent target stays initial. |
| hx-inherit.js:67 | Multiple inherited names | Observed at1c3aaea6 with actual outer-swap effect. |
| hx-disinherit.js:11 | Baseline | Observed in source-shaped route at268508ba: selected snowflake replaces cta. |
| hx-disinherit.js:24 | Disinherit one | Observed at268508ba: full unique response inserted before surviving cta. |
| hx-disinherit.js:38 | Disinherit multiple | Observed at268508ba and representative classic; full response nests inside surviving cta. |
| hx-disinherit.js:56 | Disinherit all | Observed at268508ba: action gets full response; original cta is gone. |
| hx-disinherit.js:72 | Same-element own settings | Initial268 fixture attempt failed because duplicate response routing omitted snowflake; corrected native upstream/ESM pair ated5888b proves container replaced by selected snowflake while button remains. |

## Exact tools, gates, limits and future owners

Compiler `/private/tmp/lykn-p09-a03-tools.eZbgXx/lykn` SHA
`419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034`; Deno
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` SHA
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`; upstream
commit `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`, asset SHA
`d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.
Final exact gate logs: `/private/tmp/lykn-p09-a03-gate.ssmkTR/s02-388ce367-no-dist-test-suite.log`
and `s02-388ce367-make-check.log`. The standalone suite began with target dist
absent. Both results are attributed to root's detached exact-commit checkout.

The initial Lykn inline-if/reset generated-JS failure and the independent
bounded scratch compiler reproduction remain preserved in `reproduction.md`;
they are not product failures at final388 and do not authorize compiler scope.
The exact source URL `hx-disinherit` sentinel route now has a higher ancestor
witness, but the fixture uses `hx-disinherit="hx-target"`, not an explicit
`hx-target="unset"` value. No public test-only export, private non-Element
swap, or full root/document/window consumer is claimed.

The sixth disinherit assertion at upstream line84 remains owned by currentS04
(parent keyup vs child click); boosted declarations at100/117/131 remain S08.
S02 does not close complete config/meta/styles, trigger grammar, wildcard
event evaluation, full shadow event semantics, hx-include, or the rest of
Arc03. Preserve Arc03 source-only workflow, package-consumer obligations and
any exact row that the independent reviewer leaves open.
