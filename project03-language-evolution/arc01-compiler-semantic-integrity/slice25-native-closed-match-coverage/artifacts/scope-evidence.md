# S25 planning evidence — native positions and subject proof

2026-12-14. This is a planning receipt, not an implementation verification or
slice close. Exact source `d5dba507541ceca8a9615d9040c53ef8338bbe6b`; Book
`6461a26dfd4dca82125de40a8637c9a8397e626d`. Source home and branch are the
dedicated promotion worktree named in the slice plan. Actual debug CLI SHA-256:
`7df01d2ad09873ab5e1ea55fcaa92fbed904357301970925417878af626bc51f`.
Version reports `lykn 0.6.0`; actual Deno2.9.6 is
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`.

## Contributor and method boundaries

Operator-selected Sol6.1 High CDC owns scope/design and local planning commit.
The existing Luna6 High Rust-principal CC was explicitly resumed with a
read-only assignment: inspect current guidance/source, inventory native routes
and subject/owner facts, replay a bounded named matrix with real tools, and
return source anchors and actual results. No compiler/Book mutation, new
implementation prompt, build/dist experiment or canonical planning write was
assigned to CC. Root separately investigates closure/representation and Book
selection. CDC integrates the lookup, reproduces key observations and retains
design responsibility; CC advice is not independent implementation acceptance.

CC reports source and Book clean at start/end, no command/setup failure and no
build/dist runs. Its absolute cache roots were source `target/s24-cache/deno`
and `target/s24-cache/xdg`; the Deno binary above was on PATH. CDC separately
used the retained actual caches at `/private/tmp/lykn-s24-cdc/target/{deno,xdg}`,
with explicit pinned Deno PATH for macros. No mock, alternate compiler, research
helper or Python execution. Only actual CLI invocations and native filesystem
copies preserved the inputs; generated outputs stay under ignored target roots.

## Source and route inventory

All paths below resolve in the exact source pin above, not the planning tree.
CC inspected these and CDC read the key dispatch/owner/emission/route portions.

| Source anchor | Observed role and scope implication |
| --- | --- |
| `crates/lykn-lang/src/analysis/mod.rs:178–220` | Collects direct type declarations, then calls `form.check` once for each root form. |
| `analysis/mod.rs:267–307` in that crate | Only root `SurfaceForm::Match` dispatches semantic match checking. Bind/let checks concern annotated literal types; body traversal for references is distinct. |
| `analysis/match_check.rs:33–50,67–117` | Subject is destructured as `_target`; patterns infer owner and feed coverage. S23/S24 separately constrain guaranteed usefulness prefixes. New subject proof must not be inferred from this matrix. |
| `analysis/local_types.rs:24–51,127–149`; `type_registry.rs:35–47,141–160` | Unit-local owner/case identities and declared family lookup exist. They describe declarations/cases, not arbitrary value membership. |
| `analysis/lexical_owners.rs:84–99,111–159`; `analysis/mod.rs:85–122` | Captured typed field/function/module-binding annotation owners exist; they are not a subject provenance record or retained membership check. |
| `classifier/mod.rs:22–45`; `classifier/forms.rs:669–701,2415–2440` | Root classification and match construction; recursive no-else-if validation is a separate expression-position consumer, not exhaustiveness. Reuse its recognized-form/binding rules, not its result as evidence of coverage. |
| `crates/lykn-cli/src/compile.rs:120–145,208–237` | Read, expand, resolve heads, validate, classify, analyze before normal or stripped emission. Same prepared unit feeds both modes. |
| `crates/lykn-cli/src/dist.rs:1451–1545` | File compilation computes `needs_compile`, yet reads/expands/resolves/classifies/analyzes every owned source before emission skip. Warm output cannot be allowed to bypass new analysis. |
| `crates/lykn-cli/src/main.rs:834,854` | User run uses workspace build or native compile-file-with-resolver. Scope a small accepted/early-diagnostic pair. |
| `crates/lykn-lang/src/emitter/forms.rs:3806–3860` | Fielded constructors create mutable tagged objects; zero-field cases are shared mutable const objects. Field properties follow `tag` and can overwrite it. |
| `packages/lang/mod.js`, `packages/lang/surface.js` | Actual public source homes, replacing the stale Book `packages/lykn/surface.js` citation. This lookup is not public analysis/parity acceptance. |

Native semantic coverage has no existing subject membership layer to reuse
unchanged. This supports a private proof layer before traversal enforcement;
it does not establish a need for nominal activation for the narrow fresh case.
It also does not justify trusting current type annotations, stripped assertions,
name strings or tag-shaped objects. Actual source differences, not historical
TypeRegistry descriptions, govern future author readiness.

Legacy [Slice18](../../../slice18-match-validation-and-walker/slice-plan.md)
and [Slice19](../../../slice19-match-subject-and-walker/slice-plan.md) are
precedent only. CC identified Slice18's actual-head-only `walk_match_args`
dispatch and emitter consumption rules (71–92), and Slice19's body-context/
BindingRole mismatch (151–189). Their old gates/failed attempts are not newly
reopened or acceptance for S25. A new visitor must preserve quote/pattern/
annotation boundaries, real binding shadows and statement/value legality.

## Bounded native matrix — CC observations

All ten exact inputs below are preserved in `fixtures/`. For each CC invoked
ordinary native `check`, `compile INPUT -o OUTPUT`, and
`compile --strip-assertions INPUT -o OUTPUT`:30 actual command outcomes.
The first nine are the target-only Shape matrix; the tenth is a real inline
macro. Exits are ordered check/default compile/stripped compile.

| Input | Exits | Current observation |
| --- | --- | --- |
| `shape-top-complete.lykn` | 0/0/0 | Both Shape arms, direct fresh Filled target. |
| `shape-top-partial.lykn` | 1/1/1 | Exact2:1 `non-exhaustive match: missing 'Empty'`; original wildcard/variant suggestion. |
| `shape-bind-complete.lykn` | 0/0/0 | Complete same family under bind. |
| `shape-bind-partial.lykn` | 0/0/0 | Missing Empty under bind is currently accepted. |
| `shape-fn-complete.lykn` | 0/0/0 | Complete match in function body accepted. |
| `shape-nested-if.lykn` | 0/0/0 | Complete match under if accepted. |
| `shape-wrong-owner.lykn` | 0/0/0 | Stoplight arms over fresh Shape target currently accepted. |
| `shape-param-shadow.lykn` | 0/0/0 | Parameter shadows producer spelling; unproved membership. |
| `shape-tag-collision.lykn` | 0/0/0 | Payload overwrites runtime tag; not proof. |
| `shape-macro-partial.lykn` | 1/1/1 | Inline macro expands to root partial; exact0:0 missing Empty, same suggestion. |

The macro is actual Lykn `macro only-filled` with quasiquote/unquote, not an
authored replacement expander. Macro span0:0 is the observed baseline; S25
must not promise a source-location repair under coverage scope. CDC separately
replayed top-partial, bind-partial and macro-partial from the durable copied
inputs on all three commands:9 outcomes agree (6 expected rejections and3
acceptances). Normal/stripped bind warnings include unused Shape/score; their
relative order differed, so no new warning-order guarantee is inferred.

These runs demonstrate root-versus-bind discrimination and expansion ordering.
Complete function/if acceptance is not a negative coverage proof. Partial
function/if, loops, returns, calls and other regions were not dynamically
replayed in this bounded pass; their absent recursive semantic dispatch is
source evidence. Future acceptance freezes a single paired canonical native
region suite before enforcement, rather than claiming a completed census now.

## Subject/representation discrimination — root, CC and CDC

Root authored the six inputs below under
`/private/tmp/lykn-s25-root-scope/target/`; all exact sources are now preserved
in `fixtures/`. CC replayed all six through ordinary check/default compile/
stripped compile and actual native run with `--no-prompt --cached-only`.
All18 static commands exit0. Runtime outcomes below are not six successes.
CDC independently compiled all six with exact pinned debug CLI and ran their
actual emitted modules with real Deno using `run --no-config --no-remote
--cached-only --no-npm --deny-net --no-prompt`; outputs agree. CDC additionally
replayed ordinary check on tag-field and wrong-owner, both0.

| Input | Actual runtime | Scope conclusion |
| --- | --- | --- |
| `direct-partial.lykn` | 0, `7` | Nested fresh Filled-only match currently accepts; future full Shape domain must require Empty. |
| `shadowed-constructor.lykn` | 0, `7` | Parameter Filled calls injected foreign tag factory; names do not certify producer identity. |
| `escaped-alias.lykn` | 1, unmatched error | Const aliases preserve a reference whose tag was mutated; const alone is not membership. |
| `zero-field-singleton.lykn` | 1, unmatched error | Bare Empty singleton was mutated before matching; shared zero-field reference is not fresh proof. |
| `wrong-owner-arms.lykn` | 1, unmatched error | Red/Green cover Stoplight, not the fresh Shape subject; pattern-derived completeness is insufficient even at root. |
| `tag-field.lykn` | 1, unmatched error | Fresh call returns `{ tag: "Filled", tag: tag }`; verified discriminant correspondence is required. |

CDC generated output stays in `/private/tmp/lykn-s25-cdc/target/`. It read the
full actual tag-field module and saw the duplicate return property. The current
accepted-source warnings (including shadow and unused names) are retained;
`check` printing ok does not assert warnings were absent. Root separately
observed the same discrimination and selected the Book corrections.

The tag collision is not a new representation policy question. Approved Arc04
S01 already reserves tag and defines future non-writable discriminants/frozen
singletons. [Backlog reproduction](../../../../backlog/discoveries.md#d-2612-adtt--payload-tag-overwrites-the-current-adt-discriminant)
records the current release witness for that owner without assigning a remedy.
S25 must exclude tag-colliding declarations from new proof, preserve unproved
legacy behavior and retain this later acceptance case.

Root's final focused guard-mutation control is also preserved as
`fixtures/guard-mutates-subject.lykn`: a fresh Filled is bound as whole in a
guard, `Reflect:set` changes its tag and the guard returns false, then both
Filled/Empty arms fail. Root check/compile0 and runtime1 were independently
reproduced by CDC for compile0/runtime1 on the exact CLI above; its emitted
unmatched throw is at36:11 in CDC output. This is a seventh focused root
discrimination input, not part of CC's earlier six-input counts. Gate A must
decline proof if an effect-opaque whole-subject guard invalidates its fact
between arm attempts. This adds no effect-system or runtime repair scope.

## Migration lead and unrun gates

CDC's direct `rg -l '\(match[[:space:]]' test/surface examples/surface lib docs/guides`
found14 candidate files at this pin: lib/htmx/runtime.lykn;
test/surface/{match_test,type_test}.lykn;
examples/surface/{fizzbuzz,data-types,geometry-and-units,recursive-functions,
guessing-game,showcase}.lykn; and docs/guides/{00-lykn-surface-forms,
01-core-idioms,02-api-design,03-error-handling,05-type-discipline}.md.
This is a textual lead only, not14 affected sources or a parsed/macro census.
No caller migration is authored/approved here; active htmx ownership is retained.

Build/dist, warm artifact reuse, complete native region suite, corpus migration,
canonical Make and candidate Book gates are unrun in this planning pass. Root's
earlier promoted S24 receipt records actual release/Book CI and is a baseline,
not a test of S25. The plan names those future gates and keeps every NC row open.

## Design disposition and limits

One S25 delivery with two ordered gates keeps the Book guarantee paired with
its compiler enforcement. No S26 is reserved. Gate A must freeze the exact
scope-aware proof grammar and invalidation envelope, plus executable-region and
migration inventories; Gate B consumes it for native diagnostics and the six
Book files. The safe minimum is a verified fresh fielded local producer with
non-colliding discriminant representation, checked under the full owner family.
Broad aliases, mutable/foreign/boundary values, zero-field subject proof, nested
field domains, open fallback enforcement, public/JS/browser/staged parity,
nominal activation, ABI and libraries remain deferred to their existing owners.
Final scoped decision freezes fresh verified fielded targets only, all aliases
deferred, with no guards or literal-Boolean guard expressions. All guarded arms
remain partial, even literal true; no folding. Other guards decline the enclosing
match's new certification, while independently proved nested matches inside
those guards are still visited. Broader effect/provenance rules need a reviewed
amendment rather than implementer discretion.
No nominal dependency is shown for this narrow case; if Gate A needs a shared
identity or representation change, stop for a concrete dependency decision.

No implementation readiness, acceptance, model-performance comparison or
contributor self-report independence is inferred from this scope receipt.
No mutation prompt, implementation branch opening, integration or publication
occurred. The canonical planning commit will preserve only the named S25 and
parent/backlog scope paths, leaving Project09's modified receipt untouched.
