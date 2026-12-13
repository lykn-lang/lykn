# S03 pre-generator naming refinement01

2026-12-13; dated addendum to initial242-line prompt5d0e3370, ONLY its step7
generated-starter naming choice. Preserve that issued prompt unchanged. Main
S03 source work was allowed to proceed; generator/template portion was held
briefly for this exact source assessment. No generator edits had started when
CC acknowledged that hold. S03 remains initial implementation/corrections0/5;
this pre-edit routine refinement resets no existing slice history or criterion.

Root approved preserving ordinary `plugin create NAME`→plain local add→
`lykn NAME test-command` naming. A fixed greeter hint for every NAME would
change that expectation unnecessarily. The approved greeter example still
results exactly when NAME is greeter.

## Exact bounded rendering seam

Immutable source287ad069: bundled cli.lykn imports valid-plugin-name and
render-template from mod.js, reads the nine templates, then calls the pure
render-template(name, source) for each around lines60–76. It validates names
with the existing ASCII lexical predicate. mod.lykn's render-template currently
validates then replaces __PLUGIN_NAME__. Current CLI already uses `:length`
property access and starter CLI uses JSON:stringify; no new API/import is needed.

Keep both exported function signatures and all CLI/destination/acquisition/
native-bootstrap permission behavior unchanged. Modify the existing Lykn
renderer and package-deno template narrowly:

- Template plugin metadata becomes v2 with a quoted JSON string marker
  `"commands": "__PLUGIN_COMMANDS__"`.
- After normal name replacement, render-template constructs a small Lykn
  array/object of ONE declaration using NAME, ./cli, summary Greet a person
  when name:length<=128. Otherwise use an empty array. Existing predicate
  guarantees ASCII, so its length equals the v2 byte bound.
- Standard JSON:stringify of that known array replaces the exact QUOTED
  marker in the template. Other template inputs without the marker retain
  their existing output. No handwritten JS, shell/data helper or general JSON
  framework; the new logic is ordinary Lykn in the existing pure renderer.

Thus ordinary names advertise the matching suggested command; otherwise-valid
names over128 remain accepted by existing host/scaffolder validation and get
valid v2 commands:[] plus existing export/package-basename fallback. Do not
truncate, invent a different name or add a global128 restriction. Empty hints
are explicitly valid v2. Builtin generator's own metadata may still use fallback;
it must not pretend to be a greeting tool or invent dynamic destination grants.

## Discriminating checks and release

Add pure renderer boundary checks128→one matching hint,129→empty hints and valid
JSON/source metadata, with ordinary template replacement unchanged. Follow
actual public create of custom-named starter (not greeter), build/generated
tests/dist, plain separate-consumer add and ordinary NAME test-command invocation;
verify hint/name/summary, assets/context and absence of --as necessity. This
guards Duncan's original test-plugin example and actual consumer defaults.

Retain separate v2 metadata129 hint rejection and legacy --as/scaffolder lexical
acceptance controls; generator fallback does not weaken metadata limits. Tests
and implementation follow the same Lykn/product Rust policy and current full
gate/independent requirements in the original prompt. No extra architecture,
public-v2 publication, endpoint or platform claim.

Root approved the exact seam and128/129 plus actual named-starter proof before
this issue. Generator portion is now released under the existing S03 source
lease after CC reads/acknowledges this addendum. No further root/user hold or
new pre-edit proof requirement; ordinary implementation details remain CC's.
