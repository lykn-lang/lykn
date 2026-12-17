# D04 Native construction — independent interim review

2026-12-17. Parent d7d7c61a. Read-only review and real runtime; no Python,
CUA, mocks, source edits, Git mutations or publication. **The repaired
construction packet passes; final native acceptance remains pending the
reserved-owner correction and exact joined candidate/gates.**

Reviewed the native changes in LocalTypes, lexical owner observation, analysis
collection, TypeRegistry, ScopeTracker and namespace emission. Active selection
uses authentic same-unit owners before the legacy flat projection is built.
Only activated private declarations omit flat constructor bindings; inactive
and inline types continue through the prior registry. Runtime name collision
checks cover the new namespace binding. Emission scopes the fresh token and
helper names in a declaration-position initializer, uses finite HostReference
intrinsics and computed data keys, and gives both descriptor tables and records
null prototypes. No matching or named membership implementation is accepted by
this construction review. match_subject.rs changes only test call signatures.

## Reproduced defect and correction

The initial value observer skipped every direct child of an observed qualified
constructor call while trying to suppress duplicate observation of its callee.
This incorrectly suppressed genuine argument values. Exact sources preserved:
qualified-value-argument.lykn and unknown-value-argument.lykn.

The then-current native binary compiled `(Outer:Wrap Inner:Empty)` exit0, then
real Deno failed `ReferenceError: Inner is not defined`. Public ran the same
source as `Empty true`. Native check also wrongly accepted
`(Outer:Wrap Inner:Missing)`. This was reported immediately; the minimal repair
requires the actual final locator role Child(0), in addition to the observed
qualified parent. Genuine argument children now remain in the lexical walk.

The author-declared stable rebuilt binary was copied without rebuilding to
target/native-lykn. SHA256:
9be9c78877a4c9f900a9bf4f1189683f344a20edda2243f9e09b2e4479073d25.
On this exact binary, the positive source executes `Empty true`, and both check
and stripped compilation reject the unknown argument case at 3:24 with
`unknown case 'Missing' for type 'Inner'`. The source adds both controls to the
existing real analysis test. This closes the argument-observation finding on
the identified binary.

## Independent actual runtime packet

All commands used real Deno PATH/DENO_DIR and scratch XDG cache. Sources and
expected stdout are in readiness-and-proofs.md; native output is under
target/native and target/native-strip. Independently passed:

- Main construction witness: native check, checked compile/runtime and stripped
  compile/runtime; exact full expected descriptors, tokens, singleton identity,
  __proto__ payload and payload mutability.
- Native kernel JSON from that witness, then the real Public JS writer using
  the Lykn-authored write-native-kernel helper, followed by real Deno runtime:
  exact expected main stdout.
- Alias TDZ checked and stripped: `tdz ReferenceError 0`, then
  `after hello argument`.
- Descriptor pollution in a standalone fresh process: no inherited get reads,
  correct frozen namespace/singleton, payload hello and successful cleanup.
  Compiler retains its pre-existing unused previous-get warning.
- Real separately loaded byte-identical producer files (cmp0): same actual
  module instance shares token/zero singleton; separate evaluation differs.
- Book field-check source: checked runtime `TypeError`; stripped runtime
  `twelve`, each exit0.
- Inert quote/annotation control emits JS and default .d.ts byte-identical to
  root's frozen d7 baseline (both cmp0), executes `legacy`, with existing unused
  Label warning. No quoted-data or annotation spelling selects a namespace.
- Real inline legacy exported producer and named-import consumer execute
  `Text inline legacy`. Default .d.ts remains the structural exported Label
  union and flat `export function Text(value: string): Label;` declaration.

## Reserved active owner pending

Root independently found an active owner named package still emitted invalid
JavaScript. I reproduced it on the above binary with the actual root source:
`(type package (Case :string value)) (package:Case "namespace")`.
Native compilation exits0, then real `deno check --no-config` exits1 with
SyntaxError at package.Case. Output is preserved as
target/native/reserved-before.mjs. Public correctly rejects this new binding.
Root has sent the minimal active-binder validation repair to Native. This is
a required constructor checkpoint fix, not a later ABI/matching deferral.
Rerun active/inactive controls and record corrected hash before acceptance.

Root's earlier double-invoked native initializer failure was reported to this
reviewer; I inspected the repaired source and all successful runtimes above
use its corrected one-call initializer. I did not independently execute the
earlier double-call candidate, and do not relabel that observation independent.

## Reserved-owner closure

The final reserved-name repair was independently frozen as
target/native-final-lykn, SHA256
cca9583e502caf38ab99ede293daf9f4f112713b310e07d546437ca96b5ac4e8.
Read the minimal source delta: an active namespace name uses the existing
shared reserved-binding validator, while an inactive legacy type name does
not acquire a new runtime binding rule. Real native compile now rejects the
active package owner at 1:7 with the established reserved-word diagnostic.
The explicit inactive reserved owner control compiles and executes
`legacy namespace spelling`, retaining its prior unused package warning.
This closes the reserved-owner finding. The real source test also covers eval
and arguments as forbidden strict-mode bindings.

On that final binary, main construction JS is byte-identical to the already
executed corrected output (cmp0). The genuine argument-value control still
executes `Empty true`, and the unknown argument still rejects at 3:24.

No native finding remains in this bounded review. Full make check,
optimized/mirrored composition, build/dist and paired Book render remain
root-owned gate evidence, to be linked separately on completion.
