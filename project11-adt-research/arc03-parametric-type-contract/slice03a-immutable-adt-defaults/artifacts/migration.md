# Migration search: writes into case payloads

**Integration note.** This is the initial CC search. The follow-up
[route evidence](controls.md) and [independent replay](independent/replay.md)
resolve the missing-Deno observation below. The pinned executable was
available through the integrated toolchain. Only qualified singletons
were frozen in the preflight. The legacy cases are a separate population.
The [expanded census](#expanded-census) adds Chapter 14 and the tests
that require deliberate migration.

## Scope and method

Pinned the maintained release tree to `c2fdff160fb5e300373de03630dc3b5181bb5b9a` and Book to `21528e63e786b6623a0cfc9b342924dfd4b0c1a9`. The release-wide tracked-source search used `git grep` for Lykn member writes (`set! owner:field`, `multi-set!` member targets), then inspected ADT-focused test files and the Book hits. This identifies explicit Lykn writes, not arbitrary JavaScript writes, dynamic keys, aliases hidden behind helper calls, generated code, or writes in dependencies. No count is offered as a count of all runtime mutations.

## Results: distinct uses

| Path at pinned source | Finding | Migration classification |
| --- | --- | --- |
| `test/forms/public-adt-exports.test.js` | The public export test asserts `accepted.count` has a writable descriptor, performs `accepted.count = 9`, and asserts the new value. | Intentional ABI test. A freeze-by-default change must replace or version this expected contract and explicitly decide whether that test remains a legacy-mode control. |
| `test/forms/public-adt-subject-evidence.test.js` | `familyAndEffectsSource` aliases a qualified ADT value, writes through `alias:value`, and expects the original `chosen` to observe `"after"`. | Intentional alias/mutation control for proof invalidation. Preserve as an explicit mutable control if immutable mode is added; it cannot silently remain the default expectation. |
| `test/forms/qualified-adt-guards.test.js` | `boundarySource` writes `7` into a `:string` ADT field and checks typed-boundary rejection; `namedShallowSource` changes a nested child, then replaces the parent's payload with another ADT. | Intentional invalid-payload, alias, and shallow-boundary controls. Freezing the outer case would block the direct write and weaken this test; a separate mutable/foreign-object control is required. |
| `src/part2/chapter10/7-exhaustiveness.md` | Book example mutates escaped `Reading:Value` payload from a number to a string, validates the observed field, then constructs a fresh value. | Reader-facing migration, explicitly teaches the current foreign-write recovery boundary. With immutable generated cases this exact mutation would throw in strict JS (or fail to take effect in a non-strict caller); rewrite around a mutable foreign object or another supported boundary, and retain reconstruction lesson. |
| `src/part2/chapter10/8d-callable-relationships.md` | Captured alias mutation changes `reading:value` while a numeric callback runs. | Reader-facing deliberate counterexample: a function type does not express purity. A frozen case removes this example's effect. Keep an explicit `cell`/mutable object or foreign write witness, and update the explanation so it does not imply generated ADT fields are writable. |
| `test/forms/qualified-adt-pattern.test.js` | Field getters, effect traces and field observation are used to preserve evaluation order and one-read behavior. | Intentional behavior controls, not ordinary writes. Freeze must retain accessor/getter semantics or explicitly specify how it treats user-modified descriptors. |

The broad expression search also finds many writes to DOM, XHR, htmx event detail/configuration, ordinary objects, class instances, cells, and test harness state (for example `lib/htmx/runtime.lykn`, `examples/surface/browser-app.lykn`, `test/forms/grouped-mutation.test.js`). Those are not evidence of consumers mutating ADT cases. Conversely, the search does not prove there are no consumers: `Object:assign`, `Reflect:set`, computed member names, JS package callers, and writes through unrecognized aliases need their own search or consumer census.

## ABI and implementation evidence

At this pin, the public export fixture establishes concrete current behavior for both `lykn` and the browser compiler: ADT namespaces expose cases; exported case functions and owner tokens have identity; zero-field case values are frozen; a fielded constructed value carries `Symbol.for("lykn.adt.owner.v1")`; `tag` is non-writable; field `count` is writable. Equal case shapes from distinct owners receive distinct owner tokens. This is observable JavaScript ABI, not merely a checker convention.

The qualified boundary test also proves current checker/runtime distinctions: after a source-level write corrupts a field, a later typed boundary rejects it; nested child mutation is possible through an alias; replacing a parent's payload is possible, and the later boundary can reject a foreign child. Qualified ADT coverage keeps owner/tag evidence across payload writes, while type-specific payload validity must be checked again. Arc10 S02's close report says complete immutable local aliases preserve family evidence; checked or stripped payload writes establish no type argument. The accepted S03 rules likewise keep owner, case, static instance, and currently valid field evidence separate and reject treating a callback type as a purity claim.

The direct paired runtime comparison requested by the plan has not been completed. I prepared a Lykn probe that constructs equal current and explicitly frozen `Reading:Value 23` instances, checks descriptors, and writes both; the pinned release wrapper could not run it because this environment has no Deno executable (`failed to run deno: No such file or directory`). Existing tests give real current-instance behavior and descriptor evidence. JavaScript `Object.freeze` semantics imply a same-value, same-identity shallow-frozen object rejects/ignores later own-field writes depending on caller strictness, while nested referenced objects remain mutable; the exact generated case comparison is therefore deferred for independent reproduction once the pinned runtime's required Deno substrate is available. No performance inference is made.

## Concrete migration breakpoints

1. Existing clients may assign an ADT field directly or through an alias, `Object.assign`, a setter, or a foreign JS library. With frozen instances, assignment semantics differ by strictness: ES modules and strict functions throw on ordinary assignment to a non-writable property; sloppy JS assignment can be ignored. Either result changes behavior. Build and runtime mode must be explicit in the compatibility matrix.
2. In-place update recipes (`(set! case:field value)`, `multi-set!`, `Object:assign`) stop working. A constructor-based update creates a new identity. Code comparing cases with `===`, retaining keys in `Map`/`WeakMap`, or relying on an alias observing changes will break even if the fields have equal values.
3. Shallow freezing protects only the outer case record. A field that contains an array, object, `Map`, `Date`, typed array, class instance, or foreign mutable value stays mutable, often through aliases held before or after construction. A static claim of deep immutability would be false without ownership/copying rules.
4. Freezing at construction affects every producer of that case, including JS callers of exported constructor functions, internal macros, qualified and legacy constructor spellings, package consumers, and values returned from functions. A source-level opt-in cannot change already-installed consumers unless producers expose a real mode/version boundary.
5. Existing malformed-but-branded values can be mutated into malformed states. Shallow freezing would prevent ordinary own-field replacement after creation, but does not establish field type validation, validate foreign objects, prevent nested mutation, or preserve invariants after stripping. Existing boundary guards remain necessary.
6. Freezing can itself fail or be surprising for exotic host objects and proxies; `Object.freeze` is not a universal ownership transfer. Accessors may continue to run, and recursively freezing arbitrary graphs can execute proxy traps or traverse shared/foreign state.

## Rollout gates before enabling anything

- Decide whether this is a breaking ABI change, a major-version/default-mode change, or a new opt-in constructor/owner mode. The current ABI is directly asserted by tests and demonstrated in Book.
- Audit tracked Lykn and JS sources for direct and indirect writes, and search actual package/import consumers where available. Classify each hit as ADT, plain object, or host object. Preserve explicit mutable controls instead of deleting the counterexamples that justify checker invalidation.
- Add real tests for strict and sloppy JS writes, qualified and legacy constructors, zero-field cases, exported case functions, identity and descriptors, checked/stripped paths, both compiler implementations, public package re-exports, and reconstructing an updated value. Test aliased/nested references and foreign objects separately.
- Decide the source-compatible update API. Candidate shape: extract fields then call the same constructor (for example `Reading:Value`), returning a new identity. Do not imply a generated record updater exists until one is specified and shipped.
- Update the public ABI notes, declarations, Book and guides together. Keep a compatibility lane if old writable values remain supported; ensure mixed producers/consumers state whether the policy is attached to the value, constructor, module, or compiler version.
- CDC should reproduce the paired current/frozen behavior from actual generated values. Performance remains unclaimed until measured on the real implementation and representative workloads.

## Expanded census

Reproduced with direct Git inspection of the two tracked revisions.
These are matching **lines**, including comments and strings.

```sh
git grep -nE '\((multi-set!|set!) +[^() ]+:' c2fdff16 -- '*.lykn'
git grep -nE '\((multi-set!|set!) +[^() ]+:' 21528e6 -- 'src/*.md'
```

The first command runs in lang. The 41 matching lines cover browser
examples, htmx code and browser fixtures, class members, mutation and
other test inputs. Inspection found no confirmed application case rewrite
in these lines. The second command runs in the Book. Among 25 matching
lines, three intentional ADT mutations need migration. Chapter 10
`7-exhaustiveness.md:136` and `8d-callable-relationships.md:156` are
joined by Chapter 14 `4-interop-spectrum.md:36`. The last calls
`overwrite` on a real Reading, so a frozen producer would throw before
its existing typed boundary experiment. Chapter 13's shipment is a plain
object. Keep it mutable. The new `8da-what-stays-put.md` also needs
realignment when the default changes. Its first experiment intentionally
writes to a field before explicitly freezing it.

The expression covers same-line direct first targets. It misses indirect
and subsequent targets, embedded languages, newlines, alternative setters,
reflection, generated code and downstream users. Separately inspect the
export descriptor assertion at `test/forms/public-adt-exports.test.js:58–60`,
the alias/guard controls above and the genuine instance accessor installed
in `test/forms/qualified-adt-pattern.test.js:140–141`. The latter would
fail during setup. Preserve observable getter and evaluation-order
coverage through an explicit foreign or legacy control. Before activation,
inventory all mutation forms, staged consumers and older producers.
