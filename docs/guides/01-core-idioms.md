# Core lykn Idioms

Essential lykn idioms for writing clean, idiomatic surface code. These
patterns leverage lykn's surface language — immutable bindings, required
type annotations, controlled mutation via cells, strict equality by
default, and short-circuit logical operators — to produce clean, safe
JavaScript without a mandatory Lykn runtime library; projects can opt into
source packages such as `@lykn/consl` where they are available.

Target environment: **Deno**, **ESM-only**, **`deno lint` + `deno fmt`** on compiled
output, lykn/surface syntax throughout.

## Console Output: Preserve Entries and Timing

When a project has the local `@lykn/consl` package available, import its
default binding once and use it for ordinary Lykn console operations. The
package is not published yet; see the [local package setup](../../lib/consl/README.md#local-package-resolution).

```lykn
(import "@lykn/consl" consl)
(bind record (obj :name "Ada"))
(bind count 3)

;; Same path, one result per call: keep the raw values and native inspection.
(consl:log-lines #a(record count))

;; One unary formatter runs for this value, logs one result, then advances.
(func user-line :args (:string name) :returns :string :body
  (template "User: " name))
(consl:log-lines-with user-line #a("Ada" "Grace"))

;; This remains one native console entry with three arguments.
(consl:log "request failed:" 404 (obj :code "NotFound"))
```

Use `log-lines` only for consecutive one-result calls on the same execution
path. It consumes the iterable one item at a time; with an array literal, the
array elements are evaluated before the helper call. Keep direct calls when an
element computation can have effects or throw before an earlier log would have
happened. `log-lines-with` is for one shared unary formatter; it formats and
logs the current input before advancing to the next.
Do not combine calls from alternative branches, separate callbacks, or loops
whose control boundary is part of the example. Keep a variadic native call as
one `consl:log` call; joining, stringifying, or spreading its arguments changes
native formatting and entry count.

Compiler/reader specimens and quoted historical Lykn remain unchanged when
their native `console` token is the subject. The browser development shim also
cannot run static package imports; imported browser examples use compiled ESM
and an import map instead.

---

## ID-01: `bind` by Default, `cell` When Mutation Is Needed

**Strength**: MUST (compiler-enforced)

**Summary**: Choose the scope that fits the values: use `bind` for an
immutable name in the surrounding scope and surface `let` for a sequential
immutable group local to one body. When a value must change, wrap it in
`cell` and mutate via `swap!` or `reset!`.

Use this three-way check when writing or refactoring bindings:

1. If one name is used by later forms in the surrounding scope, use a single
   `bind`.
2. If several related names are used by later initializers or sibling forms
   in that same scope, use one grouped `bind`.
3. If the names only feed one body result, use `let` and bind or return that
   result outside the local group.

Each initializer runs once from left to right. A later pair can use earlier
pairs. Avoid reading a `bind` name in its own initializer when it shadows
an outer name. The lexical declaration can raise a ReferenceError before
initialization. Typed entries are supported in grouped `bind` and `let`;
single `bind` also supports typed and destructured declarations.

The [selected-field example](00-lykn-surface-forms.md) shows how a
conflicting typed `bind` is rejected inside `do`. Use a distinct local
name for the checked value. Unknown values can require a runtime type check.

```lykn
(import "@lykn/consl" consl)
;; Good — immutable bindings
(bind max-retries 3)
(bind users #a())
(bind record (obj :email "a@example.test" :role "admin"))

;; Good — keep values local when they feed one result
(let (email record:email
      role (?? record:role "member")
      active? (?? record:active? true))
  (obj :email email :role role :active active?))

;; Good — controlled mutation via cell
(bind counter (cell 0))
(swap! counter (fn (:number n) (+ n 1)))
(consl:log (express counter))
```

This produces one native console entry containing `1`.

**Rationale**: Surface `bind` and `let` both introduce immutable names.
`bind` keeps the name in the surrounding scope; surface `let` keeps a
sequential group within its body. Their values may still refer to mutable
JavaScript objects, so use `cell` when the value itself must change. That
makes mutation explicit and auditable: every cell update uses `swap!` or
`reset!`, and reading a cell requires `express`. The explicit `kernel:let`
escape remains available for JavaScript declaration interop.

The account example groups two rates because a later sibling function reads
both in the surrounding scope. Keep the group at module scope and explain that
reason; independent module declarations need no routine comment:

```lykn
(import "@lykn/consl" consl)
(bind interest-basis-points 600
      basis-point-denominator 10000)
(func apply-interest
  :args (:number balance)
  :returns :number
  :body
  (Math:floor
    (/ (* balance (+ basis-point-denominator interest-basis-points))
      basis-point-denominator)))
(bind balance (apply-interest 10000))
(consl:log balance)  ;; => 10600
```

This is the pattern used by `examples/surface/account-transitions.lykn`.
In `examples/surface/fish-messages.lykn`, the three awaited results are also
grouped, but their initializers remain in order. Keep independent declarations
separate when effects cross between them: `message-channel.lykn` installs a
listener, sends, and awaits in an intentional sequence.

Use surface `let` when a related group belongs only to one expression body.
Each initializer runs before its own binding is introduced, so a
self-shadowing initializer still reads the outer value:

```lykn
(import "@lykn/consl" consl)
(bind x 41)
(consl:log (let (x (+ x 1) y (* x 2)) (+ x y)) x)
```

This call logs the local result `126` and the outer value `41` as one native
console entry.

`let` bindings are immutable and local to the body. Destructuring and typed
pairs work as they do for grouped `bind`; use `cell` when a value must change.

**See also**: ID-14, `04-values-references.md` ID-01

---

## ID-02: `=` Means Equality, Not Assignment

**Status**: ELIMINATED BY LANGUAGE DESIGN

**Summary**: In JavaScript, confusing `=` (assignment) with `===`
(equality) is a pervasive source of bugs.

lykn eliminates this entirely: `(= a b)` compiles to `a === b` (strict
equality). There is no rebinding operator in surface syntax. Use `cell`
with `reset!` or `swap!` for mutation; `bind` introduces a name but does
not mutate an existing one. Loose
equality (`==`) is only available via the `js:eq` escape hatch for the
`== null` idiom. See DD-22 and `00-lykn-surface-forms.md`.

---

## ID-03: Use `??` for Nullish Defaults

**Strength**: SHOULD

**Summary**: Use nullish coalescing `??` when providing default values.
Use `or` only for boolean logic.

```lykn
;; Good — ?? only triggers on null/undefined
(bind timeout (?? options:timeout 5000))
(bind title (?? options:title "Untitled"))
(bind verbose (?? options:verbose true))

;; Bad — or treats 0, "", false as falsy
(bind timeout (or options:timeout 5000))
```

**Rationale**: `or` compiles to `||`, which returns the right-hand side
for any falsy value (including `0`, `""`, `false`, `NaN`). `??` returns
the right-hand side only for `null` or `undefined`. When `0`, `""`, or
`false` are legitimate values, `or` silently discards them.

**See also**: ID-04, ID-22

---

## ID-04: Use `some->` for Safe Property Access

**Strength**: SHOULD

**Summary**: Use `some->` (nil-safe thread-first) to safely traverse
potentially nullish values. Combine with `??` for defaults.

```lykn
;; Good — nil-safe threading
(bind street (?? (some-> person :address :street) "(unknown)"))
(bind len (some-> arr :length))
```

```lykn
;; Bad — verbose guard chains in kernel syntax
(if (and person person:address)
  person:address:street
  null)
```

**Threading forms** (see `00-lykn-surface-forms.md`):

| Form | Inserts at | Null-safe |
|------|-----------|-----------|
| `->` | First arg | No |
| `->>` | Last arg | No |
| `some->` | First arg | Yes (`== null` check at each step) |
| `some->>` | Last arg | Yes |

**Do not overuse** — scattering `some->` throughout code can silently
swallow nulls. Prefer normalizing data shapes at ingestion boundaries.

**See also**: `00-lykn-surface-forms.md` Threading Macros

---

## ID-05: Use `template` for String Interpolation

**Strength**: SHOULD

**Summary**: Use the `template` form for any string that embeds
expressions. Use plain strings for static text.

```lykn
;; Good — template with interpolation
(bind msg (template "Hello, " name "! You have " count " items."))

;; Good — plain string for static text
(bind greeting "Hello, world")
```

```lykn
;; Bad — string concatenation via +
(bind msg (+ "Hello, " name "! You have " count " items."))
```

```lykn
(import "@lykn/consl" consl)
(bind name "world")
(bind count 3)
(bind msg (template "Hello, " name "! You have " count " items."))
(consl:log msg)
```

This produces one native console entry containing
`Hello, world! You have 3 items.`

**Rationale**: `template` compiles to JS template literals, which are
more readable and support any expression in interpolation positions.
Concatenation with `+` is error-prone (the `+` operator doubles as
numeric addition) and harder to scan visually.

**See also**: `00-lykn-surface-forms.md` Expressions

---

## ID-06: Destructure at the Point of Use

**Strength**: SHOULD

**Summary**: Extract needed properties using destructuring patterns in
`bind` or in function parameters.

```lykn
(import "@lykn/consl" consl)
;; Good — destructure in binding
(bind (object name email (default role "member")) user)

;; Good — destructure array
(bind (array first (rest tail)) items)

;; Good — destructure in loop
(for-of (array index value) (arr:entries)
  (consl:log (template index ": " value)))
```

```lykn
;; Bad — manual extraction
(bind name user:name)
(bind email user:email)
(bind role (or user:role "member"))
```

**Destructuring patterns** (`00-lykn-surface-forms.md`):

| Pattern | lykn | JS |
|---------|------|-----|
| Object | `(object name age)` | `{name, age}` |
| Alias | `(object (alias data items))` | `{data: items}` |
| Default | `(object (default x 0))` | `{x = 0}` |
| Array | `(array first second)` | `[first, second]` |
| Rest | `(array first (rest tail))` | `[first, ...tail]` |
| Skip | `(array _ _ third)` | `[, , third]` |

**Rationale**: Destructuring is concise, self-documenting (names are
visible in the pattern), and enables default values. Defaults trigger
only on `undefined`, not `null`.

---

## ID-07: Use Named Exports, Avoid Default Exports

**Strength**: SHOULD

**Summary**: Prefer named exports. Reserve default exports only for
modules with a single, obvious purpose.

```lykn
;; Good — named exports
(exports format-date parse-date DATE-FORMAT)

(func format-date
  :args (:any d) :returns :string
  :body (d:toISOString))

(func parse-date
  :args (:string s) :returns :any
  :body (new Date s))

(bind DATE-FORMAT "YYYY-MM-DD")
```

```lykn
;; Bad — default export
(export default format-date)
;; Importers can name it anything — format-date, fmt, x...
```

**Rationale**: Named exports enforce a consistent name across the
codebase, enable tree-shaking, and support IDE autocomplete. Default
exports let importers choose arbitrary names, making search and
refactoring harder.

---

## ID-08: ESM Only — No CommonJS, No `require()`

**Strength**: MUST

**Summary**: Use ECMAScript modules exclusively. lykn compiles to ESM.

```lykn
;; Good — ESM imports
(import "./utils.js" (format-date))
(import "@std/path" (join))

(exports process-data)

(bind data (await (Deno:readTextFile (join "config" "app.json"))))
(func process-data :args (:any input) :returns :any :body input)
```

**Module characteristics**:
- Automatic strict mode
- Own scope (top-level declarations are not global)
- Singleton execution (code runs once, on first import)
- Static structure enables tree-shaking
- Live bindings (imports reflect current export values)

**Rationale**: ESM is the JavaScript standard. lykn only produces ESM
output. CommonJS is not supported.

---

## ID-09: `func` for Named Functions, `fn` for Callbacks

**Strength**: SHOULD

**Summary**: Use `func` for named, module-level functions with type
annotations and contracts. Use `fn` (or `lambda`) for inline callbacks.

```lykn
;; Good — func for named functions (typed, can have contracts)
(func parse-config
  :args (:string raw)
  :returns :object
  :body (JSON:parse raw))

;; Good — fn for inline callbacks (typed arrow)
(bind doubled (items:map (fn (:number x) (* x 2))))

;; Good — fn for event handlers
(button:addEventListener "click"
  (fn (:any e) (handle-click e)))
```

**Function forms** (`00-lykn-surface-forms.md`):

| Form | Use for | Output |
|------|---------|--------|
| `func` | Named functions with types/contracts | `function` declaration |
| `fn` | Typed anonymous functions | Arrow function |
| `lambda` | Alias for `fn` | Arrow function |
| `=>` (kernel) | Untyped anonymous functions | Arrow function |

```lykn
(import "@lykn/consl" consl)
(func double
  :args (:number x)
  :returns :number
  :body (* x 2))
(consl:log (double 21))

(bind items #a(1 2 3 4))
(bind doubled (items:map (fn (:number x) (* x 2))))
(consl:log doubled)
```

The function call produces one native entry containing `42`; after the
intervening array mapping, the second call logs `[ 2, 4, 6, 8 ]`.

**Rationale**: `func` provides runtime type checking, contracts
(`:pre`/`:post`), and multi-clause dispatch. `fn` is concise for
callbacks while still enforcing type annotations. Use `:any` as the
explicit opt-out when types are impractical.

**See also**: `06-functions-closures.md`

---

## ID-10: No `this` in Surface Code

**Status**: ELIMINATED BY LANGUAGE DESIGN

**Summary**: In JavaScript, `this` binding is one of the most common
sources of bugs — its value depends on how a function is called, not
where it is defined.

lykn eliminates this entirely: `this` does not exist in the surface
language vocabulary. State is managed through `cell` containers (for
local state) or through `func` parameters (for passed state). When
interacting with JS APIs that require `this` (e.g., class methods),
use the kernel `class` form where `this` is available. See
`00-lykn-surface-forms.md` Classes.

---

## ID-11: Document All Magic Values

**Strength**: MUST

**Summary**: Every literal number, string, or value that isn't
self-evident must be named via `bind`.

```lykn
;; Good — named constants with comments
;; Maximum retry attempts before circuit-breaker opens.
(bind MAX-RETRIES 3)

;; HTTP 429 Too Many Requests — back off and retry.
(bind TOO-MANY-REQUESTS 429)

(if (= response:status TOO-MANY-REQUESTS)
  (await (backoff attempt MAX-RETRIES)))
```

```lykn
;; Bad — unexplained magic numbers
(if (= response:status 429)
  (await (backoff attempt 3)))
```

**Rationale**: Magic values obscure intent, make code harder to search,
and resist refactoring. Named bindings are self-documenting, searchable,
and changeable in one place.

---

## ID-12: Naming — `lisp-case` for Values, `PascalCase` for Types

**Strength**: MUST

**Summary**: Use lisp-case for bindings and functions. The compiler
auto-converts to camelCase in the JS output. Use PascalCase for type and case
names and for `class` names; refer to a case through its owner, such as
`Option:Some`.

```lykn
;; Good
(bind max-retries 3)
(bind MAX-CONNECTIONS 100)
(func compute-total :args (:array items) :returns :number :body
  (items:reduce (fn (:number a :number b) (+ a b)) 0))
(type HttpClient :constructors ((Client :string base-url)))

;; Bad
(bind maxRetries 3)       ;; camelCase — let the compiler do this
(bind max_retries 3)      ;; snake_case — not lykn convention
(func ComputeTotal ...)   ;; PascalCase implies a type constructor
```

**Naming conventions**:

| Element | Convention | Example |
|---------|-----------|---------|
| Bindings, functions | lisp-case | `get-user-name`, `item-count` |
| Type and case names | PascalCase | `HttpClient`, `Some` (as `Option:Some`) |
| Module-level constants | UPPER-lisp-case | `MAX-RETRIES`, `API-BASE-URL` |
| Module filenames | kebab-case | `date-utils.lykn` (surface), `helpers.lyk` (kernel) |
| Predicates | `?` suffix | `even?`, `valid?`, `has-items?` |
| Mutation operations | `!` suffix | `swap!`, `reset!` |

**Rationale**: lykn automatically converts `lisp-case` to `camelCase`
in compiled output. Writing `camelCase` in lykn source produces
double-cased output. PascalCase is reserved for type/case declarations
and classes; using it for functions sends a false signal.

---

## ID-13: Avoid Weasel Words in Names

**Strength**: MUST

**Summary**: Use specific, descriptive names. Avoid generic terms that
add syllables without meaning.

```lykn
;; Good — specific names
(func validate-email :args (:string input) :returns :boolean :body
  (input:includes "@"))
(func build-user-query :args (:object filters) :returns :string :body
  (template "SELECT * FROM users WHERE " (serialize filters)))

;; Bad — weasel words
(func handle-data :args (:any data) :returns :any :body data)
(func process-info :args (:any info) :returns :any :body info)
```

**Words to avoid as primary identifiers**: `Manager`, `Service`,
`Handler`, `Helper`, `Utils`, `Data`, `Info`, `Process`, `Handle`,
`Do`, `Perform`, `Execute` (when used generically).

**Rationale**: Vague names force readers to inspect the implementation
to understand the code. Specific names enable scanning and reasoning
without reading function bodies.

---

## ID-14: `bind` IS Immutable — Use `cell` for Mutable State

**Strength**: MUST (compiler-enforced)

**Summary**: Unlike JS's `const` (which freezes the binding but not the
value), lykn's `bind` produces a truly immutable binding. For mutable
state, use `cell` explicitly.

Surface `let` also creates immutable bindings, scoped to its body. Its
initializers are sequential and run before introducing their own target.
The first parenthesized argument is always the binding list, including when
the first target is named `array` or `object`; an empty list still creates a
lexical body region. Bare `(let name value)` is retained only for raw `.lyk`
kernel declarations or the explicit `(kernel:let name value)` escape.
`kernel:let` remains the explicit mutable declaration escape.

```lykn
(import "@lykn/consl" consl)
;; bind is immutable — the binding cannot change
(bind config (obj :debug false))
;; config cannot be reassigned — there is no assignment operator

;; For mutable state, use cell
(bind counter (cell 0))
(swap! counter (fn (:number n) (+ n 1)))
(consl:log (express counter))

;; For object updates, use assoc (returns a new object)
(bind updated-config (assoc config :debug true))
```

**Three strategies for state**:

| Strategy | Form | When to use |
|----------|------|-------------|
| Immutable binding | `bind` | Default — most values |
| Immutable update | `assoc`/`dissoc`/`conj` | Updating objects/arrays |
| Controlled mutation | `cell` + `swap!`/`reset!` | Counters, accumulators, caches |

**Rationale**: In JS, `const config = { debug: false }` allows
`config.debug = true` — the value is still mutable. lykn's `bind`
compiles to `const`, but the surface language steers you toward
immutable updates (`assoc`) instead of property mutation. When you
genuinely need mutation, `cell` makes every mutation site auditable
with `!`-suffixed operators.

**See also**: ID-01, `04-values-references.md`

---

## ID-15: Prefer `Object:freeze` for Truly Constant Objects

**Strength**: CONSIDER

**Summary**: When you need a JS object whose properties cannot be
modified at runtime, use `Object:freeze`.

```lykn
;; Good — truly immutable configuration
(bind CONFIG (Object:freeze (obj
  :max-retries 3
  :timeout 5000
  :base-url "https://api.example.com")))
```

**Rationale**: `bind` prevents reassignment of the binding, but the
underlying JS object can still be mutated by code that receives it.
`Object:freeze` prevents property modification at the JS level. Note
it is shallow — nested objects are not frozen. For most lykn code,
prefer `assoc`/`dissoc` for updates rather than mutating objects
in place.

**See also**: ID-14

---

## ID-16: Prefer `Map`/`Set` over `obj` for Dynamic Collections

**Strength**: SHOULD

**Summary**: Use `Map` for key-value collections and `Set` for
unique-value collections when keys are dynamic or non-string.

```lykn
(import "@lykn/consl" consl)
;; Good — Map for dynamic keys
(bind cache (new Map))
(cache:set user-obj (compute-expensive-result user-obj))
(cache:set 42 "forty-two")

;; Good — Set for uniqueness
(bind visited (new Set))
(visited:add url)
(if (visited:has url) (consl:log "skip"))
```

**When to use `obj`**: For fixed-shape records with known string keys
(configuration, DTOs, JSON-compatible data).

**Rationale**: `Map` accepts any key type, provides a `:size` property,
iterates in insertion order, and has no prototype pollution risk. `obj`
coerces all keys to strings via the keyword system.

---

## ID-17: Use `rest` for Variadic Parameters

**Strength**: MUST

**Summary**: Use `(rest ...)` in parameter lists for variadic functions.
The `arguments` object does not exist in lykn.

```lykn
;; Good — rest parameter produces a real Array
(func find-max :args (:number first (rest :number others)) :body
  (bind result (cell first))
  (for-of n others
    (if (> n (express result))
      (reset! result n)))
  (express result))
```

**Rationale**: Rest parameters produce a real `Array`, are visible in
the function signature, and work in all function forms. The `arguments`
object does not exist in lykn — it is a JS legacy that is unavailable
in arrow functions and hides arity.

---

## ID-18: Use `spread`, `assoc`, and `conj` for Non-Destructive Updates

**Strength**: SHOULD

**Summary**: Use `assoc` for immutable object updates, `conj` for
immutable array appends, and `spread` (kernel) for lower-level
expansion.

```lykn
;; Good — immutable object update
(bind defaults (obj :timeout 5000 :retries 3))
(bind config (assoc defaults :timeout 10000 :debug true))

;; Good — immutable array append
(bind items #a(1 2 3))
(bind more-items (conj items 4))

;; Good — merge arrays via kernel spread
(bind merged (array (spread arr1) (spread arr2)))
```

**Rationale**: `assoc` and `conj` are the idiomatic surface forms for
non-destructive updates. They make the intent clear — a new value is
being created, not mutating the original. For spread in function calls,
use the kernel `spread` form inside `array`.

**See also**: `04-values-references.md`

---

## ID-19: Implicit Returns in `fn` and `func`

**Strength**: SHOULD

**Summary**: In `func` and `fn`, the last expression is automatically
returned. Do not add explicit `return` — it is a kernel form.

```lykn
;; Good — implicit return in fn
(bind double (fn (:number x) (* x 2)))
(bind is-even (fn (:number n) (= (% n 2) 0)))

;; Good — implicit return in func
(func get-name :args (:object user) :returns :string
  :body user:name)

;; Good — multi-expression body, last is returned
(func process-item :args (:string item) :returns :string :body
  (bind normalized (item:trim))
  (bind lower (normalized:to-lower-case))
  lower)
```

**Rationale**: lykn's surface functions handle returns automatically.
The last expression in `:body` becomes the return value. In `fn`, the
body expression(s) are placed in the arrow function body. Explicit
`return` is only needed in kernel forms like `function` and `lambda`.

---

## ID-20: No Node.js — Use Deno APIs and Web Platform APIs

**Strength**: MUST

**Summary**: Target Deno as the runtime. Use Web Platform APIs (`fetch`,
`URL`, `crypto`, etc.) and Deno namespace APIs.

```lykn
;; Good — Deno/Web Platform APIs
(bind response (await (fetch "https://api.example.com/data")))
(bind text (await (Deno:readTextFile "./config.json")))
(bind url (new URL "/path" "https://example.com"))
```

**Deno-specific conventions**:
- Plain `lykn compile` preserves the written import specifier; a `.js` suffix
  remains the portable single-file form: `(import "./calc.js" (add))`. In a
  workspace member, `lykn run`, `lykn build`, and `lykn dist` also resolve
  literal relative `.lykn` and `.lyk` module imports to their emitted `.js`
  files. See [ID-04a](15-lykn-cli.md#id-04a-lykn-run-run-lyknlyk-or-js-files)
  for the package-aware boundary and standalone-run behavior.
- Permissions are explicit: `deno run --allow-read --allow-net script.js`
- Configuration in `deno.json`
- Use `jsr:` specifiers for JSR packages, `npm:` for npm packages
- lykn source compiles to JS first: `lykn compile main.lykn -o main.js`

**See also**: `12-deno/01-runtime-basics.md`, `14-no-node-boundary.md`

---

## ID-21: `bind` in Loops — `for-of` Is Always Immutable

**Status**: ELIMINATED BY LANGUAGE DESIGN

**Summary**: In JavaScript, you must choose between `const` and `let`
in loop heads, and using `const` in a `for` loop counter is an error.

lykn eliminates this entirely: `for-of` always creates an immutable
binding for each iteration. For C-style `for` loops (which use `let`
counters), use the kernel `for` form. In practice, `for-of` covers
the vast majority of iteration needs.

```lykn
(import "@lykn/consl" consl)
;; for-of — each iteration gets a fresh immutable binding
(for-of item items
  (consl:log item))

;; C-style for loop (kernel form — let counter is implicit)
(for (let i 0) (< i items:length) (++ i)
  (consl:log (get items i)))
```

---

## ID-22: Prefer Explicit Checks over Truthiness

**Strength**: SHOULD

**Summary**: Use truthiness checks (`if x`) only when all falsy values
should be excluded. Use explicit checks when `0`, `""`, or `false` are
valid.

```lykn
;; Good — truthiness is appropriate (exclude null, undefined, "")
(if error-message
  (display-error error-message))

;; Bad — truthiness discards valid values
(func set-count :args (:any count) :returns :number :body
  (if (not count) 10 count))
;; fails when count is 0!

;; Good — explicit nullish check preserves 0
(func set-count :args (:any count) :returns :number :body
  (?? count 10))
```

**The 7 falsy values** (these are JS facts — lykn compiles to JS):
`false`, `0`, `-0`, `0n`, `NaN`, `""`, `null`, `undefined`

**Everything else is truthy**, including: `#a()` (empty array), `(obj)`
(empty object), `"0"`, `"false"`.

**Rationale**: Truthiness checks are concise but imprecise. When `0`,
`""`, or `false` are valid domain values, a truthiness check silently
discards them. Use `??` or explicit `(= x null)` checks instead.

---

## ID-23: Use `structuredClone` for Deep Copies

**Strength**: SHOULD

**Summary**: Use `structuredClone` for deep copies. Use `assoc` or
spread for shallow copies.

```lykn
;; Good — shallow copy via spread
(bind copy (object (spread original)))

;; Good — deep copy
(bind deep (structuredClone original))
```

**Shallow vs. deep**:

```lykn
;; Shallow — nested objects are shared
(bind original (obj :work (obj :employer "Acme")))
(bind shallow (object (spread original)))
;; shallow:work is the same reference as original:work

;; Deep — fully independent
(bind deep (structuredClone original))
```

**Rationale**: `structuredClone` handles circular references, `Date`,
`RegExp`, `Map`, `Set`, and more. `(object (spread obj))` produces a
shallow copy via spread.

**See also**: ID-24, `04-values-references.md`

---

## ID-24: Immutability Is the Default — Embrace It

**Strength**: SHOULD

**Summary**: lykn makes immutability the default. Lean into it — use
`assoc`/`dissoc`/`conj` for updates instead of mutating in place.

```lykn
;; Good — non-destructive update (original unchanged)
(bind original (obj :city "Berlin" :country "Germany"))
(bind updated (assoc original :city "Munich"))

;; Good — remove a field without mutation
(bind sanitized (dissoc user :password))

;; Good — append without mutation
(bind with-new (conj items new-item))
```

**When mutation is appropriate**: Use `cell` for counters,
accumulators, and caches where the performance cost of immutable
updates is unacceptable or the code becomes unreadable.

**Rationale**: Shared mutable state is the root of many bugs. lykn's
surface language eliminates accidental mutation: `bind` is immutable,
`assoc`/`dissoc`/`conj` create new values, and `cell` makes mutation
explicit. When one function receives data from another, the data
cannot be silently modified.

**See also**: ID-14, `04-values-references.md`

---

## ID-25: Prefer `for-of` for Iteration

**Strength**: SHOULD

**Summary**: Use `for-of` for iteration. It supports `break`,
`continue`, and `await` — `.forEach()` does not.

```lykn
(import "@lykn/consl" consl)
;; Good — for-of supports break, continue
(for-of item items
  (if item:skip (continue))
  (if item:done (break))
  (process item))

;; Good — for-of with index via entries
(for-of (array i item) (items:entries)
  (consl:log (template i ": " item)))

;; Good — for-of with await (sequential execution)
(for-of item items
  (await (process item)))
```

**Rationale**: `for-of` is a statement, not a method call — it supports
`break`, `continue`, `return`, and `await`. `.forEach()` cannot be
terminated early, does not support `await` correctly, and adds a
function scope that obscures control flow.

---

## ID-26: Prefer Early Returns to Reduce Nesting

**Strength**: SHOULD

**Summary**: Use guard clauses with early returns to handle edge cases
at the top, keeping the main logic at a low nesting level.

```lykn
;; Good — guard clauses, flat main logic
(func process-user :args (:any user) :returns :any :body
  (if (not user) (throw (new Error "user is required")))
  (if (not user:active) null)
  (if (not user:email) null)
  (bind normalized (user:email:to-lower-case))
  (send-welcome normalized))
```

```lykn
;; Bad — deeply nested conditionals
(func process-user :args (:any user) :returns :any :body
  (if user
    (if user:active
      (if user:email
        (send-welcome (user:email:to-lower-case))
        null)
      null)
    null))
```

**Rationale**: Each level of nesting increases cognitive load. Guard
clauses invert conditions and exit early, leaving the happy path at
the top level of indentation.

---

## ID-27: Use Keywords for Object Keys

**Strength**: MUST

**Summary**: In `obj`, `assoc`, and `dissoc`, always use keywords
(`:name`) for keys. Keywords auto-convert to camelCase string keys.

```lykn
(import "@lykn/consl" consl)
;; Good — keywords for keys
(bind user (obj :first-name "Alice" :last-name "Smith" :age 30))
(consl:log user:first-name)
(bind updated (assoc user :age 31))
(consl:log updated:age)
(bind public-user (dissoc user :age))
(consl:log-lines #a(public-user:first-name public-user:age))
```

These calls produce the native entries `Alice`, `31`, `Alice`, and
`undefined`, in order.

**Rationale**: Keywords are compile-time markers, not runtime values.
They provide a clean, consistent syntax for object construction and
update. The lisp-case to camelCase conversion applies to keywords
just as it does to identifiers.

Use keywords for keys belonging to a Lykn object. When an API specifies
the spelling of a protocol name, pass that name as a string to the API.
For example, `:content-type` becomes `contentType`, while an HTTP
`Content-Type` header needs its hyphen. A `Headers` constructor accepts
literal name/value pairs.

```lykn
(bind headers (new Headers #a(
  #a("Content-Type" "application/json")
  #a("Access-Control-Allow-Origin" "*"))))
```

Header lookup is case-insensitive. Removing a hyphen changes the name.

**See also**: `00-lykn-surface-forms.md` Keywords

---

## ID-28: Colon Syntax for Member Access

**Strength**: MUST

**Summary**: Use colon syntax (`obj:prop`) for property access. This
compiles to `.` access with automatic camelCase conversion.

```lykn
(import "@lykn/consl" consl)
;; Good — colon syntax
(consl:log "hello")
(bind len items:length)
(bind name user:first-name)
(bind result (Math:floor (* (Math:random) 100)))

;; For computed access, use get
(bind item (get items 0))
(bind val (get obj key))
```

**Rationale**: Colon syntax is lykn's replacement for JS's `.` operator.
It is more visually distinct in s-expression syntax and automatically
applies camelCase conversion. Use `get` for computed (dynamic) access
where the property name is a variable or expression.

**See also**: `00-lykn-surface-forms.md` Colon Syntax

---

## ID-29: Use `and`/`or`/`not` for Logic

**Strength**: MUST (compiler-enforced)

**Summary**: Use `and`, `or`, and `not` for logical operations. These
are short-circuit operators, not function calls.

```lykn
(import "@lykn/consl" consl)
;; Good — surface logical operators
(if (and (> x 0) (< x 100))
  (consl:log "in range"))

(bind result (or cached-value (compute-fresh)))

(if (not (valid? input))
  (throw (new Error "invalid input")))

;; Variadic — chain left-to-right
(if (and a b c d)
  (consl:log "all truthy"))
```

**Rationale**: Every Lisp dialect uses `and`/`or`/`not` for logical
operations. These compile to `&&`/`||`/`!` with proper short-circuit
semantics. The kernel operators `&&`, `||`, `!` remain available but
are not idiomatic in surface code. See DD-22.

**See also**: ID-02, `00-lykn-surface-forms.md` Logical operators

---

## ID-30: Use `type` + `match` for Structured Data

**Strength**: SHOULD

**Summary**: Use `type` to define algebraic data types and `match` for
exhaustive pattern matching.

```lykn
(import "@lykn/consl" consl)
;; Define a tagged union
(type Result
  :constructors
  ((Ok :any value)
   (Err :string message)))

;; Exhaustive pattern matching
(func handle-result :args (:any r) :returns :string :body
  (match r
    ((Result:Ok v) (template "Success: " v))
    ((Result:Err msg) (template "Error: " msg))
    (_ (do (throw (new Error "handle-result: value is outside Result"))))))
```

**Pattern types** (`00-lykn-surface-forms.md`):

| Pattern | Example | Matches |
|---------|---------|---------|
| Wildcard | `_` | Anything |
| Literal | `42`, `"ok"` | Exact value |
| Binding | `x` | Anything, binds to `x` |
| ADT | `(Result:Ok v)` | The named owner/case, binds fields |
| Structural | `(obj :ok true :data d)` | Object shape, binds fields |
| Guard | `((Result:Ok v) :when (> v 0) ...)` | ADT + condition |

```lykn
(import "@lykn/consl" consl)
(type Result
  :constructors
  ((Ok :any value)
   (Err :string message)))

(func handle-result :args (:any r) :returns :string :body
  (match r
    ((Result:Ok v) (template "Success: " v))
    ((Result:Err msg) (template "Error: " msg))
    (_ (do (throw (new Error "handle-result: value is outside Result"))))))

(consl:log-lines #a((handle-result (Result:Ok 42))
                    (handle-result (Result:Err "not found"))))
```

The helper emits `Success: 42` and `Error: not found` as separate native
console entries.

**Rationale**: `type` + `match` replaces the common JS pattern of
switch-on-string or if-chains. The compiler checks missing cases for a
fresh, proved local ADT. A direct `:any` input can contain any value, so
its source match needs an unguarded wildcard or binding fallback.

**See also**: `05-type-discipline.md`, `00-lykn-surface-forms.md`

---

---

## Best Practices Summary

### Quick Reference Table

| ID | Pattern | Strength | Key Insight |
|----|---------|----------|-------------|
| 01 | `bind` default, `cell` when needed | MUST | `bind` is immutable; `cell` for controlled mutation |
| 02 | `=` means equality | ELIMINATED | DD-22: `(= a b)` compiles to `===` |
| 03 | `??` for nullish defaults | SHOULD | `or` discards `0`, `""`, `false` |
| 04 | `some->` for safe access | SHOULD | Nil-safe threading with `== null` checks |
| 05 | `template` for interpolation | SHOULD | Compiles to template literals |
| 06 | Destructure at point of use | SHOULD | `object`/`array` patterns in binding position |
| 07 | Named exports | SHOULD | Tree-shakeable, refactor-safe |
| 08 | ESM only | MUST | lykn compiles to ESM exclusively |
| 09 | `func` for named, `fn` for callbacks | SHOULD | `func` has contracts; `fn` is concise |
| 10 | No `this` | ELIMINATED | No `this` in surface language |
| 11 | Document magic values | MUST | Named `bind`s are searchable and changeable |
| 12 | lisp-case / PascalCase | MUST | lisp-case auto-converts to camelCase |
| 13 | Avoid weasel words | MUST | Specific names enable scanning |
| 14 | `bind` IS immutable | MUST | Use `cell` for mutation, `assoc` for updates |
| 15 | `Object:freeze` for constant objects | CONSIDER | Shallow — freeze recursively for deep |
| 16 | `Map`/`Set` over `obj` for dynamic keys | SHOULD | Any key type, no prototype pollution |
| 17 | `rest` parameters | MUST | Real Array, visible in signature |
| 18 | `assoc`/`conj`/`spread` for updates | SHOULD | Non-destructive, original unchanged |
| 19 | Implicit returns | SHOULD | Last expression is returned automatically |
| 20 | Deno APIs, not Node.js | MUST | Web Platform APIs, explicit permissions |
| 21 | `bind` in loops | ELIMINATED | `for-of` always creates immutable bindings |
| 22 | Careful truthiness checks | SHOULD | `0`, `""`, `false` are falsy but often valid |
| 23 | `structuredClone` for deep copies | SHOULD | Handles circular refs, Date, Map, Set |
| 24 | Immutability is the default | SHOULD | `assoc`/`dissoc`/`conj` for updates |
| 25 | `for-of` for iteration | SHOULD | Supports `break`, `continue`, `await` |
| 26 | Early returns to reduce nesting | SHOULD | Guard clauses keep the happy path flat |
| 27 | Keywords for object keys | MUST | `:name` in `obj`, `assoc`, `dissoc` |
| 28 | Colon syntax for member access | MUST | `obj:prop` compiles to `obj.prop` |
| 29 | `and`/`or`/`not` for logic | MUST | Short-circuit operators, not function calls |
| 30 | `type` + `match` for data | SHOULD | Exhaustive pattern matching on tagged unions |

---

## ID-31: Intermediate `bind` When Chaining on `express`

**Strength**: MUST

**Summary**: Method sugar `x:method` needs `x` to be a **name**. To call a
method on `(express cell)`, **thread it** — `(-> (express cell) (:method args))`
— or bind the expressed value first. Writing `((express cell):method …)` is a
**compile error** (DD-64).

```lykn
;; Good — thread the method call (primary)
(-> (express listeners) (:push fn))

;; Good — or bind first, when the value is reused
(bind ls (express listeners))
(ls:push fn)

;; Bad — method sugar on a parenthesized expression. Since DD-64 this is a
;; compile error; it used to silently emit listeners.value("push", fn)
;; (a function call, not a method):
;;   ((express listeners):push fn)
```

**Rationale**: `x:method` is lexed at the atom level, so it attaches only to a
*name*. With a parenthesized receiver the `:method` detaches into a keyword
*argument* that stringifies — `((express listeners):push fn)` becomes the call
`listeners.value("push", fn)`. Threading (`(-> …)`) is the one blessed way to
call a method on an expression; the compiler now rejects the trap with a fix-it
rather than mis-compiling it.

---

## ID-32: Prefer Implicit Return in `fn`

**Strength**: MUST

**Summary**: `fn` is a value-producing function form. End the body with
the value you want to return, and let the compiler insert `return` when
the emitted arrow body needs a block. Avoid explicit `(return ...)`
unless you are intentionally doing early control flow.

```lykn
;; Avoid — explicit return is unnecessary for the final expression
(bind make-link (fn (:string url :string text)
  (bind display (text:substring 0 30))
  (return (+ "<a>" display "</a>"))))

;; Good — typed fn with implicit return (compiler adds return)
(bind make-link (fn (:string url :string text)
  (bind display (text:substring 0 30))
  (+ "<a>" display "</a>")))

;; Good — single-expression fn (implicit return via JS arrow syntax)
(bind double (fn (:number x) (* x 2)))

;; Good — func always implicitly returns the last expression
(func make-link :args (:string url :string text) :returns :string
  :body
  (bind display (text:substring 0 30))
  (+ "<a>" display "</a>"))
```

**Rationale**: A multi-expression arrow function needs a block body in
JavaScript, and a block body returns only when it contains `return`.
Lykn preserves this for `fn` even when runtime assertions are stripped.
The clearest surface style is still to make the final expression be the
returned value. If you need an untyped closure, use `=>`; `fn` parameters
are typed.

---

## ID-33: String Escape Sequences Are Cooked

**Strength**: MUST

**Summary**: Lykn strings process the standard string escape forms:
`\n`, `\t`, `\r`, `\b`, `\f`, `\v`, `\0`, `\\`, `\"`, `\'`, `\/`,
`\xNN`, `\uNNNN`, and `\u{...}`. Unknown or malformed escapes are reader
errors.

```lykn
;; Good — Unicode escape
(bind ellipsis "\u2026")

;; Also good — literal UTF-8 source
(bind ellipsis "…")
```

**Rationale**: The reader cooks escapes before code generation, so both
the Rust CLI and JS compiler see the same string value. Literal Unicode
characters are often more readable in source, but escape sequences are
safe when a character would be invisible or awkward to type.

---

## ID-35: Escape Forward Slashes in `regex` Patterns

**Strength**: MUST

**Summary**: The `(regex "pattern" "flags")` form wraps the pattern
in `/pattern/flags`. Forward slashes inside the pattern must be
escaped as `\\/` (written `\\\\/` in the Lykn string) to avoid
prematurely terminating the regex literal.

```lykn
;; Bad — unescaped // terminates the regex early
(regex "https?://test" "gi")
;; Compiles to: /https?://test/gi  (syntax error)

;; Good — escaped forward slashes
(regex "https?:\\/\\/test" "gi")
;; Compiles to: /https?:\/\/test/gi
```

**Rationale**: The Lykn `regex` form emits a JS regex literal
(`/.../flags`). Inside a regex literal, `/` must be escaped as `\/`
to avoid being parsed as the closing delimiter. Since Lykn strings
do process `\\` → `\`, use `\\/` in the Lykn string to produce `\/`
in the output.

---

## ID-37: `:object` Excludes Functions — Use `:any` for "Any Object-Like"

**Strength**: MUST

**Summary**: Lykn's `:object` type annotation compiles to
`typeof x !== "object"`, which rejects functions (since
`typeof fn === "function"`). In JavaScript, functions ARE objects
(they have properties, can be stamped, etc.), but `:object` doesn't
accept them. Use `:any` when a parameter accepts both plain objects
and functions.

```lykn
;; Bad — rejects functions even though they're valid JS objects
(func stamp :args (:object obj) :returns :number :body ...)
;; throws: "stamp: arg 'obj' expected object, got function"

;; Good — accepts any value that can have properties
(func stamp :args (:any obj) :returns :number :body ...)
```

**Rationale**: JavaScript's `typeof` has a well-known quirk:
`typeof null === "object"` and `typeof fn === "function"`, even
though functions are objects. Lykn's `:object` follows `typeof`
semantics, so it excludes functions. When migrating JS code that
accepts "anything with properties," use `:any`.

---

## ID-38: Kernel `=` Is Top-Level Equality, Block-Level Assignment

**Strength**: MUST

**Summary**: In kernel (`.lyk`) files, `(= x 5)` at module top
level compiles to `x === 5` (equality), but inside function bodies,
`for` loops, `if` blocks, and `(block ...)` wrappers it compiles to
`x = 5` (assignment). Wrap top-level assignments in `(block ...)`.

```lykn,skip
;; Bad — top-level = is equality
(let x 0)
(= x 42)          ;; x === 42 (no-op comparison)

;; Good — wrap in block for assignment
(let x 0)
(block (= x 42))  ;; { x = 42; }

;; Good — = is assignment inside function bodies
(function init ()
  (= x 42))       ;; x = 42
```

(Kernel-form reference: `let`/`function` are kernel-only in surface —
this block documents kernel `=` semantics and is not surface-idiomatic.)

**Rationale**: The kernel compiler's top-level context treats `=` as
equality to match the surface compiler's behavior. Assignment only
activates inside statement-level contexts (function bodies, loops,
conditionals, blocks).

---

## ID-39: Kernel Object Methods Need Separated Function Definitions

**Strength**: SHOULD

**Summary**: The kernel `(object ...)` form doesn't support inline
method definitions. Define methods as standalone `function`
declarations, then reference them by name in the object literal.

```lykn,compile-fail
;; Bad — inline function in object doesn't parse correctly
(const mixin (object
  (show (function (x) ...))))
```

```lykn,skip
;; Good — separate functions, assemble object
(function _show (x) (return x))
(function _hide () (return null))
(const mixin (object (show _show) (hide _hide)))
```

**Rationale**: The kernel `(object (key value) ...)` form expects
simple key-value pairs. Inline function expressions are not
recognized as values — they're parsed as nested s-expressions.

---

## ID-40: Kernel Prototype Methods Need Named Function Expressions

**Strength**: MUST

**Summary**: When assigning methods to prototypes in kernel, use
named function expressions (not anonymous). The kernel compiler
treats the first symbol after `function` as the name.

```lykn,compile-fail
;; Bad — anonymous function expression
(block (= Foo:prototype:bar (function (x) (return x))))
;; Produces: function x()(return, x) — broken
```

```lykn
;; Good — named function expression
(block (= Foo:prototype:bar (function _bar (x) (return x))))
;; Produces: function _bar(x) { return x; }
```

---

## ID-41: Intermediate Binding for Method Calls on `(get ...)`

**Strength**: MUST

**Summary**: Same trap as ID-31 with a `(get ...)` receiver. Method sugar
needs a **name**, so `((get obj key):method …)` is a **compile error** (DD-64) —
it used to emit `obj[key]("method", …)` (a call with a string arg), not
`obj[key].method()`. **Thread it**, or bind first.

```lykn
;; Good — thread the method call (primary)
(-> (get obj key) (:push 4))   ;; obj[key].push(4)

;; Good — or bind first, when the value is reused
(bind arr (get obj key))
(arr:push 4)                   ;; arr.push(4)

;; Bad — method sugar on a parenthesized expression (compile error since DD-64):
;;   ((get obj key):push 4)      ;; used to emit obj[key]("push", 4) — wrong
```

---

## ID-42: Threading Macros Are Surface-Only

**Strength**: MUST

**Summary**: The threading macros `->`, `->>`, and `some->` are
surface forms and do NOT work in kernel (`.lyk`) files. In kernel
files, use intermediate `const` bindings for method chaining.

```lykn,skip
;; Bad — threading macro in .lyk file compiles to _>(expr, ...)
(-> str (:replace re1 "") (:replace re2 ""))

;; Good — intermediate bindings in .lyk file
(const step1 (str:replace re1 ""))
(const step2 (step1:replace re2 ""))
```

**Rationale**: Surface macros are expanded by the surface compiler
before reaching the kernel. Kernel files bypass the surface pipeline
entirely, so threading macros are passed through as-is and produce
invalid JS.

---

## ID-38: Use `.lyk` (Kernel) for Dynamic Property Assignment

**Strength**: SHOULD

**Summary**: Surface `set!` requires a static property path (e.g.,
`obj:prop`). When you need computed/dynamic property assignment
(`obj[key] = value`), use a `.lyk` kernel file where `(= ...)` is
assignment, not equality.

```lykn,compile-fail
;; Bad — set! does not accept (get obj key)
;; This is in a .lykn file (surface syntax)
(set! (get obj key) value)  ;; compile error
```

```lykn,skip
;; Good — use kernel syntax in a .lyk file
;; This is in a .lyk file (kernel syntax)
(block (= (get target:prototype name) (get source:prototype name)))
```

**Rationale**: Surface lykn intentionally limits mutation to named
paths for auditability. Kernel files give full JS assignment
semantics when needed. Use `.lyk` sparingly for modules that
genuinely require dynamic property manipulation.

---

## Related Guidelines

- **API Design**: See `02-api-design.md` for `func` contracts, keyword
  args, and return types
- **Error Handling**: See `03-error-handling.md` for `try`/`catch` and
  `match`-based error dispatch
- **Values & References**: See `04-values-references.md` for the full
  mutation model (`cell`, `assoc`, `dissoc`, `conj`)
- **Type Discipline**: See `05-type-discipline.md` for type annotations,
  contracts, and constructor validation
- **Functions & Closures**: See `06-functions-closures.md` for `func`
  contracts, `fn`/`lambda`, and multi-clause dispatch
- **Async & Concurrency**: See `07-async-concurrency.md` for `async`,
  `await`, and concurrency patterns
- **Anti-Patterns**: See `09-anti-patterns.md` for common lykn mistakes
  and patterns to avoid
- **Surface Forms Reference**: See `00-lykn-surface-forms.md` for the
  complete surface form catalog
- **Deno**: See `12-deno/01-runtime-basics.md` for runtime configuration
- **No-Node Boundary**: See `14-no-node-boundary.md`
