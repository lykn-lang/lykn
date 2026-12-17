# D08 independent source migration review

2026-12-17. Sol 6.1 High. Source reviewed:
46c47dd689b697372202e7092fd71c629b9819a9, parent ce45825269290288f3f117d3f568bdff4b4f7753.
Exactly 15 changed paths, matching D08 ownership. No compiler changes. Reviewed all
15 deltas and relevant local-family/nested-owner/fallback/module-boundary context.
D08 and D10 assignments read fully. This receipt does not review unpinned Book or
D10 work, and does not accept the latest-upstream scratch composition.

## Finding requiring correction in the owned migrated skill

skills/lykn/SKILL.md:903–904's two modified result examples retain invalid typed
parameter syntax: `:args ((Result r) :function f)` and `:args ((Result r))`.
The exact migrated inline examples plus their preceding Result declaration are
retained as skill-result.lykn. Accepted real D06 binary `lykn check` rejects at
2:25: "method call on a parenthesized expression is not supported".
These inline bullets are outside the fence gate, so its green result does not
verify them. This is inherited syntax debt in a now-migrated teaching passage,
not a newly introduced qualification regression. Correct both to `:Result r`
in the ordinary typed argument list. `skill-result-corrected.lykn` makes that
minimal correction and adds a real map/unwrap call: actual native compilation
and execution pass and print 12. No product files were edited by reviewer.

## Personally executed evidence

Archived exact committed D08 examples/docs/skill/lib into this review directory
with real `git archive 46c47dd6 ... | tar -x`. All runtime sources below come
from that pin, not the concurrently changing author checkout. Used accepted
D06 optimized binary `../lykn-d06`, SHA-256
436c26752278613ed7b85eaffe62da1385fd89af54e40970167a86607304727c.
Runtime Deno 2.9.6 at /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno;
DENO_DIR=/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno.

Independently compiled real lib/consl/mod.lykn from the same archive to consl.js;
runtime.json maps @lykn/consl to that actual generated module. No fake/substitute
library or harness. Native strict compilation passes all five full examples.
Native checked execution passes data-types, geometry-and-units, guessing-game
and showcase; stdout and stderr are retained per example. Checked output:

- data-types prints unwrap Some 42 / None 0; saved/not-found outcomes; tree sum 6;
  positive/zero/negative/absent; host/port; Duncan/anonymous/error: timeout.
- geometry prints {"fahrenheit":32,"celsius":0,"square":12,"circle":6.283185307179586,"triangle":12}.
- guessing prints ["too high","too low","too low","correct"], preserving termination.
- showcase prints all three shape descriptions and unchanged cell/thread/user logs.

Full threading fails at its unchanged first `str:trim` expansion with ReferenceError
str is not defined. That source region is unchanged by D08. The actual ADT and
ordinary nil-binding suffix (source lines 81 onward with original import retained)
is separately compiled and executed as threading-adt.lykn: found Duncan/42,
not found, got name Duncan, no name, value present 42, doubled 84. This is suffix
runtime coverage, not a whole-file runtime pass.

Native stripped data-types and geometry both compile/execute and their stdout
compares byte-for-byte to checked output. Actual canonical Public Source through
the retained Lykn-authored public-compile driver compiles/executes those same two
full committed examples; their stdout also compares byte-for-byte to native.
Driver config imports canonical Source modules, not stale built mirrors.

Independently ran actual `lykn test --docs` over all ten changed Markdown files,
with --out-dir in this CDC review directory, cwd the root-maintained latest compiler
composition for normal package resolution. Result: 320 passed, 0 failed. Full
output retained in docs.log. This is fence validation of exact D08 docs using
D06 CLI, not a native latest-upstream or Book gate. The author separately records
nine skipped snippets; the wrapper's own execution output here reports the 320
executed pass count. Do not treat inline examples as fenced coverage.

Exact focused compile/run shapes (from this directory):

```
/private/tmp/lykn-s11-migration/cdc/lykn-d06 compile examples/surface/data-types.lykn -o data-types.js
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --no-lock --config runtime.json data-types.js
/private/tmp/lykn-s11-migration/cdc/lykn-d06 compile --strip-assertions examples/surface/data-types.lykn -o data-types.stripped.js
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run -A --cached-only --no-lock --config ../public-config.json ../public-compile.js public examples/surface/data-types.lykn data-types.public.js
```

The same actual commands were run with geometry-and-units, and checked native
commands with guessing-game/showcase/threading. PATH contained the real Deno
binary directory during Lykn commands. No Python, mocks, product/plan/ref writes,
reverts or promotion. Existing absolute filename/artifact retention rules remain.

## Disposition

The source migration is behaviorally coherent in the exercised scope: private
families, named nested Option payload, zero-case values, owner-qualified patterns,
explicit open fallbacks and exported-compatibility caveat agree with D08's bounded
contract. One correction is requested for the two owned skill bullets above.
The pre-existing tracked showcase.js is not an active generator input; leaving
it unchanged follows D08's explicit artifact rule and author disposition.
No other blocking finding found in this source-only review. Compiler activation,
export ABI, browser budget, full latest composition, Book and D10 remain separate.

## Repair review — PASS at 48a05c9b

The coordinator committed exactly the two requested inline bullet corrections as
48a05c9b95b7e436f3c3b24458b6e6847ff62b46. Independently read the full repair diff,
which uses ordinary `:Result r` arguments, explicit :returns :Result/:any, and
`do (throw ...)` for the value-position failure arm. Archived exact repaired skill
as SKILL-fixed.md and copied those exact three declaration forms into independent
skill-result-fixed.lykn, adding a doubling success case and caught error case.
Real native checked, native stripped and actual canonical Public Source each
compile and execute, printing exactly `42` then `offline`. The original syntax
finding is resolved. No changed fence needs rerunning because these are two
inline bullets, and the separate real inline reproduction is the discriminating
check. D08 source migration is independently accepted at 48a05c9b in this bounded
scope, with the previously stated unrelated threading, activation/export, size,
Book, D10 and latest-composition limits retained. No reviewer product writes.
