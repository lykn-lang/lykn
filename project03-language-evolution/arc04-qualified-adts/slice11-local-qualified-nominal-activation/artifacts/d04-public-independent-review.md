# D04 Public construction — independent interim review

2026-12-17. Read-only source review and real execution against the declared-stable
canonical Public/browser candidate based on compiler d7d7c61a. No joined D04
commit or final make gate has yet been supplied. **Public construction passes
the independently reproduced bounded checks below. Native and Book acceptance
remain pending.** No Python, CUA, mocks, tracked changes or Git mutations.

## Source and parity

Reviewed issued iteration04 at planning 458d2277, and the actual Public diff:
classifier.js, expander-core.js, surface-type-context.js and focused tests.
Exact source SHA256 at this review:

- classifier.js: c7440d319fb9fc211bbc4c9bf14a2b9cab0699f1e28bda1e8b0298392dada286
- expander-core.js: 241636c21d4accaabd4ed2bdceb2e838d9f19008ad0db66cce4866bc6531e3f9
- surface-type-context.js: 145c56d1919f81b7d26521dcba019b83778d23b1b2629cca4a08d921e1d3cfdf
- test/forms/surface-type-context.test.js: 8df4f53c3dc1726364c2fc69a5aa978806978b9cf41fd8cc330e3d6bd786c6b3

Initial classifier/context mirror mismatch was reported while their author was
finishing a declared correction. After the final freeze, all three canonical
modules compare byte-identical to embedded mirrors. No embedded-runtime claim
is inferred from cmp alone.

The candidate records genuine once-expanded qualified value occurrences beside
the D03 calls, resolves their authentic lexical owner handles at seal, validates
exact cases, and replaces only exact contiguous emitted declarations. Inline
export and non-module owners are excluded. Missing or noncontiguous selected
output is an explicit internal error. The replacement uses the existing
HostReference finalizer and both descriptor tables and descriptor records have
null prototypes. Normalized names and reserved tag checks occur only for the
selected construction lane. No generated runtime dependency or flat aliases
are added.

## Independently reproduced runtime

Used the real installed Deno, canonical public-cc/project.json import map and
review/compile-source-route.js, which is generated from its actual Lykn source.
Generated output is under d04-review/target/{public,browser}. Every following
program was separately compiled by each route and executed in a fresh real
Deno process, exit0, with exactly the expected stdout documented in
readiness-and-proofs.md:

- Root's d04-private-owner-construction.lykn: shallow frozen namespace, zero
  singleton, fresh fielded instances, same-owner versus distinct-owner tokens,
  exact tag/brand/payload descriptors, safe own __proto__ payload and payload
  mutation.
- alias-tdz-proof.lykn: `tdz ReferenceError 0`, then `after hello argument`.
  The later success discriminates genuine TDZ from a missing namespace.
- descriptor-pollution-proof.lykn: frozen namespace/singleton, hello payload,
  inherited descriptor getter read count zero, successful cleanup. Each route
  ran in an isolated process, never polluted the compiler/test process.
- owner-producer.lykn and module-instance-proof.lykn: two real separately
  loaded byte-identical emitted modules. Repeated imports of one module and
  repeated construction share its owner token; the second evaluation has a
  different token. Zero singleton identity agrees with actual loader identity.
  Only ordinary exported factory functions cross this boundary, so this does
  not implement or assert an imported owner ABI.
- Root host-shadow-and-checks.lykn on both routes: `valid 11 true`,
  `checked TypeError`, `user bindings false shadowed TypeError`. Real owner
  namespaces named Symbol/Object and ordinary Number/TypeError bindings do not
  capture the compiler intrinsics or defeat the existing checked field guard.
- Root case-property-names.lykn on both routes: `Box 1 TextCase dash`, including
  an owner/member same name and the normalized tag for a dashed case.
- Root value-only.lykn on both routes: `Available true true`, then
  `undefined undefined`, directly demonstrating singleton value activation and
  absence of implicit flat case bindings.

The focused real suite was independently rerun with the canonical import map:
`deno test --config .../public-cc/project.json -A test/forms/surface-type-context.test.js`.
Result **30 passed, 0 failed**, including actual macro-owned construction,
flat inline export preservation, fragment/lax isolation and D03 diagnostics.

The exact unregistered legacy-positional-pattern.lykn Source control was also
recompiled independently by Public/browser. Each output compares byte-identical
to the preserved root release replay, and each actual runtime prints `7`.
This preserves the known cross-route fallback; it does not silently promote
the unregistered legacy case into a declared nominal family.

## Occurrence selection discriminators

activation-proofs.lykn is a Lykn helper compiled with frozen D03, importing the
real Public/browser compilers. It checks actual emitted owner binding presence
on both routes and preserves each output. Ten of ten controls agree:

- Bare-only cases, quoted and quasiquoted case syntax, annotations alone,
  explicit kernel subtree, a lexically shadowed owner and a deeper member path
  do not activate the family.
- A genuine detached qualified value, qualified construction alongside an
  ordinary same-short-named function, and an immutable owner alias activate it.
- The bare-only and same-short programs were also independently executed:
  `flat` and `nominal ordinary`, respectively.

Quoted controls establish selection only; no general quote-runtime claim is
made. The initial helper used reserved binding spelling `public`, which the
real compiler correctly rejected; it was corrected to public-output. A value
projection test string was corrected from a post-list colon into explicit get
before extending runtime claims. These are reviewer probe corrections.

## Native finding awaiting closure

While reading the in-progress native diff, found its value observer suppressed
all direct children of an already-observed qualified call instead of only its
callee. The exact genuine executable argument controls are:

- qualified-value-argument.lykn: `(Outer:Wrap Inner:Empty)`. Public compiles
  and runs `Empty true`; the then-current isolated native CLI compiled exit0
  but real output failed `ReferenceError: Inner is not defined`.
- unknown-value-argument.lykn: `(Outer:Wrap Inner:Missing)`. The then-current
  isolated native check incorrectly exited0.

Reported immediately to root and Native. This is a construction activation and
diagnostic gap, not an S12/Arc06 deferral. Final native acceptance requires
corrected genuine argument observation plus both positive runtime and unknown
case diagnostic on an identified frozen binary. Other native fixes and broad
composition are root-owned and not independently claimed here.

Final S11 matching/membership, scalar/selected annotation guards, removal of
the temporary selection bridge, S12 export/DTS ABI and Arc06 identity remain
outside this bounded Public result. This receipt authorizes no integration or
publication.
