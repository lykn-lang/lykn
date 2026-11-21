# S08 public binding design and baseline

2026-11-20. The approved design pass traces public binding state,
replays S07 probes and sizes the implementation. The observed source
is `698a6ecea1319e94df70a8cf22434384bf113992` on
`codex/qualified-adt-core`. S06's public generated-name contract and
S07's exact native contract are the accepted inputs. BS-08 and BS-09
are open. The [replay archive](s08-baseline.tar.gz) retains the actual
Lykn probe programs, input bytes, emitted modules and command streams
that distinguish compiler phases and consumers.

## Observed public behavior

`lykn(source)` from the canonical Deno package, the staged browser ESM
facade, the newly built browser IIFE, and `lykn(source)` from the
cold-materialized package return byte-identical result logs for the
ten whole-source inputs. The ESM facade used the canonical `lang/`
mapping. The IIFE used the browser-specific expander selected by the
actual build. Each admitted result executed in its own offline Deno
process. The IIFE test exercises the browser compile entry point in
Deno. DOM loading and browser permissions are outside this baseline.

| Fixture | Accepted S07 native result | Observed public result in all four routes |
| --- | --- | --- |
| Outer `some-name`, inner `someName` | `1` | `2` |
| Free `someName`, local `some-name` | `41 1` | `1 1` |
| Escaped inner identifier | `1` | `2` |
| Forward helper | `41` | `41` |
| Catch explicit spread | `100 8` | `8 8` |
| Catch explicit rest | `100 8` | Object expression rejects three-element alias |
| Catch spread default | `100 41` | `41 41` |
| Catch rest default | `100 41` | Object expression rejects four-element alias |
| Catch spread shorthand | `100 8` | `8 8` |
| Catch rest shorthand | `100 8` | `8 8` |

The real `expandExpr` fragment path followed by kernel `compile`
reproduces the three lexical failures on single-form, self-contained
`do` fixtures. Direct raw `compile(read(...))` on a kernel shadow
control normalizes the supplied names and prints `2`. Retain the
literal raw writer contract where the input supplies its own names.

Native `--kernel-json` followed by `compile(JSON.parse(...))` executes
the corrected foreign read and all three spread cases with the exact
native values. All three native rest JSON cases fail in the public
writer. The native rest shorthand fixture contains an explicit alias
to preserve the original key after renaming. A separate no-collision
rest fixture prints `8` natively and fails in public Source compilation
with the same three-element alias diagnostic. For the explicit rest
and rest default cases, the public `expand` phase succeeds before
`compile` rejects the nested object.

The S07 opaque index fixture is rejected by the native compiler with
a suggestion to use structural `get`. The current public compiler
executes it as `[ 0, 41 ]`. The structural `get` control executes
`[0,41]` publicly and `[1,41]` natively. This gives S08 opposing
before cases for exact resolution and the chosen opaque diagnostic.

One nearby dispatch control exposes a separate shared gap. With a
callable bound to `array` inside a nested legacy catch spread and a
body `(array 7)`, both current compilers print `[ 7 ]` even though
the caught function would return `8`. It was a mistake to assume
this was a passing native oracle. Preserve both actual outputs.
Investigate early catch binding and form selection as a separate
shared question if that behavior is to change. The S08 planner must
preserve the form or call role it is given.

## Binding state and failure boundaries

- `packages/lang/mod.js` and `packages/browser/compiler.js` both run
  reader → host-specific expansion facade → kernel compile. The
  browser bundle selects `expander-browser.js`. Both expansion
  facades share `expander-core.js`.
- `expandWithMacroImports` copies ordinary syntax by occurrence and
  creates a generated-name allocator. `pass2ExpandAll` creates its
  own exact spelling set and type context. Expansion uses that set
  for form versus call dispatch as it lowers. A `binding` tag is
  a role marker rather than a runtime binding identity. Ordinary
  value emission in `compiler.js` still projects spellings through
  the JS identifier mapping. Hoisting, defaults and TDZ need the
  runtime writer's regions in addition to the expansion environment.
- Sanctioned kernel forms and private host/completion requests are
  attached to object identities through weak storage. Syntax cloning
  deliberately retains these objects. Whole-source expansion
  materializes invocation anchors and host references at its end.
  `expandExpr` creates its own environment, validates/finalizes its
  fragment and lowers host references. Public `compile` is also a raw
  kernel consumer. It lowers private host references when available
  and validates emitted host roots. The plan must preserve private
  authority through AST changes and through failed calls.
- A malformed `get` after a local `array` binding reached the real
  compiler error. The next clean compile in the same process
  generated byte-identical code to its own prior successful call and
  executed `[4,5]`. This passed in canonical, fragment, browser
  ESM, one reused IIFE instance, and materialized routes. A separate
  `expand`/emission trace confirms the failure happens after
  expansion and leaves the ordinary caller AST unchanged. The two
  rest admission failures also recover in the same public instance.
  These are bounded baseline checks. S06's documented macro
  registry, import cache and monotonic gensym stream stay distinct
  from the new per-unit binding plan.

## Recommended delivery order

**First close the public catch grammar gap.** A bounded prerequisite
can make the three previously accepted native rest forms compile
through the public writer, including the JSON emitted by the native
compiler. This yields a useful delivery independently of name
allocation. In `packages/lang/compiler.js`, the catch arm currently
uses `compileExpr` on its parameter. Array spread processes its
operand with expression grammar. The expression dispatcher also
processes rest through expression grammar, so it reaches the object
expression parser with an alias tuple. Make the catch writer's
child modes explicit. Keep legacy expression pairs and raw underscore
behavior. Take the ordinary pattern route inside `rest` and for the
binding side of defaults or aliases where the corresponding native
writer does so. Align canonical catch discard lowering and catch-name
discovery in `surface-helpers.js` and `binding.js` when the actual
child mode requires it. Reuse `compilePattern` for genuine ordinary
pattern subtrees. A blanket conversion of catch binders to ordinary
patterns would lose legacy keys and rename semantics.

Acceptance for that prerequisite runs the three native rest JSON
fixtures and the collision-free Source case to completion. Its
opposing controls cover direct legacy pairs, nested spreads, quoted
keys, defaults and raw versus canonical underscores. Use a same-
process failure/recovery check, an ordinary declaration-pattern
control, a mirror check for changed embedded files, and the real
public/browser/materialized consumers. Confirm each test's expected
admission at the relevant phase. The named `array` catch dispatch
control remains a separately recorded shared behavior.

**Then deliver public exact names in S08.** Make a private runtime
binding plan over owned expanded Source. Build it after expansion
has selected form versus call and prepared private bindings. Apply
it before host invocation/reference materialization so that those
passes see the final occupied names. Retain the raw kernel writer's
physical-host validation. Work out the exact Source protected-root
validation mode separately from raw physical checking. Preserve
the source-located opaque-interop policy and the distinction between
actual JS identifiers and data such as quoted keys. Account for
generated value sentinels before attaching exact Source identity.

Use one explicit writer-backed inventory of declaration sites,
executable references and fixed data. Use stable occurrence paths
where input objects can share identity. Identify declarations at
their real runtime owners, resolve reads and writes by exact
spelling, and choose physical names without capturing foreign
targets. Compare actual emitted roles for callable defaults,
catch grammar, loop headers, class/self, switch, labels, properties
and module import/export slots. Preserve aliases when a rename
affects a key or exported name. Keep existing dispatch and schema
constraints on the JSON boundary, using valid stable kernel spelling
for any form-spelled ordinary call. Avoid elevating spelling or
serialized data into private authority.

Define the fragment scope from the supplied occurrence tree. Its
existing optional environment informs expansion dispatch. It does
not give a private identity map for declarations in another compiled
unit. Treat external names as fixed and reserve their emitted
spellings around fragment-owned declarations. Demonstrate isolation
on success, late failure and reentrant macro calls, and compare
input and output boundaries independently. This owns the same
language behavior through both host facades, with browser and
materialized tests as consumers of the shared implementation.

The full S08 assignment still needs a writer-role census small
enough for independent review and a worked scope/allocation recipe
before issue. The current baseline supports splitting off the
catch prerequisite. It provides no evidence that a partial
whole-source renamer could safely activate. BS-09 retains final
native/public composition, and later qualified and library work
keeps its existing gates.

## Reproduction

The archive contains `probe.lykn` and `lifecycle.lykn`. Compile both
with the release CLI at the named pin. Its SHA-256 is
`41b6adc2d2288af22e6aee2293cb104684f420b0e6e258cc895c6c0dec6c1717`.
`fixtures/` has the exact input files. The four opening S07 native
controls and six catch inputs came from the final S07 replay archive.
The new fragment cases wrap three native inputs in one `do`.
The native JSON inputs are actual `compile --kernel-json` results.

The executed module runner takes the route, fixture folder, output
folder, browser bundle path, then input basenames. The lifecycle
runner takes `whole`, `esm`, `bundle` or `fragment`, the bundle
path, and an optional Source file for its failing compile. Directory
names in archived import maps are the original scratch paths.
Repoint their file URLs when replaying elsewhere. `canonical.json`
maps `lang/` to canonical source and `browser/` to the staged ESM
package. `materialized.json` maps `lang/` to a new owned XDG
materialization. Build the browser bundle with the pinned CLI
`build --browser` from a disposable source snapshot. To populate the
materialized path, run the archived macro trigger through a copied
CLI outside the source tree with an empty owned XDG cache. The
trigger prints `42`. The canonical and materialized expander and
compiler files compare equal.

Deno 2.9.6 used the established dependency cache and `--cached-only`
for the probe imports. Generated-module child invocations use
`--no-config --cached-only --no-remote --no-npm --deny-net --no-prompt`.
The browser build printed the existing astring export-condition
warning and a registry resolution line. The result demonstrates the
actual bundle path and says nothing about a cold dependency build.
The native task checkout stayed clean. No implementation gate is
closed by this design evidence.
