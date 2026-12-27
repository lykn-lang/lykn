# Reader intent · S02b design boundary

CDC source review at clean `2400fa8b` in the assigned constructor worktree,
2026-12-26. Lead approved the container-owned refinement before implementation.
The initial synthetic-head carrier suggestion was rejected during design:
returning that head and using it in a freshly constructed list must not make
the new container a reader literal. No implementation preceded this decision.

## Representation and preservation contract

Both readers retain their existing list type and ordered values, including
the current synthetic `array` / `object` head, but add a container-owned
origin distinction for reader-created `#a` / `#o` and quote, quasiquote,
unquote and unquote-splicing prefix containers. Ordinary lists have no
literal origin. Native `SExpr::List` needs an explicit optional field and
constructors/accessors; JS needs the corresponding list-owned fact and shared
helpers. Do not attach the meaning to an atom name or source coordinates.
No new public node kind is required. Literal origin is compiler syntax
information, never an emitted property on user arrays or objects.

Keep structural list access separate from a reusable syntax-list predicate
or accessor. Value walkers still need the list's values; a position requiring
syntax grouping must additionally reject a reader literal. Do not globally
change `as_list` or equate the name `array` with literal origin.

| Operation | Required origin behavior |
| --- | --- |
| Read `#a(...)` / `#o(...)` | Mark the resulting list container, including empties; retain actual source span natively. |
| Read quote / quasiquote / unquote / unquote-splicing prefix | Mark the generated prefix list container. Ordinary explicit `(quote value)` etc. remain ordinary syntax lists; preserve established quotation/macro semantics in expression roles. |
| Read ordinary `(array Case)` / `(object Case)` | Unmarked syntax list; all existing valid uses and names remain legal. |
| Clone/rebuild the same syntax occurrence during resolution/expansion | Preserve that container's origin and recursively preserve child origins. |
| Macro identity/unquote returning the original literal container | Preserve its origin, including across native JSON transport. |
| Extract one element | Preserve only that element's own syntax facts; never inherit its parent's origin. |
| Construct a fresh syntax list with `$array`, `$rest`, `$concat` or equivalent | No inherited origin, even when a reused element is the old synthetic head. A fresh parent retains any child's own literal origin. |
| Compile a quasiquote template containing a reader literal | Construct a literal-origin container for that template node; ordinary template lists remain syntax lists. Unquote/splice preserve their established semantics. |
| Native protocol / reconstruction | Explicitly transport origin on list records; old plain list records remain ordinary generated syntax. Do not serialize origin as an atom fact. |
| Syntax printer used to reconstruct source | Retain a distinction that survives reparsing; check diagnostics/serializer and macro formatting as well as the formatter. |
| Runtime emission and value equality | Keep existing user value behavior and equality. Origin is not runtime data. Do not alter generic equality merely to reject syntax; inspect actual syntax-comparison use before adding a separate intent-aware comparison if needed. |

Adding a native public enum-variant field and a JS reader-node fact has API
consequences even though type/values remain stable. Inventory direct native
constructors/patterns and test fixtures, retain original ordering/spans and
review serialization/equality deliberately. This is a general reader-origin
repair, not an accidental claim that public AST consumers are byte-identical.

## Role matrix

| Role | Intended treatment and paired check |
| --- | --- |
| ADT parametric head, constructor-clause list and fielded alternative group | Require syntax lists. Reject `:constructors #a(Case)` / `#o(...)`, nested literal alternatives and empty literal variants. Accept ordinary `(array Case)` / `(object Case)` constructor sequences and other legal names; do not reserve these words. |
| Reader dispatch's own required grouping | Require ordinary parenthesised syntax grouping after `#a` / `#o`. Native currently accepts `#a #o()` while Public rejects it; align without source-coordinate heuristics. Nested data remains valid inside the proper outer parentheses. |
| Type application / exact-function type input grouping | Require syntax lists at grouping positions; preserve type-first fields and all current type checks. Test literal substitution versus the legitimate ordinary grouping. |
| Function/lambda/generator outer formal list and multi-clause grouping | Require syntax lists. This is distinct from a legitimate array/object destructuring parameter *inside* that list. |
| Class member containers and method outer formals | Require syntax grouping. Baseline `(class Sample () #a(() (return 42)))` silently creates method `array`; reject the literal member, preserve explicit `(array () (return 42))`, actual array-valued field expressions and supported inner destructuring. Lead confirmed this role during initial implementation review. |
| Binding-group list and group-pair structure | Require syntax grouping; preserve an actual array/object destructuring binding pattern where the existing grammar supports it. |
| `cond` / `match` arm containers | Require syntax lists for each arm. Lead baseline witnesses accidentally execute literal arms in all four routes: `(bind array true) (console:log (cond #a(42) (:else 0)))`, `(console:log (match 1 #o(42)))`. Pair with their explicit `(array 42)` / `(object 42)` syntax arms and fresh spliced arm lists. |
| Macro definition formals, rest/default grouping and macro-produced executable syntax | Require syntax grouping where the macro grammar requires a list. Check direct, quasiquoted, unquoted and identity-returned literal containers, plus fresh list construction using extracted elements. |
| Import/export specifier/alias/reference grouping | Require syntax grouping where specified; an explicit `(type Owner)` reference is not a declaration. Preserve ordinary source module composition and generated private declaration lists. |
| Inline export declaration payload | Visit its executable function/class/bind payload through existing export roles; do not skip all `export` children merely to protect reference/specifier data. Nested grouping validation must reach check-only compilation too. |
| Object property pair/group container | Require syntax grouping for the property record itself, including inside `#o`. Reject `#o(#a(42))` creating a synthetic `array` key. Preserve ordinary `(array 42)` property groups, dynamic/spread roles and actual literal values. Keys are data; visit only selected value/computed-expression positions. |
| Runtime array/object expression, nested data, quoted syntax | Preserve current values and quotation behavior. No traversal may reinterpret quoted data as an executable declaration. Standalone quote has only the previously demonstrated behavior; do not add runtime quotation semantics. |
| Array/object patterns and destructured parameters | Deliberately accept literal shorthand only in already supported pattern grammars. Use existing positive fixtures as the authority; do not add unsupported match patterns under this repair. |
| Compiler-generated plain lists | Remain ordinary syntax unless deliberately preserving an existing literal container. Fresh generated type/import forms must continue working. |

Read-only inventory located native readers in `reader/parser.rs:178–208`,
native protocol in `expander/env.rs:328–411`, JS reader in
`packages/lang/reader.js:277–287`, and many reconstruction points in
`expander-core.js` (including occurrence clones and compiled quasiquote).
Native classifiers, binding walkers and JS `surface-helpers.js`, `binding.js`,
`classifier.js`, `type-constructors.js` are structural consumers. The inventory
found 864 native `SExpr::List` matches/constructors; this measures review scope,
not 864 behavior changes. Keep mechanical adaptation separate from guards.

## Proof and risks

Prove baseline failures before repair, then paired rejection/preservation
across native checked/stripped, Public, browser ordinary and browser module
profiles. Add native origin/JSON roundtrip and JS reader tests, macros covering
container retention versus reconstruction, focused grammar suites, real
value/pattern/quote/format checks, fresh module composition and the pinned
browser budget. Lead independently covers DD-37, release and formatting.

Principal risks are losing origin in a rebuild/transport, copying it to the
wrong newly composed container, rejecting intentional destructuring, changing
actual value equality, changing printers into an origin-erasing roundtrip,
or checking only ADTs while leaving unrelated structural consumers exposed.
No reader keyword/name bans, textual grammar heuristics, broad S03 refresh,
legacy grammar or new runtime dependency are authorised. CC must surface any
unresolved role boundary rather than silently broadening or shrinking it.

Lead also confirmed `(console:log (let #a(42) array))` accidentally executes
as 42 before repair; include the outer binding-group check and the legitimate
ordinary `(let (array 42) array)` partner. Original baseline inputs are under
`target/a22-s02b-lead/data/roles/inputs` in the source worktree.

Lead's additional prefix witness `(type Signal :constructors 'Ready)`
introduces the synthetic names `quote` and `Ready` before repair; native
accepts quasiquote, unquote and unquote-splicing variants too. These belong
to the same reader-origin class and must reject at structural grouping sites.
Evidence is under `target/a22-s02b-lead/prefix`. This scope refinement does
not ban explicit lists headed by those names, change actual quotation, or
authorise a general macro redesign.

Expression-valued roles, including ordinary threading steps, are not blanket
syntax-grouping sites. Preserve them unless their existing grammar independently
establishes a grouping requirement. Guard effective selected keyword clauses;
the established last-group-wins rule can intentionally discard an earlier
malformed `:args` payload. Do not add a duplicate global scanner that changes
that policy or unrelated diagnostic precedence. Native `check` must receive
the same origin-specific role validation before emission as compile, including
nested value operands whose classification was formerly deferred to writers.
