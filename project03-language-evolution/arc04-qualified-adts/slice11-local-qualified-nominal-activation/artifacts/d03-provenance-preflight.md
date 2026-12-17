# D03 independent provenance and expansion preflight

2026-12-17. Read-only preparation for a later stable-candidate review. No D03
implementation verdict is given here; native/public authors are still active.
No Python, CUA, tracked edit, commit, mutable-source build or integration.

## Contract and revisions read

- Issued `cc-prompt-iteration03.md` in full at planning `e21fbc3e`.
- `artifacts/d03-baseline-controls.md` at its recorded commit
  `6489f2497f37617594b8d8236093ffb62a9ab6fa`.
- Macro-spread and member-suffix witnesses at
  `231afbba9e76c207ee15fcb5d2e7df948f7face4`.
- Root's current `d03-operator-nested.lykn` and
  `d03-explicit-operator-nested.lykn`, copied unchanged into this directory's
  `d03/` scratch folder.
- Exact baseline compiler source at D01
  `c8a04caa935fd204d65bfac46937c9c304b0217c`, particularly CLI prepare_source,
  classify_kernel_escape/classify_form_strict, lexical owner call traversal,
  and the actual public expander's escape/default/direct-argument paths.

The contract is fixed direct qualified calls only: authenticated local owner
plus absent case, zero-case call, or wrong fixed arity gets the agreed diagnostic
in checked/stripped Source. Ordinary/shadowed/dynamic/imported receivers,
computed/deeper/detached calls, explicit kernel descendants, fragments and
whole-unit lax retain their promised lanes. Known fielded spreads remain outside
fixed-arity enforcement; missing/zero cases still fail with spread operands.
Runtime namespace and full nominal feature acceptance remain future composition.

## Exact native provenance risk and reproduced baseline

At D01 `classify_kernel_escape` strips an explicit `kernel:+` head to ordinary
`+` and returns KernelPassthrough. Strict ordinary `+` also becomes
KernelPassthrough. Thus skipping every KernelPassthrough suppresses legitimate
Source children; checking all their descendants diagnoses explicit kernel
children that the contract preserves. This cannot be solved by capitalization,
span text or a blanket enum-variant test.

The existing CLI prepare_source sees ClassifierOptions before analysis::analyze.
Any strict/lax provenance path must be deliberate there, with the actual
pre-stripping source role retained when needed, while ordinary analysis callers
retain their contract. Native occurrence locators distinguish repeated macro
syntax; span equality alone does not.

Independently compiled the two root controls using frozen exact D01 CLI with
explicit real Deno PATH/cache and scratch XDG cache. Both --kernel-json commands
exit0, with only unused Label warnings. Their emitted kernel JSON is
byte-identical (`cmp` exit0):

    (type Label (Text :number value))
    (+ (Label:Missing 1) 0)

versus explicit `(kernel:+ ...)`. This is a concrete before oracle. D03 must
reject the first and preserve the second without changing the latter's output.

## Public once-expanded arguments and suffix controls

Read actual D01 expandExprInner, expandDirectCallArgument,
expandDirectSpreadArgument, planDirectCallArguments and preparation/strict
settlement. Explicit escape is handled earlier and marks kernel output; a
macro may produce a spread node only during the real argument expansion.
A pre-expansion syntactic arg count will misdiagnose the committed two-field
Pair witness as one argument. Expanding a macro again to discover its role
violates the existing one-expansion contract and may repeat effects/definitions.
The validator must consume the actual expanded argument plan or its role facts
at the same real occurrence, before later call lifting loses that shape.

Independently compiled committed macro-spread and member-suffix witnesses in
fresh processes through actual frozen public Source and browser entrypoints:
four successful compile commands, all exit0. Public output contains:

    return Pair.Both(...items);
    const spreadNested = Pair.Both(...[1, 2]);
    const indexed = Label.Text[0]("ordinary indexed call");
    const chained = Label.Text.call(null, "ordinary deeper call");

These are compilation oracles; no owner namespace runtime success is claimed.
Single member-join recognition must exclude an index suffix even when the atom
contains only one colon, and exclude deeper colon joins before owner-relative
case lookup. Otherwise a known owner's indexed call can become a false unknown
case error.

## Legacy, recovery and eventual stable review

The accepted independent D01 run already reproduces both compatibility
populations: registered prelude named-field projection with no runtime provider,
and strict public Legacy positional fallback. Preserve them in D03 and do not
reinterpret bare PascalCase structural patterns as owned constructor calls.
Macro-free control → invalid → same control → lax invalid is the clean existing
recovery oracle. The baseline duplicate user-macro-definition behavior across
whole compiles is separately recorded; do not claim to fix it with owner state.
Two same-template macro occurrences within one source unit still discriminate
owner scope and must not collapse by span.

Await a stable exact candidate and route artifacts. Then inspect exact diffs,
verify native strict/operator/escape/raw boundaries, public spread-once and
Legacy controls, each static error message and valid-output hashes, without
judging transient shared source or rebuilding from it prematurely.
