# S02b · CDC verification

**Accept local S02b** at `4f0a55e1f3d2f6d82e574de0711fcd5adcd9cee1`,
tree `e11a8a151dc0b5795ea7acffc428ea8082c1b25d`. CDC read back that commit,
matched the frozen correction digest and confirmed a clean source worktree.
Source home is `lang/.worktrees/p03-a22-constructors`, branch
`codex/p03-a22-constructors`; baseline is S02 `2400fa8b`. No remaining S02b
blocker was observed. This is local slice acceptance, not release or arc closure.

Sol 6.1 High CDC independently reviewed Luna 6 High CC under the authorised
Autonomous Mode arrangement. CC authored product changes and tests; CDC
authored separate Lykn research witnesses and executed independent checks.
Lead owns Git, planning ledgers, release checks and the evidence packet.
Reviewed 2026-12-26.

Evidence is retained in [reader-evidence.tar.gz](artifacts/reader-evidence.tar.gz).
Original paths below are relative to the assigned source worktree. CDC's
inputs/logs are under `target/a22-s02b-cdc`; CC and lead evidence are under
their corresponding `target/a22-s02b-{cc,lead}` directories. The archive excludes
binaries and caches. CC observations are doer-attested unless reproduced below.

## Requirement disposition

| Row | Independent disposition |
| --- | --- |
| RI-01 | Reviewed both readers, native/JS reconstruction, macro transport, printers, binding roles and structural consumers before implementation. The [design and role matrix](artifacts/reader-intent-design.md) separates actual syntax grouping from data/pattern/expression roles. Exact S02 baseline witnesses reproduce 96 accidental admissions across Public and native check/checked/stripped, alongside 64 positive observations. Lead's broader independent baseline is preserved separately. |
| RI-02 | Container-owned origin now distinguishes all six reader-generated prefix containers. Syntax-list checks cover selected type/constructor/formal/binding/arm/class/property/import roles. Native check-only compilation visits resolved nested executable roles before emission, including inline export bodies. The first frozen candidate missed authoritative named-import paths; correction02 repairs the source and early module decoders. Final diagnostic matrices pass, including empty literals and all six origins. |
| RI-03 | Independently exercised explicit names, real arrays/objects, destructuring, macro identity, retained children, fresh splicing and extracted heads, shadowed calls, discarded earlier function clauses, object keys/values, source-backed modules and quoted/quasiquoted data. Origin stays on its original container and out of emitted user values. Reviewed native protocol and equality tests and the public API consequences below. |
| RI-04 | Independently reproduced 92 focused Deno tests, five native reader/import/discovery tests, 7+5 native module/interface tests, origin and dispatch unit tests, workspace all-target/all-feature checking, formatting and diff checks. Independent custom matrices add 395 final compile/check/runtime/expansion observations plus separate module and quote witnesses. Lead reports release140/140 and supplemental85/85, with DD-37 at117923 bytes. Full integrated corpus gates remain with S03 and the lead. |

## Source and API review

The existing list representations remain structural lists. Rust adds
`ReaderOrigin` and `origin: Option<ReaderOrigin>` to public `SExpr::List`;
JavaScript retains `type: "list"` and `values` with an optional documented
`origin` union. The six cases are array, object, quote, quasiquote, unquote
and unquote-splicing. Ordinary explicit lists remain unmarked. Structural
`as_list` access remains available; `as_syntax_list` / `isSyntaxList` express
the stronger grouping requirement. The source and embedded JS copies agree.

This changes Rust's public variant construction/destructuring API: downstream
direct list constructors need an explicit absent origin for ordinary generated
syntax, and exhaustive field patterns need adaptation. Rustdoc explains the
representation and `as_syntax_list`; JavaScript's ListNode/read contracts document
the optional field. This is an intentional syntax API change, not a claim of
byte-identical ASTs. Workspace checking includes integration tests that construct
the Rust variant directly.

Origin belongs to the container rather than its synthetic head. Cloning or
rebuilding the same occurrence retains it; constructing a fresh list does not
inherit its old parent's origin, while retained child containers keep theirs.
The native JSON macro protocol carries the fact explicitly and rejects invalid
origin tags. Native `PartialEq` continues to compare existing S-expression
values without origin, preserving actual macro-data equality. The roundtrip
unit test asserts each origin explicitly rather than relying on that equality;
it also checks that a fresh list has no origin. Runtime arrays/objects acquire
no compiler metadata property. A user object property named `origin` remains
ordinary data in independent runtimes.

Native Display, diagnostics/source serialization, CLI formatting and macro
syntax formatting preserve prefixes when reconstructing source. The dispatch
reader requires actual parentheses after `#a` / `#o`; another prefixed list
cannot supply those parentheses. Public already rejected that malformed nesting.
No source-coordinate heuristic, name ban or compatibility grammar was added.

The native `reader_intent` walk is necessary because macro-free expansion can
return input untouched and check-only compilation stops before nested emission.
It follows resolved executable roles, skips macro/quote data, visits inline
export declaration payloads and distinguishes object keys from selected values
and computed expressions. Guards use the effective selected function clauses,
preserving last-group-wins behavior. Genuine array/object patterns remain legal
inside outer syntax formal/binding groups. Ordinary threading expression roles
were not reclassified as grouping sites.

Correction02's source boundary is significant. A JS writer-only guard was too
late: generic expression expansion could rebuild import specifier containers
as plain lists, and interface/module preparation could extract or mutate them
first. Static imports now retain their grammar containers; a shared import
group validator runs after lexical/macro dispatch and before lowering, and at
raw module/forwarder/interface decoders. Native shares the grouping predicate
with resolved validation and early source/module discovery; binding projections
stop introducing synthetic locals from invalid groups. Dynamic module operands
remain expression roles. No generic scalar-string quasiquote repair is retained.

## Independent final execution

All commands ran from the assigned source worktree. Cargo used only
`target/a22-cc`, with `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
CARGO_PROFILE_TEST_DEBUG=0`. Heavy builds were serialised with the lead/CC.
Native macro runs used existing Deno cache plus isolated scratch cache/tmp.

- `deno test --config project.json --import-map target/a22-s02b-cdc/import-map.json
  -A test/forms/reader-intent.test.js test/forms/module-entry-selection.test.js
  test/forms/producer-build.test.js test/forms/producer-closure.test.js
  test/forms/modules-consumers.test.js test/forms/imported-type-interfaces.test.js
  test/reader/dispatch.test.js test/reader/backtick.test.js
  test/expander/quasiquote.test.js test/expander/macro-basic.test.js`:
  exit0, **92 passed,0 failed**; `final-deno.log`.
- Replayed the frozen task-built CLI test executable
  `target/a22-cc/debug/deps/lykn-8fa26d56b7d60d08` with filters
  `named_imports_ module_discovery_rejects_reader_named_groups reader_`:
  exit0, **5 passed,301 filtered**, no ignored tests;
  `final-native-reader-import.log`. These exercise native check and both compile
  assertion modes, preservation controls and early module discovery.
- Replayed task-built native `resolved_modules-0b705378dc4645bd` and
  `type_interfaces-4f96d9fd3a8a3aa9`: exits0, **7+5 passed**, no filtered or
  ignored tests; `final-native-{modules,interfaces}.log`.
- `cargo check --workspace --all-targets --all-features`: exit0;
  `final-workspace.log`. Then separate `cargo test -p lykn-lang --lib` filters
  `reader_origins_round_trip_as_syntax_containers` and
  `data_dispatch_requires_parenthesised_group`: exits0, **1+1 passed**;
  `final-native-{origin,dispatch}.log`.
- `cargo fmt --all -- --check`, `git diff --cached --check` and unstaged
  `git diff --exit-code`: exits0; corresponding `final-*` logs.
- `role-controls.lykn`, compiled using the preserved S02 native CLI and run
  against final source, passes **200 observations**:24 malformed programs each
  refused in Public/browser/native check/native checked/native stripped
  (**120 refusals**) and16 legitimate programs on the same five channels
  (**80 positive observations**, including64 actual runtimes). Each emitted
  program runs with no config/remote/npm fetching and exact expected stdout.
  `final-role-controls.log`.
- `import-controls.lykn` separately passes **195 observations**:25 malformed
  source/identity programs on Public/browser strict/browser lax/native check/
  native checked/native stripped (**150 refusals**, all asserting the grouping
  diagnostic); seven legitimate programs on six channels (**42 positives**,
  including35 runtimes) plus three quoted-payload expansion checks. A real local
  provider exports `array`, `object`, `Name`, `Other` and a default. Explicit
  names, aliases, default, side effects, identity and freshly spliced/reused-head
  imports produce exact values. Direct authored negatives retain actual spans;
  macro-returned syntax retains the existing default transport span.
  `final-import-controls-2.log`.
- `modules-controls.lykn`: fresh generic provider products and consumer ESM
  execute on Public and browser module profiles, printing `5 [1,2] user`.
  Malformed provider clauses and nested consumer arms reject for syntax grouping;
  ordinary entrypoints refuse module options. Reader shape and per-container
  ownership are asserted; `final-modules-controls.log`.
- `quote-controls.lykn`: current Public/browser emitted quoted declaration
  payloads match exact S02 Public output, and three ordinary quasiquote examples
  match baseline core expansion structures after excluding the new syntax fact.
  `final-quote-controls.log`. This does not invent standalone quote runtime
  semantics. Import quoted data is separately inspected through expansion.

The frozen correction was staged by the lead after the above source freeze.
CDC matched the correction-against-candidate1 binary patch SHA-256
`98d687b826c2bd7711a6d261394f06a7b2c46c93f9df12c32bfc9e36a303db5e`.
Before staging, its tracked delta was
`176d531865c1c170b7ee9e9930dfe81f9465a65eb049a9c12b7806a7af69fc32`;
the two new source/embedded `import-groups.js` copies each hashed
`44b94e1df95865dc55a2711b15faa26b608966f2f322889dca736cfcae4cfe61`.
CDC then read back the exact committed tree and clean status.

## Findings, failed attempts and preservation

Candidate1 was **not accepted** despite its core matrix and focused tests
passing. Its preserved tree is `79931c89e57ab6e7ca3c26957963788f04383d55`,
binary patch SHA-256
`75bbeb850a486a776625ea0d6263169f31771f38c7104db4d6c9fbef5e5ad93e`.
CDC's `remaining-roles.{lykn,mjs}` / `frozen-remaining-roles.log` reproduce
eight admissions from two inputs on four channels:

```lykn
(import "./missing.js" #a(Name))
(import "./missing.js" Default #o(Name))
```

Those emitted named imports containing synthetic `array` / `object`, rather
than rejecting the required group. Lead independently retained exact emitted
ESM and ten failures across five routes in `frozen/prefix.log`. The original
guard existed in a native lax classifier branch but strict import passthrough
bypassed it. Correction02 fixes the actual source and early module boundaries;
the final independent import matrix and lead85/85 replay resolve the finding.
The two new files and changed source/embedded paths are part of the60-file
final tree, much of which is mechanical Rust list-field adaptation.

Baseline before/after examples are preserved, not rewritten as new grammar:

- `:constructors #a(Ready)` / `#o(Ready)` introduced synthetic constructors;
  quote-family prefixes also introduced `quote`/`quasiquote`/`unquote` names.
  Final inputs reject at the grouping role. Explicit lists using these names
  still construct the named values.
- Literal `cond`/`match` arms and a literal `let` binding group accidentally
  executed as42 on baseline. Final inputs reject, while the ordinary explicit
  `(array 42)` / `(object 42)` role partners and fresh spliced groups execute.
- `#o(#a(42))` silently created an `array` property. Final source rejects the
  property container; ordinary `(array #a(1 2))` keeps its real array value.
- Native accepted `#a #o()` as the outer required grouping; final reader rejects
  it. Properly parenthesised nested literal values remain valid.

Initial CC adaptation/build/test logs and exploratory failures remain under
`target/a22-s02b-cc`, including `adapt-*`, `build-*`, `reader-intent-js-*`,
workspace/reader runs and correction02's JS1–6 attempts. Initial misses included
check-only nested roles, native scoped-let origin loss, inline export bodies and
object property containers; all were repaired and replayed before final freeze.
Correction02 attempts exposed a test import setup issue, the baseline string
template defect and an incorrectly grouped computed-property fixture. Neither
tests nor diagnostics were weakened to accept reader containers.

CDC preserved its own failed attempts too: an initially incomplete archive
import map lacked the existing `astring` mapping; exploratory macro fixtures
used unsupported `first`/`nth` aliases instead of `$first`/`$nth`; the first
class runtime fixture lacked a return; initial object-key witnesses reached
pre-existing native defects described below. The first full import replay
over-required authored spans on macro-returned syntax; only that scratch
assertion was narrowed, with all grouping diagnostics still mandatory. Final
logs above are distinct from those exploratory attempts.

Three adjacent baseline limitations were deliberately kept separate:

1. Native `#o((cond #a(1 2)))` already fails with a cond diagnostic while Public
   accepts; native `#o((let #a(1)))` already emits an unresolved array call.
   Minimized inputs/logs are in CDC scratch. Valid object keys named `array`,
   `match` and `type` with actual array values pass the final witness.
2. A compiled macro with a literal scalar string in its import template fails
   on exact S02 Public with `unexpected node type 'undefined'`. Supplying that
   path as a macro argument works. `import-splice-baseline*.log` retains both
   results. No scalar-string repair was retained in S02b; final fresh-list tests
   use the supported supplied-path form.
3. Standalone quoted import previously emits invalid JavaScript, such as
   `quote(import {array, Name} from "./provider.js";);`. The new writer rejects
   that invalid grouping. Quoted payload preservation is proved through
   expansion and a supported macro-data control, not by adding quotation
   runtime semantics or demanding preservation of invalid emitted JavaScript.

Lead separately reports the release-profile build,140/140 role observations,
85/85 supplemental observations and pinned historical DD-37 gzip size117923
bytes against the122880-byte cap. Those are lead execution, not CDC reruns.
S03 has now been authorised against this accepted commit; no S04 teaching or
Book acceptance is claimed here.

Subsequent S03 intake found one additional direct Rust list constructor in the
runnable `codegen/mod.rs` API doctest. It needs `origin: None`; workspace
`check --all-targets --all-features` does not compile doctests. The failing
S03 full-Rust log is preserved and that fixture is assigned to S03's tooling
refresh. This is an explicit limit of S02b's executed gate, not a claim that
all Rust documentation examples were already compiled here.

S03's subsequent full Rust run also exposed four existing true-non-list
diagnostic assertions preempted by broad S02b syntax-list guards. CDC expanded
the same-mechanism review to nine native classifier guards, including adjacent
generator/cond and if-let/when-let span handling. Lead authorised
[S03 correction01](../slice03-tooling-and-consumers/cc-prompt-iteration01.md)
to narrow them to actual origin-bearing lists while preserving the original
assertions. This later discovery and its repair belong to S03's evidence; the
S02b executed checks above did not establish ordinary non-list diagnostic parity.

S03's first fresh configured Deno suite found that `reader-intent.test.js`
mixed direct source imports with browser wrappers resolving `lang/` to built
packages. That creates separate macro registries and module-product ownership
maps. The source override used in the focused S02b run unified those instances
and did not expose this harness mismatch. S03 aligns those test imports with
the repository's configured built entrypoints and replays the normal full
suite. The source-level behavior probes above remain their original observations;
they are not relabelled as fresh-package full-suite evidence.
