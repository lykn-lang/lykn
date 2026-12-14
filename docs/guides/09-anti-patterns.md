# Anti-Patterns

A catalog of what NOT to do in lykn — mistakes that span multiple
guides, patterns common in AI-generated code, and subtle traps that need
deeper treatment. Every entry includes a fix with a cross-reference.

Each entry carries a **Status** naming how the anti-pattern is *enforced*:
**Compiler-enforced** (the compiler hard-errors it), **Linted (`rule-id`)**
(a live `lykn lint` rule catches it — run `lykn lint <paths>`), or
**Documented-only** (neither mechanically prevents it; the guide is the
guardrail). Many entries lykn once labelled "eliminated by language design"
are in fact linted or documented-only — the Status says which.

Target environment: **Deno**, **ESM-only**, **`deno lint` + `deno fmt`** on compiled
output, lykn/surface syntax throughout.

---

## ID-01: Using `==` Instead of `===`

**Status**: Linted (`prefer-surface-operators`)

**Summary**: In JS, `==` applies a multi-step coercion cascade.

lykn eliminates this entirely: `(= a b)` compiles to `a === b` (strict
equality, DD-22). Loose equality is only available via `(js:eq a b)` for
the `== null` idiom.

---

## ID-02: Trusting `js:typeof` for All Type Checks

**Strength**: SHOULD-AVOID

**Status**: Documented-only

**Summary**: `js:typeof` returns misleading results for `null`, arrays,
and `NaN`.

```lykn
;; Anti-pattern — typeof lies
(= (js:typeof null) "object")      ;; true — historical bug
(= (js:typeof #a()) "object")      ;; true — arrays are objects

;; Fix — use the right check for each type
(= value null)                      ;; null check
(Array:isArray value)               ;; array check
(Number:isNaN value)                ;; NaN check
```

**In lykn**: Type annotations on `func`/`fn` handle most type checking
automatically. Manual `js:typeof` checks are rarely needed.

**Fix**: `05-type-discipline.md` ID-06, ID-07, ID-08.

---

## ID-03: Using `or` for Defaults When `0`, `""`, or `false` Are Valid

**Strength**: MUST-AVOID

**Status**: Linted (`or-for-defaults`)

**Summary**: `(or level 50)` compiles to `level || 50`, which swallows
`0`, `""`, `false`, and `NaN`.

```lykn
;; Anti-pattern — or swallows legitimate values
(func set-volume :args (:any level) :returns :number :body
  (or level 50))   ;; 0 becomes 50!

;; Fix — ?? only triggers on null/undefined
(func set-volume :args (:any level) :returns :number :body
  (?? level 50))   ;; 0 is preserved
```

**Fix**: `01-core-idioms.md` ID-03.

---

## ID-04: Global `isNaN` vs `Number:isNaN`

**Strength**: SHOULD-AVOID

**Status**: Linted (`global-isnan`)

**Summary**: The global `isNaN` coerces its argument first, producing
false positives.

```lykn
;; Anti-pattern — coerces to NaN first
(isNaN "hello")       ;; true — misleading

;; Fix — no coercion
(Number:isNaN "hello")  ;; false
(Number:isNaN NaN)      ;; true
```

**In lykn**: `:number` type annotations on `func`/`fn` already reject
NaN at the boundary.

**Fix**: `05-type-discipline.md` ID-08.

---

## ID-05: `parseInt` Without a Radix

**Strength**: SHOULD-AVOID

**Status**: Linted (`parseint-radix`)

**Summary**: `parseInt` without a radix infers the base from the string
prefix.

```lykn
;; Fix — always explicit radix
(parseInt "08" 10)     ;; 8

;; Better for strict parsing
(Number "123abc")      ;; NaN — rejects trailing characters
```

---

## ID-06: Constructor Wrappers — `new String`, `new Number`, `new Boolean`

**Strength**: SHOULD-AVOID

**Status**: Linted (`no-new-wrappers`)

**Summary**: `(new Boolean false)` creates a truthy object.

```lykn
;; Anti-pattern — wrapper objects
(import "@lykn/consl" consl)

(bind flag (new Boolean false))
(if flag (consl:log "this runs!"))  ;; objects are always truthy

;; Fix — call without new for conversion
(bind flag (Boolean false))
(bind num (Number "42"))
```

---

## ID-07: Method Extraction Loses `this`

**Status**: Documented-only

**Summary**: In JS, storing a method in a variable loses `this`.

lykn eliminates this: `this` does not exist in surface lykn. Functions
are values — extracting them always works. For class methods that need
`this`, use the kernel `class` form.

---

## ID-08: Regular Functions as Callbacks When `this` Matters

**Status**: Documented-only

**Summary**: In JS, ordinary functions as callbacks lose `this` in
strict mode.

lykn eliminates this: `fn` produces arrow functions. There is no `this`
in surface code to lose.

---

## ID-09: Arrow Functions as Object Methods

**Status**: Documented-only

**Summary**: In JS, arrow functions as object methods inherit `this`
from the enclosing scope instead of the object.

lykn eliminates this: there is no `this` in surface lykn. Object
methods are built with `type` + `func`, not with `this`-dependent
method syntax.

---

## ID-10: `var` in Loops with Closures

**Status**: Compiler-enforced

**Summary**: In JS, `var` creates one binding per function scope.
Closures in a loop all share the same variable.

lykn eliminates this: `var` does not exist. `for-of` always creates
an immutable binding per iteration.

---

## ID-11: Accidental Globals — Missing `bind`

**Status**: Documented-only

**Summary**: In JS, assigning to an undeclared variable creates a
global property.

lykn eliminates this: all bindings require `bind`. There is no
bare assignment in surface lykn. ESM strict mode provides an
additional safety net.

---

## ID-12: Shadowing Outer Variables Accidentally

**Strength**: SHOULD-AVOID

**Status**: Linted (`shadowing`)

**Summary**: An inner `bind` can shadow an outer one of the same name.

```lykn
;; Anti-pattern — shadow hides outer, adjustment lost
(import "@lykn/consl" consl)

(bind result (compute-initial))
(if needs-adjustment
  (block
    (bind result (compute-adjusted))  ;; NEW binding — outer unchanged
    (consl:log result)))
(consl:log result)   ;; still the initial value

;; Fix — use distinct names
(bind result (compute-initial))
(if needs-adjustment
  (block
    (bind adjusted (compute-adjusted))
    (consl:log adjusted)))
```

**Fix**: `06-functions-closures.md` ID-14.

---

## ID-13: Relying on `var` Hoisting

**Status**: Compiler-enforced

**Summary**: In JS, `var` hoists to `undefined`.

lykn eliminates this: `var` does not exist. `bind` produces `const`,
which has a TDZ that catches early access with `ReferenceError`.

---

## ID-14: Mutating Function Arguments

**Strength**: MUST-AVOID

**Status**: Documented-only

**Summary**: Objects and arrays are passed by identity. Mutating a
parameter mutates the caller's data.

```lykn
;; Anti-pattern — mutates caller's array
(import "@lykn/consl" consl)

(func log-all :args (:array arr) :returns :void :body
  (while (> arr:length 0)
    (consl:log (arr:shift))))

;; Fix — iterate without mutation
(func log-all :args (:array arr) :returns :void :body
  (for-of item arr
    (consl:log item)))

;; Fix — use toSorted instead of sort
(func get-sorted :args (:array arr) :returns :array :body
  (arr:toSorted))
```

**In lykn**: The surface language steers you toward immutability.
`assoc`/`conj` create new values. But JS array methods like `:shift`,
`:sort`, `:splice` still mutate — use non-destructive alternatives.

**Fix**: `04-values-references.md` ID-12.

---

## ID-15: Assuming `bind` Prevents Deep Mutation

**Status**: Documented-only

**Summary**: In JS, `const` freezes the binding but not the value.

lykn eliminates the confusion: `bind` produces `const` AND the surface
language provides no way to mutate via `=`. For object updates, use
`assoc`/`dissoc`/`conj`. For controlled mutation, use `cell`.

**See also**: `04-values-references.md` ID-04.

---

## ID-16: Shallow Copy Surprise — `assoc` Doesn't Copy Nested Objects

**Strength**: SHOULD-AVOID

**Status**: Documented-only

**Summary**: `assoc` is a shallow copy. Nested objects are shared.

```lykn
;; Anti-pattern — shallow copy shares nested refs
(bind original (obj :user (obj :name "Alice") :tags #a("admin")))
(bind copy (object (spread original)))
;; copy:user is the same reference as original:user

;; Fix — structuredClone for deep independence
(bind copy (structuredClone original))

;; Fix — nested assoc for targeted update
(bind copy (assoc original :user (assoc original:user :name "Bob")))
```

**Fix**: `04-values-references.md` ID-08, ID-11.

---

## ID-17: `:sort` Mutates in Place and Defaults to String Comparison

**Strength**: SHOULD-AVOID

**Status**: Linted (`sort-without-comparator`)

**Summary**: `:sort` mutates the original array AND defaults to
lexicographic comparison.

```lykn
;; Anti-pattern — mutates the original
(bind original #a(3 1 2))
(bind sorted (original:sort))
;; sorted and original are the same reference, both [1, 2, 3]

;; Also: default is lexicographic
;; #a(10 9 2):sort → [10, 2, 9]

;; Fix — non-destructive (ES2023)
(bind sorted (original:toSorted (fn (:number a :number b) (- a b))))
```

**Fix**: `04-values-references.md` ID-15.

---

## ID-18: Sequential `await` on Independent Operations

**Strength**: MUST-AVOID

**Status**: Documented-only

**Summary**: Consecutive `await` on unrelated operations serializes
them. Use `Promise:all`.

```lykn
;; Anti-pattern — sequential, total time = sum
(bind users (await (fetch-users)))
(bind posts (await (fetch-posts)))

;; Fix — parallel, total time = max
(bind (array users posts) (await (Promise:all #a(
  (fetch-users)
  (fetch-posts)))))
```

**Fix**: `07-async-concurrency.md` ID-13.

---

## ID-19: `:map(async fn)` Without `Promise:all`

**Strength**: MUST-AVOID

**Status**: Documented-only

**Summary**: `:map` with an async function returns `Promise[]`, not
resolved values.

```lykn
;; Fix — wrap with Promise:all
(bind results (await (Promise:all
  (items:map (async (fn (:any item) (fetch-data item:id)))))))
```

**Fix**: `07-async-concurrency.md` ID-21.

---

## ID-20: Fire-and-Forget Promises

**Strength**: MUST-AVOID

**Status**: Documented-only

**Summary**: Calling an async function without `await` loses rejections.
In Deno, this terminates the process.

```lykn
;; Anti-pattern
(import "@lykn/consl" consl)

(log-request req)    ;; async, unawaited

;; Fix — await it
(await (log-request req))

;; Fix — explicit catch for intentional fire-and-forget
(-> (log-request req) (:catch (fn (:any err) (consl:error "Log failed:" err))))
```

**Fix**: `03-error-handling.md` ID-20.

---

## ID-21: Sync Throws in Promise-Returning Functions

**Strength**: SHOULD-AVOID

**Status**: Documented-only

**Summary**: A function that returns a Promise must not throw
synchronously. Use `async` — sync throws become rejections.

**Fix**: `03-error-handling.md` ID-18.

---

## ID-22: `:then` Nesting Instead of Chaining

**Strength**: SHOULD-AVOID

**Status**: Documented-only

**Summary**: Nesting `:then` inside `:then` recreates callback hell.
Use `async`/`await` or flat chains.

**Fix**: `03-error-handling.md` ID-14.

---

## ID-23: `fetch` Without `signal`

**Strength**: SHOULD-AVOID

**Status**: Documented-only

**Summary**: A `fetch` without an `AbortSignal` cannot be cancelled.

```lykn
;; Fix — pass a signal
(bind data (await (fetch "/api/data"
  (obj :signal (AbortSignal:timeout 5000)))))
```

**Fix**: `07-async-concurrency.md` ID-24, ID-26.

---

## ID-24: Functions That Both Return AND Throw for Expected Cases

**Strength**: MUST-AVOID

**Status**: Documented-only

**Summary**: Use one error channel. Don't return `null` on some
failures and throw on others. In lykn, consider using `type` with
`Some`/`None` or `Ok`/`Err` for explicit result modeling.

**Fix**: `03-error-handling.md` ID-02, ID-25.

---

## ID-25: Boolean Parameters — Unreadable Call Sites

**Strength**: SHOULD-AVOID

**Status**: Documented-only

**Summary**: `(create-user "Alice" true false true)` is unreadable.
Use `obj` with keyword keys.

```lykn
;; Anti-pattern
(create-user "Alice" true false true)

;; Fix — keyword options
(create-user "Alice" (obj :admin true :verified false :notify true))
```

**Fix**: `02-api-design.md` ID-01.

---

## ID-26: Returning Objects from Constructors

**Strength**: SHOULD-AVOID

**Status**: Documented-only

**Summary**: Returning a non-primitive from a constructor breaks
`instanceof`. Use static factory methods.

---

## ID-27: Overloaded Functions — Use Multi-Clause `func`

**Strength**: SHOULD-AVOID

**Status**: Documented-only

**Summary**: Functions that change behavior based on argument count or
type are hard to reason about. In lykn, use multi-clause `func` for
clean overloading.

```lykn
;; Good — multi-clause dispatch in lykn
(func create-point
  (:args (:number x :number y) :returns :object :body (obj :x x :y y))
  (:args (:string s) :returns :object :body
    (bind parts (s:split ","))
    (obj :x (Number (get parts 0)) :y (Number (get parts 1)))))
```

**Fix**: `06-functions-closures.md` ID-30.

---

## ID-28: `var` in Any Code

**Status**: Compiler-enforced

**Summary**: `var` does not exist in lykn.

---

## ID-29: `for-in` on Arrays

**Strength**: MUST-AVOID

**Status**: Linted (`for-in-on-arrays`)

**Summary**: `for-in` iterates enumerable string keys, including
inherited ones. Use `for-of`.

```lykn
;; Good — for-of for values
(import "@lykn/consl" consl)

(for-of value arr (consl:log value))

;; Good — for-of with entries for index + value
(for-of (array i value) (arr:entries)
  (consl:log (template i ": " value)))
```

**Fix**: `01-core-idioms.md` ID-25.

---

## ID-30: Using the `arguments` Object

**Status**: Linted (`no-arguments`)

**Summary**: `arguments` does not exist in lykn. Use `(rest ...)` in
parameter lists.

---

## ID-31: `eval` and `new Function`

**Strength**: MUST-AVOID

**Status**: Linted (`no-eval`)

**Summary**: `eval` executes arbitrary code. It is a security
vulnerability and prevents engine optimization. In lykn, `js:eval`
exists as an escape hatch but should never be used in application code.

---

## ID-32: IIFEs in ESM Code

**Status**: Linted (`no-iife`)

**Summary**: Module scope is already isolated in ESM. IIFEs add
complexity with zero benefit. lykn modules are always ESM.

---

## ID-33: CommonJS `require()` in ESM Context

**Status**: Linted (`no-require`)

**Summary**: lykn only produces ESM output. `require()` does not
exist.

---

## ID-34: `delete` on Array Elements

**Strength**: SHOULD-AVOID

**Status**: Linted (`no-delete-on-array`)

**Summary**: Kernel `delete` on arrays creates holes. Use `:toSpliced`
(non-destructive) or `:splice` (destructive).

```lykn
;; Fix — non-destructive removal (ES2023)
(bind result (arr:toSpliced 1 1))
```

**Fix**: `08-performance.md` ID-09.

---

## ID-35: `JSON:parse(JSON:stringify(obj))` for Deep Copy

**Strength**: SHOULD-AVOID

**Status**: Linted (`no-json-deep-copy`)

**Summary**: The JSON round-trip silently drops `undefined`, functions,
and symbols.

```lykn
;; Fix — structuredClone
(bind copy (structuredClone original))
```

**Fix**: `04-values-references.md` ID-09, ID-10.

---

## ID-36: Catching Errors and Only Logging

**Strength**: SHOULD-AVOID

**Status**: Documented-only

**Summary**: Catching an error and only logging it converts a failure
into silent success. Handle, rethrow, or both.

```lykn
;; Anti-pattern — swallowed
(import "@lykn/consl" consl)

(try (await (process-data input))
  (catch err (consl:log err)))
(continue-with-assumption)

;; Fix — rethrow after logging
(try (await (process-data input))
  (catch err
    (consl:error "processData failed:" err)
    (throw err)))
```

**Fix**: `03-error-handling.md` ID-08, ID-09.

---

## lykn-Specific Anti-Patterns

The following anti-patterns are unique to lykn and have no JS parallel.

---

## ID-37: Forgetting `express` When Reading a Cell

**Strength**: MUST-AVOID

**Status**: Documented-only

**Summary**: A `cell` wraps its value in `{ value: ... }`. Reading the
cell without `express` gives you the wrapper object, not the value.

```lykn
;; Anti-pattern — gets the wrapper object {value: 0}, not 0
(import "@lykn/consl" consl)

(bind counter (cell 0))
(consl:log counter)          ;; logs {value: 0}

;; Fix — use express to read the value
(consl:log (express counter))  ;; logs 0
```

**Why it's wrong**: `cell` creates `{ value: 0 }`. Without `express`,
you pass the wrapper to functions that expect the inner value. This
produces silent failures — the function receives an object when it
expects a number.

**Fix**: `01-core-idioms.md` ID-01, `04-values-references.md` ID-20.

---

## ID-38: Using Kernel Forms When Surface Forms Exist

**Strength**: SHOULD-AVOID (operators) · **compile error** (declaration forms)

**Status**: Compiler-enforced (declaration forms) · Linted (`prefer-surface-operators`) (operators)

**Summary**: Prefer surface forms over their kernel equivalents. Under
DD-58 strict mode (default for `.lykn`) the two kinds differ:

- **Declaration forms** — `const`, `let`, `var`, `function`, `function*` —
  are **kernel-only**. Writing them bare in a surface `.lykn` file is a
  **compile error**. Use `bind` / `func` / `fn` / `genfunc`, or the
  explicit `(kernel:const …)` escape.
- **Operators** — `===`, `!==`, `&&`, `||`, `==` — are **legal surface
  passthrough** forms. They compile fine; `=`, `and`, `or` are just the
  idiomatic surface spellings (a lint preference, not an error).

```lykn,compile-fail
;; Compile error under strict — const is kernel-only in surface
(const x 42)          ;; use (bind x 42), or (kernel:const x 42)
```

```lykn
;; Legal, but non-idiomatic — operators are surface passthrough
(bind a 1) (bind b 2) (bind p true) (bind q false)
(=== a b)             ;; prefer (= a b)
(&& p q)              ;; prefer (and p q)

;; Idiomatic surface spellings
(= a b)
(and p q)
```

**Why it matters**: `const`/`function`/etc. bypass the surface layer and
are now rejected by the compiler in `.lykn` files — `bind` also
communicates "immutable binding" that `const` does not. The operators
still work, but mixing kernel and surface spellings makes code harder to
read and for tools to analyze.

**Fix**: `00-lykn-surface-forms.md` for the complete surface vocabulary.

---

## ID-39: Missing Type Annotations on Function Parameters

**Strength**: MUST-AVOID

**Status**: Compiler-enforced

**Summary**: Every parameter in `func` and `fn` requires a type keyword.
Using bare symbols is a compile error. Using `:any` everywhere defeats
the purpose.

```lykn
;; Anti-pattern — :any everywhere
(func process :args (:any x :any y :any z) :returns :any :body
  (+ x y z))

;; Fix — specific types enable runtime checking
(func process :args (:number x :number y :number z) :returns :number :body
  (+ x y z))
```

**Why it's wrong**: `:any` disables all type checking. If every
parameter is `:any`, you get no protection from wrong-type arguments.
Use specific type keywords (`:number`, `:string`, `:boolean`, etc.)
and reserve `:any` for genuinely polymorphic parameters.

**Fix**: `05-type-discipline.md` ID-01.

---

## ID-40: Overusing `js:` Interop

**Strength**: SHOULD-AVOID

**Status**: Documented-only

**Summary**: The `js:` namespace is an escape hatch for JS interop.
It should be rare and greppable.

```lykn
;; Anti-pattern — using js: when surface forms exist
(js:eq a b)           ;; when you mean (= a b)
(js:typeof x)         ;; when func type annotations would suffice

;; Good — js: for genuine interop needs
(js:eq x null)        ;; the == null idiom — no surface equivalent
(js:bind obj:method obj)  ;; binding a method for callback
```

**Why it's wrong**: `js:` forms bypass surface language semantics.
They should only be used when surface forms genuinely cannot express
the operation. Overusing them defeats the safety guarantees of the
surface language.

---

## ID-41: Using `cell` When a Pure Approach Works

**Strength**: SHOULD-AVOID

**Status**: Documented-only

**Summary**: Reaching for `cell` + `swap!` when `assoc`, `conj`, or
`:reduce` would produce cleaner, safer code.

```lykn
;; Anti-pattern — cell for accumulation
(bind result (cell #a()))
(for-of item items
  (if (valid? item)
    (swap! result (fn (:array r) (conj r (transform item))))))
(express result)

;; Fix — pure approach with :filter + :map
(-> items
  (:filter valid?)
  (:map transform))
```

**Why it's wrong**: `cell` is for state that genuinely changes over
time (counters, caches, UI state). For data transformations, pure
approaches using `:map`, `:filter`, `:reduce`, and threading macros
are clearer, safer, and more composable.

**Fix**: `06-functions-closures.md` ID-28.

---

## ID-42: Using `fn` as a Parameter Name

**Strength**: MUST-AVOID

**Status**: Compiler-enforced (reserved-word params, D2)

**Summary**: A parameter's name interacts with lykn's name resolution
(arc13, DD-60/DD-61). Two distinct cases — one a hard error, one a style
choice:

- **JS reserved words** (`if`, `for`, `class`, `return`, …) are **rejected at
  every binding position**: a param named `if` is a **compile error** (D2 —
  *"'if' is a JavaScript reserved word and cannot be used as a lykn function
  parameter"*). This is the compiler-enforced part.
- **Surface-macro / form names** (`fn`, `array`, `cell`, …) are **legal**: a
  lexically-bound param shadows the macro/form on both backends (DD-60 D1), so
  `(:any fn)` resolves to the parameter, not the `fn` macro — it compiles
  correctly. Reusing a well-known form name is a **readability** concern, not
  an error.

```lykn
;; Compile error (D2) — a JS reserved word cannot be a binding name:
;; (func f :args (:any if) :body 1)

;; Legal but discouraged — `fn` shadows the macro here (D1); it works, but a
;; descriptive name reads better:
;; (func apply-to-all :args (:array items :function fn) :body (items:map fn))

;; Good — a descriptive name
(import "@lykn/consl" consl)

(func apply-to-all
  :args (:array items :function f)
  :returns :array
  :body (items:map f))

(consl:log (apply-to-all #a(1 2 3) (fn (:number x) (* x 2))))
```

The call returns `[2, 4, 6]`, which is logged as one array value.

**What's actually reserved**: only the JS reserved words (D2) — `if`, `for`,
`while`, `class`, `const`, `return`, `function`, `import`, `export`, `new`,
`delete`, `typeof`, `void`, … — error at a binding position. Surface-macro
names (`fn`, `func`, `bind`, `array`, `cell`, …) are **not** reserved as
identifiers since arc13; they legally shadow. (Accidentally shadowing an
*enclosing binding* is a separate concern, caught by the `shadowing` lint rule
— ID-12.)

**Fix**: Use descriptive names: `f`, `callback`, `predicate`,
`transform`, `handler`.

---

## ID-43: Using `assoc` for Shallow Copies (No Key-Value Pairs)

**Strength**: MUST-AVOID

**Status**: Documented-only

**Summary**: `assoc` requires at least one key-value pair. Calling
`(assoc obj)` with no updates throws an error.

```lykn
;; Bad — assoc requires key-value pairs
;; (bind copy (assoc original))
;; Throws: "assoc requires at least 3 arguments"

;; Good — use kernel spread for shallow copies
(import "@lykn/consl" consl)

(bind original (obj :name "Alice" :age 30))
(bind copy (object (spread original)))
(consl:log copy)

;; Good — structuredClone for deep copies
(bind deep (structuredClone original))
(consl:log deep)
```

Each call logs an object with `name: "Alice"` and `age: 30`; the first
is a shallow copy, and the second is a deep copy.

**Fix**: `04-values-references.md` ID-08, ID-09.

---

## ID-44: Wrapping `for-of` Binding in `(const ...)`

**Strength**: MUST-AVOID

**Status**: Compiler-enforced

**Summary**: `for-of` already creates `const` bindings. Wrapping
the binding in `(const ...)` causes a compilation error.

```lykn
;; Bad — const wrapper is invalid
;; (for-of (const (array i v) (items:entries)) ...)
;; Throws: "for-of requires binding, iterable, and body"

;; Good — destructuring pattern directly
(import "@lykn/consl" consl)

(bind items #a("a" "b" "c"))
(for-of (array i v) (items:entries)
  (consl:log (template i ": " v)))
```

The loop logs one indexed item per iteration, from `0: a` through `2: c`.

**Fix**: `00-lykn-surface-forms.md` Control Flow.

---

## ID-45: Double Parens in Class Method Parameters

**Strength**: MUST-AVOID

**Status**: Documented-only

**Summary**: In class methods, parameters use a single paren list:
`(method-name (param1 param2) body)`. Double parens `((param))` make
the parameter a function call in the compiled output.

```lykn
;; Bad — double parens make name a function call
;; (class Dog ()
;;   (speak ((name)) (return name)))
;; Compiles to: speak(name()) — not what you want

;; Good — single paren list for parameters
(import "@lykn/consl" consl)

(class Dog ()
  (constructor (name)
    (assign this:name name))
  (speak ()
    (return (template this:name " says woof"))))

(bind d (new Dog "Rex"))
(consl:log (d:speak))
```

The call logs `Rex says woof`.

**Fix**: `00-lykn-surface-forms.md` Classes.

---

## ID-46: Using `=` for Assignment in Class Bodies

**Strength**: MUST-AVOID

**Status**: Documented-only

**Summary**: In surface lykn, `(= a b)` is strict equality (`===`),
not assignment. Inside class constructors, use `assign` for property
assignment.

```lykn
;; Bad — = is equality in surface lykn
;; (class C ()
;;   (constructor (x)
;;     (= this:x x)))   ;; this === x, not this.x = x

;; Good — assign for property assignment
(import "@lykn/consl" consl)

(class Counter ()
  (constructor (initial)
    (assign this:count initial))
  (get-count ()
    (return this:count)))

(bind c (new Counter 42))
(consl:log (c:get-count))
```

The call logs `42`.

**Fix**: `00-lykn-surface-forms.md` Classes.

---

## ID-47: Method Call on a Parenthesized Expression

**Strength**: MUST-AVOID

**Status**: Compiler-enforced · Linted (`no-method-on-expression`)

**Summary**: `x:method` sugar needs `x` to be a **name**. On a parenthesized
receiver — `((express parts):join "")`, `((new TextEncoder):encode s)`,
`((/ cents 100):toFixed 2)` — the `:method` detaches into a keyword *argument*
that stringifies, so the form silently means `parts.value("join", "")` (a call,
not a method). Since DD-64 (arc15) this is a **compile error** with a threading
fix-it.

```lykn
;; Good — thread it (the one blessed form)
(-> (express parts) (:join ""))
(-> (new TextEncoder) (:encode "hello"))

;; Good — or bind first when the value is reused
(bind arr (express parts))
(arr:join "")

;; Bad — compile error since DD-64 (used to mis-emit parts.value("join", "")):
;;   ((express parts):join "")
```

**Fix**: `01-core-idioms.md` ID-31 (`express` receiver) / ID-41 (`get`
receiver) — thread with `(-> <expr> (:method args))`.

---

## Best Practices Summary

### Quick Reference Table

| ID | Anti-Pattern | Strength | Status |
|----|-------------|----------|--------|
| 01 | `==` instead of `===` | MUST-AVOID | Linted (`prefer-surface-operators`) |
| 02 | Trusting `js:typeof` | SHOULD-AVOID | Documented-only |
| 03 | `or` for defaults | MUST-AVOID | Linted (`or-for-defaults`) |
| 04 | Global `isNaN` | SHOULD-AVOID | Linted (`global-isnan`) |
| 05 | `parseInt` without radix | SHOULD-AVOID | Linted (`parseint-radix`) |
| 06 | `new Boolean/String/Number` | SHOULD-AVOID | Linted (`no-new-wrappers`) |
| 07 | Method extraction loses `this` | MUST-AVOID | Documented-only |
| 08 | Regular function as callback | SHOULD-AVOID | Documented-only |
| 09 | Arrow as method | SHOULD-AVOID | Documented-only |
| 10 | `var` in loops | MUST-AVOID | Compiler-enforced |
| 11 | Accidental globals | MUST-AVOID | Documented-only |
| 12 | Accidental shadowing | SHOULD-AVOID | Linted (`shadowing`) |
| 13 | `var` hoisting | SHOULD-AVOID | Compiler-enforced |
| 14 | Mutating function arguments | MUST-AVOID | Documented-only |
| 15 | `const` = immutable | SHOULD-AVOID | Documented-only |
| 16 | Shallow copy surprise | SHOULD-AVOID | Documented-only |
| 17 | `:sort` mutates + string default | SHOULD-AVOID | Linted (`sort-without-comparator`) |
| 18 | Sequential `await` (independent) | MUST-AVOID | Documented-only |
| 19 | `:map(async fn)` without `all` | MUST-AVOID | Documented-only |
| 20 | Fire-and-forget promises | MUST-AVOID | Documented-only |
| 21 | Sync throws in Promise functions | SHOULD-AVOID | Documented-only |
| 22 | `:then` nesting | SHOULD-AVOID | Documented-only |
| 23 | `fetch` without `signal` | SHOULD-AVOID | Documented-only |
| 24 | Mixed return/throw | MUST-AVOID | Documented-only |
| 25 | Boolean parameters | SHOULD-AVOID | Documented-only |
| 26 | Return object from constructor | SHOULD-AVOID | Documented-only |
| 27 | Overloaded functions | SHOULD-AVOID | Documented-only |
| 28 | `var` in any code | MUST-AVOID | Compiler-enforced |
| 29 | `for-in` on arrays | MUST-AVOID | Linted (`for-in-on-arrays`) |
| 30 | `arguments` object | SHOULD-AVOID | Linted (`no-arguments`) |
| 31 | `eval` | MUST-AVOID | Linted (`no-eval`) |
| 32 | IIFEs in ESM | CONSIDER-AVOIDING | Linted (`no-iife`) |
| 33 | CommonJS `require()` | MUST-AVOID | Linted (`no-require`) |
| 34 | `delete` on arrays | SHOULD-AVOID | Linted (`no-delete-on-array`) |
| 35 | JSON deep copy | SHOULD-AVOID | Linted (`no-json-deep-copy`) |
| 36 | Catch-and-log only | SHOULD-AVOID | Documented-only |
| 37 | Forgetting `express` | MUST-AVOID | Documented-only |
| 38 | Kernel forms in surface code | SHOULD-AVOID | Compiler / Linted |
| 39 | `:any` everywhere | MUST-AVOID | Compiler-enforced |
| 40 | Overusing `js:` interop | SHOULD-AVOID | Documented-only |
| 41 | `cell` when pure works | SHOULD-AVOID | Documented-only |
| 42 | `fn` as parameter name | MUST-AVOID | Compiler-enforced |
| 43 | `assoc` for shallow copy | MUST-AVOID | Documented-only |
| 44 | `(const ...)` in `for-of` | MUST-AVOID | Compiler-enforced |
| 45 | `((param))` in class methods | MUST-AVOID | Documented-only |
| 46 | `=` for assignment in classes | MUST-AVOID | Documented-only |
| 47 | Method call on a parenthesized expression | MUST-AVOID | Compiler / Linted (`no-method-on-expression`) |

**Enforcement** (verified against `lykn lint`'s `registry()` + the compiler,
arc05 slice04; ID-47 added arc15): **6 compiler-enforced** (ID-10/13/28 `var`,
ID-39 untyped param, ID-42 reserved-word param, ID-44 `const` loop binding),
**14 linted** (a live `lykn lint` rule), **25 documented-only** (the guide is
the guardrail), and **2 split** — ID-38 (declaration forms compiler-enforced;
operators linted) and ID-47 (method-on-expression: compiler-enforced *and*
linted via `no-method-on-expression`, arc15 slice02).
The former blanket "ELIMINATED BY LANGUAGE DESIGN" was accurate as a
*mechanical* guarantee for only a few — most "eliminated" entries are in
fact linted or documented-only.

---

## Related Guidelines

- **Core Idioms**: See `01-core-idioms.md` for positive patterns behind
  ID-01, 03, 11, 28, 29, 33
- **API Design**: See `02-api-design.md` for ID-24, 25, 26, 27
- **Error Handling**: See `03-error-handling.md` for ID-18-22, 24, 36
- **Values & References**: See `04-values-references.md` for ID-14-16, 35
- **Type Discipline**: See `05-type-discipline.md` for ID-02, 04, 05, 06
- **Functions & Closures**: See `06-functions-closures.md` for
  ID-07-10, 12, 13
- **Async & Concurrency**: See `07-async-concurrency.md` for ID-18-23
- **Performance**: See `08-performance.md` for ID-17, 34
- **Surface Forms Reference**: See `00-lykn-surface-forms.md` for
  the complete surface vocabulary
