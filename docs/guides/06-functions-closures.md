# Functions & Closures

The heart of lykn composition. Covers function forms (`func`, `fn`,
`lambda`), closure mechanics, scope, higher-order functions, threading,
saved composition, partial application, generators,
and pure function discipline. lykn eliminates `this` from the surface
language entirely, removing an entire category of JavaScript bugs.

Target environment: **Deno**, **ESM-only**, **`deno lint` + `deno fmt`** on compiled
output, lykn/surface syntax throughout.

---

## ID-01: `func` for Named Module-Level Functions

**Strength**: SHOULD

**Summary**: Use `func` for named, module-level functions. `func`
provides type annotations, contracts, and multi-clause dispatch.

For an ordinary function put the bare name after `func`. Write
`(func parse-config :args (:string raw) …)`. The call is
`(parse-config raw)`. Putting that list in the definition would
declare a type parameter called `raw`. Value parameters go in `:args`.

```lykn
;; Good — named function with types
(exports parse-config)

(func parse-config
  :args (:string raw)
  :returns :object
  :body (JSON:parse raw))

;; Good — zero-arg shorthand (last expression is returned)
(func generate-id
  (crypto:randomUUID))

;; Good — multi-expression body
(func parse-line
  :args (:string line)
  :returns :array
  :body
  (bind parts (line:split "="))
  (bind key (-> (get parts 0) (:trim)))
  (bind val (-> (parts:slice 1) (:join "=")))
  #a(key (val:trim)))
```

For a missing `:returns` contract, the compiler can suggest a type proved
from the definition. See [the CLI guide](15-lykn-cli.md#fill-in-a-missing-return-annotation).
It can follow immutable local bindings and agreeing branches, including
local constructors with concrete type arguments and simple typed closures.
The tool never derives parameter names or types from later calls.

### Preserve a type across a call

Use a local named generic function when two positions must have the
same type and callers can choose that type independently.

An exact function type uses `:->` followed by the input list and result.
`(:function (inputs...) result)` is an equal spelling. Bare `:function`
promises callability alone. Named declarations retain `:returns`, and
`->` remains the value-threading form.

```lykn
(func (identity A) :args (:A value) :returns :A :body value)
(bind :number grams (identity 42))
(bind :string label (identity "tea"))
(bind (:-> (:number) :number) copy-weight identity)
(console:log (copy-weight grams) label)
```

The type variable belongs to this definition. The compiler checks the
body before considering calls. Returning a constant `42` would violate
the promise for a string even if no caller ever passed a string.
Repeated `:any` annotations don't express this relationship.

Call the generic name directly to choose a fresh instance. When storing
it, supply one complete function type as above. Calling `copy-weight`
with a string is an error. An untyped `(bind saved identity)` can't
defer the choice to a later use.

An ordinary `func` supports runtime checks on concrete parameter and
return types, `:pre`/`:post` contracts and multi-clause dispatch.
For the generic form use a single synchronous top-level definition
with fixed positional parameters and an explicit result. For imported
helpers, use the source-backed route described below. Type parameters
are erased during compilation.

For exported `func` declarations included in native CLI TypeScript output,
compiler-chosen labels describe `_` and anonymous destructured parameter slots.
They preserve each argument's position and type without creating source
bindings. The declarations describe supported default and rest inputs; runtime
guards keep their existing source behavior. `_value` remains an ordinary name.

**See also**: `01-core-idioms.md` ID-09

### Verified imported helpers

A fixed synchronous helper can return an imported applied owner. The
resolved-module compiler checks its explicitly typed source body, including
both branches of a total conditional. The supported leaves are parameter
references and exact literals in qualified constructors. Calls to unchecked
helpers, mutation, ambient reads and arbitrary control flow are outside this
proof profile.

Use direct calls with arguments whose types the compiler can establish.
Native checking rejects arguments that depend solely on removable checks,
even when compiling with assertions enabled.

Import aliases and forwarding preserve the defining callable. Each call
still checks its arguments and establishes its own type application. A
callable declaration alone supplies no proof of the returned value. Follow
`helper.lykn`, `shop.lykn` and `counter.lykn` in
`examples/surface/imported-receipts` to see the actual call and match.

### Keep a callback's input and output related

Use a function type in the parameter list when the result depends on
what the callback returns. A bare `:function` cannot express this.
The exact type `(:-> (:A) :B)` also accepts the spelling
`(:function (:A) :B)`.

```lykn
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))

(func (map-result A B E)
  :args ((:Result :A :E) result
         (:-> (:A) :B) transform)
  :returns (:Result :B :E)
  :body
  (match result
    ((Result:Ok value) (Result:Ok (transform value)))
    ((Result:Err problem) (Result:Err problem))))

(bind (:Result :number :string) reading (Result:Err "offline"))
(bind (:Result :string :string) label
  (-> reading
    (map-result (fn (:number grams) (template grams " g")))))

(console:log
  (match label
    ((Result:Ok text) text)
    ((Result:Err problem) problem)))
```

The callback changes the success type from number to string.
The error stays a string. The compiler checks the input against
`A` even when the result is an error and the callback never runs.
Keep each handler's effects in its own arm. A callback signature
doesn't guarantee purity or validate data supplied by JavaScript.

See [the complete pipeline](../../examples/surface/result-pipeline.lykn)
for explicit error conversion, sequencing and a fold to a common result.

### Function-tail try and settled results

Function result tails may use `try`: the selected try/catch branch's final
value is returned after cleanup. In such a clause, all outgoing explicit and
implicit returns, including early prefix returns, receive its return-type and
postcondition checks after user finalizers settle. The return operand runs once
inside its original catch scope. Type checking precedes the postcondition;
uncaught throws and cancelled returns do not run normal-exit checks.

Postconditions retain body-local capture and temporal dead zones. An early
return before a referenced local is initialized can therefore throw
`ReferenceError`. Async functions keep source `await` placement: a raw returned
Promise is checked as the source operand before normal async adoption, while an
explicit awaited operand is resolved before cleanup and checks. An awaited
postcondition remains inside the same async function.

### Compiler-generated helper names

The native compiler may add private locals while lowering functions, contracts,
matches, generators, and threading forms. It reserves names across the complete
analyzed unit before choosing those locals, including typed and destructured
parameter names. Generated locals therefore stay out of source bindings and
public parameter labels.

Native threading also treats a keyword used as an executable step head as a
computed member name. The name census reserves that keyword before allocating
threading temporaries, whether the step uses bare form (`:child[index]`) or
call form (`(:child[index])`). For raw threading lists, this applies only to
the recognized `->`, `->>`, `some->`, and `some->>` forms. Tagged bare steps
remain ordinary expressions when they contain a list; a genuine raw thread
nested inside that expression is still visited. Keywords and strings used as
ordinary data, as an initial value, or as a call argument do not reserve a
member name. This occupancy check preserves the existing emitted member
spelling; it does not resolve source bindings or provide general macro hygiene.

The Rust `emitter::emit` API owns a complete analyzed unit and protects names
from every form in it. `emitter::forms::emit_form` protects the one supplied
form; it cannot account for later sibling forms. Callers lowering related
forms should use unit emission. The lower-level raw kernel code generator writes
the supplied kernel names literally and does not provide source-level name
hygiene. This boundary does not rewrite user bindings or promise general macro
hygiene.

The public JavaScript compiler also protects its statically generated locals
across a complete Source input, including names revealed at existing macro
expansion points. Its one-form expansion and direct classifier builders can
account only for the form or ordinary-name arguments they receive; use the
whole-unit entry when later sibling forms matter. This protection does not
rename source bindings, reserve a user prefix, or discover names produced by
arbitrary evaluation. The existing macro `gensym` API and its counter behavior
remain unchanged. Exact Source binding identity and full macro hygiene are
separate compiler work.

---

## ID-02: `fn` for Callbacks and Inline Functions

**Strength**: SHOULD

**Summary**: Use `fn` (or `lambda`) for inline callbacks. `fn` produces
typed arrow functions.

```lykn
;; Good — concise, typed
(bind doubled (items:map (fn (:number x) (* x 2))))
(bind adults (users:filter (fn (:any u) (>= u:age 18))))

;; Good — zero-arg
(bind timestamp (fn () (Date:now)))

;; Good — :any for untyped
(bind identity (fn (:any x) x))
```

**`fn` constraints**: No own `this`, cannot be used with `new`. For
untyped kernel-level arrows (no type checks), use the kernel `=>` form.

In public callable parameter lists, `_` consumes its argument without creating
a source binding; `_value` remains an ordinary parameter name. The body may
still resolve `_` to an enclosing or global value. Defaults keep their usual
timing: a generator's parameter defaults run when it is called, while its body
starts when iteration advances.

**See also**: `01-core-idioms.md` ID-09

---

## ID-02a: Destructured Parameters — Named Params Pattern

**Strength**: SHOULD (for 3+ related params from the same source)

**Summary**: `func` and `fn` accept destructured parameters — an
`(object ...)` or `(array ...)` pattern in `:args` position with
per-field type annotations. This is the idiomatic way to implement
named/keyword parameters in lykn.

### Idiom 1: Named parameters via destructured `func` args

**The pattern**: A function accepts a single object with typed
fields instead of positional parameters. The caller uses `obj`
with keyword syntax.

```lykn
;; IDIOMATIC — named params with per-field types
(func connect
  :args ((object :string host
                 :number port
                 (default :boolean ssl true)))
  :body (open-connection host port ssl))

;; Caller — self-documenting, order-independent
(connect (obj :host "localhost" :port 5432))
(connect (obj :host "db.prod.internal" :port 5432 :ssl true))
```

**Why it's idiomatic**: The lykn caller side is `(obj :host "localhost"
:port 5432)` — keyword-value pairs that read like a config. The
function definition names and types each field. The JS output is
clean destructured params. No runtime overhead. Per-field type
safety. Self-documenting call sites.

**Contrast with positional params** (less idiomatic for 3+ params):

```lykn
;; LESS IDIOMATIC — positional, hard to read at call site
(func connect
  :args (:string host :number port :boolean ssl)
  :body (open-connection host port ssl))

(connect "localhost" 5432 true)  ;; what's true? ssl? verbose?
```

**Contrast with pre-DD-25 workaround** (type safety gap):

```lykn
;; PRE-DD-25 — type safety gap at the boundary
(func connect
  :args (:object opts)
  :body
  (bind (object host port ssl) opts)  ;; no per-field type checks!
  (open-connection host port ssl))
```

**When to use named params**: 3+ parameters, optional/defaulted
fields, config-style interfaces, any function where the caller
benefits from labeled arguments.

**When to keep positional**: 1–2 params with obvious meaning
(e.g., `(func add :args (:number a :number b) ...)`), callbacks
where brevity matters.

### Idiom 2: Handler/callback destructuring

**The pattern**: Event handlers and callbacks destructure their
argument to extract the fields they need, with type annotations
on each.

```lykn
;; IDIOMATIC — destructure the request, type each field
(func handle-login
  :args ((object :string method :string url :any body) :any res)
  :returns :void
  :body
  (if (= method "POST")
    (authenticate body res)
    (res:status 405)))

;; IDIOMATIC — DOM event handler
(button:add-event-listener "click"
  (fn ((object :string type :any target :boolean shift-key))
    (if shift-key
      (handle-shift-click target)
      (handle-click target))))
```

**Contrast with `:any` param + body access**:

```lykn
;; LESS IDIOMATIC — no type info, field access scattered through body
(func handle-login
  :args (:any req :any res)
  :body
  (if (= req:method "POST")
    (authenticate req:body res)
    (res:status 405)))
```

**Why destructuring is better**: Fields used by the function are
declared upfront in the param list — visible, typed, documented.
The body doesn't need colon-access chains into an opaque `:any`
parameter. A reader can see at a glance what the function uses
from its argument.

### Idiom 3: Component/widget props

**The pattern**: UI components receive typed props via
destructured params. Especially natural with `fn` for inline
component definitions.

```lykn
;; IDIOMATIC — typed props in fn
(bind UserCard
  (fn ((object :string name :string email :number age))
    (template
      "<div class='card'>"
      "<h2>" name "</h2>"
      "<p>" email " — age " age "</p>"
      "</div>")))

;; Usage
(UserCard (obj :name "Duncan" :email "d@example.com" :age 42))
```

**Contrast**: Without DD-25, you'd take `:any props` and access
`props:name`, `props:email`, `props:age` throughout the body —
losing both type checking and the upfront declaration of which
props the component uses.

### Idiom 4: Multi-clause structural dispatch

**The pattern**: Different clauses handle different *shapes* of
input — one accepts an object, another accepts a string. The
dispatch type is implicit from the destructuring pattern.

```lykn
;; IDIOMATIC — structural dispatch via destructuring
(func process-input
  (:args ((object :string name :string email) :string action)
   :returns :string
   :body (template name " (" email ") — " action))

  (:args (:string raw-input :string action)
   :returns :string
   :body (template raw-input " — " action)))

;; Caller
(process-input (obj :name "Alice" :email "a@b.com") "signup")
(process-input "raw data" "import")
```

**How it works**: Clause 1 dispatches on `:object` at position 0.
Clause 2 dispatches on `:string` at position 0. No overlap. The
reader sees the function accepts either a user object or a raw
string — two calling conventions, one function name.

Note: two clauses that both destructure objects at the same
position DO overlap (both match `:object`) — this is a compile
error. Structural dispatch is on the outer type, not on internal
field shapes.

### Idiom 5: `fn` in pipelines with destructured items

**The pattern**: Threading macros processing collections of
objects, where the `fn` destructures each item.

```lykn
;; IDIOMATIC — destructure each item in the pipeline
(->> users
  (filter (fn ((object :boolean active)) active))
  (map (fn ((object :string name :number age))
    (obj :display-name (string:to-upper-case name)
         :birth-year (- 2026 age)))))
```

**Contrast with `:any` + colon access**:

```lykn
;; LESS IDIOMATIC — opaque items, scattered access
(->> users
  (filter (fn (:any u) u:active))
  (map (fn (:any u)
    (obj :display-name (string:to-upper-case u:name)
         :birth-year (- 2026 u:age)))))
```

**When each style wins**: For simple single-field access
(`u:active`), the `:any` style is fine — the access is trivial
and type checking adds little value. For multi-field access where
the body uses 2+ fields, destructuring wins because it documents
what the function needs and checks the types at the boundary.

### Best practices

**Prefer destructured params for 3+ fields**: When a function takes
3 or more related parameters from the same source (user data, config,
request fields), prefer a single destructured object param over
multiple positional params. The call site becomes self-documenting.

**Type every field, even in destructured params**: `:any` is the
explicit opt-out. Don't use it reflexively — type as specifically as
you can. The type checks fire in dev mode and catch bugs at the
boundary. A field typed `:any` in a destructured param is a field
without a safety net.

**Destructure in the param list, not the body**: Pre-DD-25, the
pattern was:

```lykn
(func f :args (:object opts) :body (bind (object x y) opts) ...)
```

Post-DD-25, prefer:

```lykn
(func f :args ((object :string x :number y)) :body ...)
```

The param-list version is shorter, documents the interface in the
signature, and gets per-field type checks. The body version loses
type safety and buries the interface.

**Use `:any` for interop boundaries, types for domain code**: When
destructuring a JS library response (Express `req`, DOM event,
fetch response), `:any` fields are acceptable — you don't control
the shape. When destructuring your own domain objects, type every
field.

```lykn
;; Interop: :any is fine — we don't control Express's types
(func handle
  :args ((object :any method :any url :any body) :any res)
  :body ...)

;; Domain: type everything — we control this shape
(func process-order
  :args ((object :string id :number total :boolean paid))
  :body ...)
```

---

### Store one exact callback signature

Use `(:-> (input-types...) result-type)` when a local binding
needs one fixed signature. The input list comes first and the result
type follows it. An unannotated alias retains the proved signature.
Here the callback captures the immutable finite scalar 2.

`(:function (input-types...) result-type)` is an equal spelling.
Existing annotations need no migration. A bare `:function` promises
only callability. The threading form `->` and the named declaration's
`:returns` keep their usual meanings.

```lykn
(func stored-results :args () :returns :array :body
  (bind by-two 2)
  (bind (:-> (:number) :number) add-two
    (fn (:number value) (+ value by-two)))
  (bind add-two-again add-two)
  (bind (:function (:number) :string) describe
    (fn (:number value) (template value " g")))
  (array (add-two 40) (add-two-again 40) (describe (add-two 40))))

(bind results (stored-results))
(console:log (JSON:stringify results))  ;; [42,42,"42 g"]
results
```

Run [the complete lesson](../../examples/surface/stored-functions.lykn)
with `lykn run examples/surface/stored-functions.lykn`. Calling
`(add-two-again "tea")` instead is a compile-time error. A function
returning `:string` cannot use a proved numeric stored-call result
directly. Use `(String (add-two 40))` to convert it explicitly.

A bare `:function` only describes callability. An alias cannot restore
the exact proof from `:any` or a broad function. An arbitrary numeric
offset can be infinite, so the
finite-offset argument above does not establish safety for every
addition. Unknown host results and ordinary non-slot returns retain
their existing checks. Runtime checks may be stripped. A factory
returning `:function` remains callable, with no inferred exact
returned signature. Named generic identity can choose a fresh type
at each direct call; storing it requires one complete signature
(see ID-01).

---

## ID-03: No `this` in Surface Code — Callback Safety for Free

**Status**: ELIMINATED BY LANGUAGE DESIGN

**Summary**: In JavaScript, using an ordinary function as a callback
loses `this` in strict mode — one of the most common JS bugs.

lykn eliminates this entirely: `this` does not exist in the surface
language. `fn` produces arrow functions that inherit `this` from the
enclosing scope automatically. There is no "loses `this`" bug to worry
about. When you need `this` (e.g., in class methods), use the kernel
`class` form where `this` is available.

---

## ID-04: Method Syntax in Classes

**Strength**: SHOULD

**Summary**: `class` bodies expand surface forms (DD-27). `bind`
produces `const`, `=` is equality (`===`), `set!` does property
mutation, threading macros work, and all other surface forms expand
normally inside methods, constructors, getters, and setters.

Use `assign` for `this`-property assignment in constructors:

```lykn
(class Dog (Animal)
  (constructor (name breed)
    (super name)
    (assign this:breed breed))

  (speak ()
    (bind greeting (template this:name " says woof"))
    (if (= this:breed "poodle")
      (return (template greeting " (fancy)"))
      (return greeting)))

  (fetch-toy (toy-name)
    (return (template this:name " fetches " toy-name))))
```

**Key forms inside class bodies**:

- `assign` — `this`-property assignment, class body only (compile error elsewhere)
- `bind` → `const` — immutable binding
- `=` → `===` — equality (not assignment)
- `set!` → property mutation (`obj.prop = value`)
- All surface forms (`obj`, threading macros, `match`, etc.) work

**Rationale**: `class` is available in lykn but de-emphasized. Prefer
`type` + `func` for data and operations. Use `class` when you need
`instanceof`, shared prototype methods, `Symbol:iterator`, or JS API
interop.

**See also**: `02-api-design.md` ID-28

---

## ID-05: Generator Functions for Lazy Sequences

**Strength**: SHOULD

**Summary**: Use `genfunc` (surface) for typed generators with
`:yields` runtime checks, or the kernel `function*` form when you
don't need per-yield type checking.

```lykn
;; PREFERRED — surface genfunc with typed yields
(genfunc naturals
  :yields :number
  :body
  (let n 0)
  (while true
    (yield n)
    (+= n 1)))

;; PREFERRED — typed lazy transformation
(genfunc lazy-map
  :args (:any iterable :function f)
  :yields :any
  :body
  (for-of x iterable (yield (f x))))

;; PREFERRED — typed lazy filter
(genfunc lazy-filter
  :args (:any iterable :function pred)
  :yields :any
  :body
  (for-of x iterable
    (if (pred x) (yield x))))
```

When you need per-yield type checking:

```lykn
;; :yields :number — each yield is runtime-checked in dev mode
(genfunc range
  :args (:number start :number end)
  :yields :number
  :body
  (for (let i start) (< i end) (+= i 1)
    (yield i)))
```

Anonymous generators via `genfn`:

```lykn
(bind gen (genfn (:number n)
  :yields :number
  (for (let i 0) (< i n) (+= i 1)
    (yield i))))
```

Kernel `function*` is still available when you don't need type
annotations — reach it in surface via the `(kernel:function* …)` escape
(a bare `function*` is a compile error in surface):

```lykn
(kernel:function* simple () (yield 1) (yield 2) (yield 3))
```

**Key rules**: `yield` cannot appear inside nested callbacks —
use `for-of` inside the generator. `yield*` delegates to another
iterable and is not type-checked (the delegated generator handles
its own checks). Async generators: `(async (genfunc ...))`.

**See also**: `02-api-design.md` ID-20, ID-21

---

## ID-06: Closures Capture Variables, Not Values

**Strength**: MUST

**Summary**: A closure holds a live reference to the variable's binding.
It sees the current value, not a snapshot at creation time.

```lykn
;; Closures see the current value of closed-over bindings
(func make-counter
  (bind count (cell 0))
  (obj
    :increment (fn () (swap! count (fn (:number n) (+ n 1))) (express count))
    :get (fn () (express count))))

(bind c (make-counter))
((get c :increment))   ;; 1
((get c :increment))   ;; 2
((get c :get))          ;; 2
```

**In lykn**: Because `bind` is immutable, the "stale closure" problem
is reduced. Closures over `bind` values always see the value at
creation time (it cannot change). Closures over `cell` values see the
current `.value` — this is explicit and expected.

**Rationale**: Understanding that closures hold bindings, not values,
prevents an entire category of bugs. lykn's immutable-by-default
design means most closures close over fixed values; only `cell`
closures have mutable state.

---

## ID-07: No `var`-in-Loop Bug — `for-of` Is Always Immutable

**Status**: ELIMINATED BY LANGUAGE DESIGN

**Summary**: In JavaScript, `var` shares one binding across all loop
iterations, causing closures to see the final value. `let` creates a
fresh binding per iteration.

lykn eliminates this entirely: `var` does not exist, and `for-of`
always creates an immutable binding per iteration. The classic
closure-in-loop bug cannot occur.

---

## ID-08: `cell` for Encapsulated Mutable State

**Strength**: SHOULD

**Summary**: Use `cell` inside functions to create encapsulated mutable
state. This replaces the JS pattern of closures over `let` variables.

```lykn
;; Good — cell for private mutable state
(func create-counter
  :args (:number initial)
  :returns :object
  :body
  (bind count (cell initial))
  (obj
    :increment (fn () (swap! count (fn (:number n) (+ n 1))) (express count))
    :decrement (fn () (swap! count (fn (:number n) (- n 1))) (express count))
    :reset (fn () (reset! count initial))
    :value (fn () (express count))))
```

**Key insight**: Multiple closures returned from the same invocation
share the same `cell`. Different invocations produce independent cells.

**Rationale**: `cell` makes mutable state explicit — every read is
`express`, every write is `swap!` or `reset!`. This is more visible
than JS's `let` inside a closure where mutation happens via `=`.

---

## ID-09: Factory Functions That Return Closures

**Strength**: SHOULD

**Summary**: Use factory functions to create specialized closures with
captured configuration.

```lykn
;; Good — factory captures configuration
(import "@lykn/consl" consl)

(func create-logger
  :args (:string prefix)
  :returns :function
  :body
  (bind logger (fn (:string message)
    (consl:log (template "[" prefix "] " message))))
  logger)

(bind db-log (create-logger "DB"))
(bind api-log (create-logger "API"))
(db-log "Connected")   ;; [DB] Connected
(api-log "Request")    ;; [API] Request

;; Good — factory for specialization
(func create-multiplier
  :args (:number factor)
  :returns :function
  :body
  (bind multiplier (fn (:number x) (* x factor)))
  multiplier)

(bind double (create-multiplier 2))
(bind triple (create-multiplier 3))
(-> #a(1 2 3) (:map double))  ;; [2, 4, 6]
```

> **Returning a closure:** end the factory body in a value-producing form.
> `fn` and `lambda` produce function values, so a `:returns :function` body may
> end in a direct typed closure. Binding the closure and returning it by name is
> still useful when the local name improves readability or is referenced more
> than once.

---

### Return one exact signature

A local factory can promise `(:-> (:number) :number)` as its
result. The returned closure must prove that signature. Plain bindings,
exact bindings and aliases retain it.

```lykn
(func make-step :args () :returns (:-> (:number) :number) :body
  (bind by 2)
  (fn (:number n) (+ n by)))
(bind step (make-step))
(bind saved step)
(console:log (step 40) (saved 3))  ;; 42 5
```

The local 2 is finite. An arbitrary `:number` offset can be infinite,
and a runtime finite check supplies no static refinement. A broad
`:function` return remains useful for stateful closures without promising
an exact signature.

Generic factories check their bodies for the declared type parameter.
Each call fixes a separate instance, and the stored closure keeps it.
Captured number, string and boolean values have stable scalar evidence.
Mutable objects, including aliases to them, do not supply the required capture
lifetime proof.
See the [runnable lesson](../../examples/surface/returned-closures.lykn).

## ID-10: Beware Closing over `cell` — It Reflects Current State

**Strength**: SHOULD

**Summary**: Because `cell` holds mutable state, closures that read a
cell always reflect its current value, not the value at closure
creation time.

```lykn
;; cell closures always see the current value
(bind url (cell "/api/v1"))

;; This closure will fetch whatever url currently is
(bind handler (fn () (fetch (express url))))

(reset! url "/api/v2")
(handler)   ;; fetches /api/v2, not /api/v1

;; Good — capture at a specific point by binding to a new name
(bind captured-url (express url))
(bind handler2 (fn () (fetch captured-url)))
;; handler2 always fetches what url was at capture time
```

**Rationale**: This is the lykn equivalent of the "stale closure"
problem. Because `bind` is immutable, capturing a `bind` value freezes
it. But reading a `cell` via `express` always returns the current
value. To freeze a cell's value, copy it to a `bind` first.

---

## ID-11: Block Scope — `bind` Is Always Block-Scoped

**Status**: ELIMINATED BY LANGUAGE DESIGN

**Summary**: In JavaScript, `var` is function-scoped and leaks out of
blocks. `const` and `let` are block-scoped.

lykn eliminates this: `bind` always produces `const`, which is block-
scoped. There is no `var` in lykn. No scope leakage can occur.

---

## ID-12: Initialize Bindings Before Use

**Strength**: SHOULD

**Summary**: In JavaScript, `let` and `const` have a Temporal Dead Zone
between scope entry and declaration, while `var` hoists to `undefined`.

`bind` produces an immutable binding, and the temporal dead zone
still exists. Define a binding before reading it. A closure can refer
to a later binding, but calling it before that binding is initialized
can throw. Initialization order and invocation order both matter.

---

## ID-13: Define Functions Before Use for Readability

**Strength**: SHOULD

**Summary**: Unlike JS `function` declarations, `func` compiles to a
`function` declaration that IS hoisted. But lykn convention is to
define functions before their use site for readability.

```lykn
;; Good — define before use
(func parse-line :args (:string line) :returns :array :body
  (bind parts (line:split "="))
  #a((get parts 0) (-> (parts:slice 1) (:join "="))))

(func parse-config :args (:string raw) :returns :array :body
  (bind lines (raw:split "\n"))
  (lines:map parse-line))
```

**Rationale**: Top-down code organization (public API first, helpers
below) works because `func` emits hoisted `function` declarations.
But defining before use is the recommended style for clarity.

---

## ID-14: Shadowing — Inner Bindings Mask Outer Ones

**Strength**: SHOULD

**Summary**: An inner `bind` can shadow an outer one of the same name.
The inner binding hides the outer within its scope.

```lykn
(import "@lykn/consl" consl)

(bind x "outer")
(block
  (bind x "inner")
  (consl:log x))    ;; "inner"
(consl:log x)       ;; "outer" — unaffected
```

**Caution**: Accidental shadowing can cause bugs when a developer
believes they are reading an outer value but are seeing an inner one.

---

## ID-15: Module Scope — Each File Has Its Own Scope

**Strength**: SHOULD

**Summary**: Module-level bindings are private by default. Nothing is
global unless explicitly exported.

```lykn
;; module-a.lykn
(bind SECRET "hidden")
(exports get-secret)

(func get-secret :returns :string :body SECRET)

;; module-b.lykn
(import "./module-a.js" (get-secret))
(get-secret)   ;; "hidden"
;; SECRET is not accessible — not exported
```

---

## ID-16: No `this` Rules — `this` Does Not Exist in Surface lykn

**Status**: ELIMINATED BY LANGUAGE DESIGN

**Summary**: In JavaScript, `this` has four binding rules (default,
implicit, explicit, `new`) determined at call time — one of the most
complex and bug-prone aspects of the language.

lykn eliminates `this` from the surface language entirely. State is
managed through `cell` containers, `func` parameters, or `type`
constructors. When JS interop requires `this` (class methods), use the
kernel `class` form.

---

## ID-17: No `this` Inheritance Issues

**Status**: ELIMINATED BY LANGUAGE DESIGN

**Summary**: Arrow functions inherit `this` in JS. `fn` in lykn also
produces arrow functions, but since `this` doesn't exist in surface
lykn, the inheritance is irrelevant for surface code.

---

## ID-18: Preserve Host Method Receivers

**Strength**: SHOULD

**Summary**: Surface functions have no `this`. A JavaScript method
can still require its receiver. Keep the receiver in the call or wrap
the method call in a function that retains it.

---

## ID-19: Lexical Capture and Host Binding

**Strength**: SHOULD

**Summary**: Surface functions use lexical capture. For a host method,
call it on its receiver inside an explicit closure. JavaScript interop
can also use `js:bind` when a bound method is required.

---

## ID-20: Prefer `:map`, `:filter`, `:reduce` for Transformations

**Strength**: SHOULD

**Summary**: Use functional array methods when building a new value
from an existing array.

```lykn
;; Good — :map for transformation
(bind names (users:map (fn (:any u) u:name)))

;; Good — :filter for selection
(bind active (users:filter (fn (:any u) u:active)))

;; Good — :reduce for aggregation
(bind total (prices:reduce (fn (:number sum :number p) (+ sum p)) 0))

;; Good — chaining
(bind active-emails
  (-> users
    (:filter (fn (:any u) u:active))
    (:map (fn (:any u) u:email))))
```

**Always provide an initial value for `:reduce`** — without it, an
empty array throws `TypeError`.

**Rationale**: Array methods express intent (transform, select,
aggregate) more clearly than imperative loops. They return new arrays
without mutating the original. Use them for building values; use
`for-of` for side effects.

---

## ID-21: Use `:find` / `:findIndex` for Single-Element Search

**Strength**: SHOULD

**Summary**: Use predicate-based search methods instead of filtering
and taking the first element.

```lykn
;; Good — :find returns first match or undefined
(bind admin (users:find (fn (:any u) (= u:role "admin"))))

;; Good — :findIndex returns index or -1
(bind idx (items:findIndex (fn (:any item) (= item:id target-id))))

;; Good — :findLast for reverse search (ES2023)
(bind last-error (logs:findLast (fn (:any entry) (= entry:level "error"))))
```

---

## ID-22: Use `:some` / `:every` for Boolean Checks

**Strength**: SHOULD

**Summary**: Use `:some` for "does any match?" and `:every` for "do
all match?" Both short-circuit.

```lykn
(bind has-errors (results:some (fn (:any r) (= r:status "error"))))
(bind all-valid (inputs:every (fn (:any input) (> input:length 0))))
```

---

## ID-23: Use `:flatMap` for Map-Then-Flatten

**Strength**: SHOULD

**Summary**: `:flatMap` maps each element to zero or more elements and
flattens one level.

```lykn
;; Filter + transform in one step
(bind fulfilled-values
  (results:flatMap (fn (:any r)
    (if (= r:status "fulfilled") #a(r:value) #a()))))

;; One-to-many expansion
(bind all-tags (posts:flatMap (fn (:any post) post:tags)))
```

---

## ID-24: Use `for-of` for Side Effects and Control Flow

**Strength**: SHOULD

**Summary**: Use `for-of` when you need `break`, `continue`, `await`,
or when the primary purpose is side effects.

```lykn
;; Good — for-of with break
(for-of item items
  (if item:done (break))
  (process item))

;; Good — for-of with sequential await
(for-of url urls
  (bind data (await (-> (fetch url) (:then (fn (:any r) (r:json))))))
  (await (save data)))

;; Good — for-of for side effects
(import "@lykn/consl" consl)

(for-of user users
  (consl:log user:name))
```

| Use case | Preferred |
|----------|-----------|
| Transform → new array | `:map` |
| Select subset | `:filter` |
| Aggregate → single value | `:reduce` |
| Side effects | `for-of` |
| `break` / `continue` | `for-of` |
| Sequential `await` | `for-of` |

**See also**: `01-core-idioms.md` ID-25

---

## ID-25: `->` for Immediate Evaluation

**Strength**: SHOULD

**Summary**: `->` evaluates a value through successive steps now.
Save a closure when the same steps will be applied to future values.

```lykn
(import "@lykn/consl" consl)

(bind name "  Hello World  ")
(bind result (-> name
  (:trim)
  (:to-lower-case)
  (:replace (regex "\\s+" "g") "-")))
(consl:log result)
```

The logged result is `hello-world`.

**Rationale**: Threading reads left to right in execution order and
expands to method calls or nested calls. A saved function can accept
a new input on each call.

**See also**: `00-lykn-surface-forms.md` Threading Macros

---

## ID-26: Closures for Partial Application

**Strength**: SHOULD

**Summary**: Use an explicit closure to fix arguments in any position.
Evaluate an expensive fixed expression outside the closure when it should
run once.

```lykn
(import "@lykn/consl" consl)
(func format-item :args (:string prefix :number count :boolean active)
  :returns :string :body (template prefix ":" count ":" active))
(bind with-prefix (fn (:number n :boolean active) (format-item "items" n active)))
(bind with-count (fn (:string prefix :boolean active) (format-item prefix 0 active)))
(bind with-status (fn (:string prefix :number n) (format-item prefix n false)))
(consl:log (with-prefix 3 true) (with-count "items" true) (with-status "items" 3))
```

These closures fix the first, middle and last argument respectively.
Reading a cell in the body observes its current value. Bind its scalar
value before creating the closure to retain a snapshot. An underscore
in a parameter list discards an argument and still consumes its position.

---

## ID-27: Threading and Saved Composition

**Strength**: SHOULD

**Summary**: Threading applies steps to a value. A local function can
compose stages for reuse. An explicit closure is often clearest for
one fixed sequence.

```lykn
(import "@lykn/consl" consl)
(bind user (obj :name "Duncan"))
(consl:log (-> user (get :name) (:to-upper-case))) ;; DUNCAN
(consl:log (some-> null (:to-upper-case)))        ;; null

(func (>>> A B C)
  :args ((:function (:A) :B) first (:function (:B) :C) second)
  :returns (:function (:A) :C)
  :body (fn (:A value) (second (first value))))
(bind (:function (:number) :number) add-two (fn (:number n) (+ n 2)))
(bind (:function (:number) :number) twice (fn (:number n) (* n 2)))
(bind saved (>>> add-two twice))
(bind explicit (fn (:number n) (-> n (add-two) (twice))))
(consl:log (saved 3) (saved 8) (explicit 3)) ;; 10 20 10
```

| Macro | Inserts at | Nil-safe | Use for |
|-------|-----------|----------|---------|
| `->` | First arg | No | Method chains, property access |
| `->>` | Last arg | No | Data-last function pipelines |
| `some->` | First arg | Yes | Safe property traversal |
| `some->>` | Last arg | Yes | Safe data pipelines |

The helper above is local lesson source. Its returned function retains
one proved scalar signature. `->` takes a value now, while `(>>> first
second)` returns a function for later. The order is first, then second.

For functions that return a Result or Option, `>=>` saves a function that
joins the wrapped results. `(>>= wrapped next)` takes a wrapped value and
the next function. In `(>=> first next)`, both arguments are functions.
For Result, `Ok` passes its payload on and `Err` skips the next stage.
For Option, `Some` passes its payload on and `None` skips it. Zero and
false can be payloads. Nil-safe threading checks `null` and `undefined`.

The local helper above checks a scalar signature. A bare `:function`
annotation checks callability without proving that the stages fit.
For checked composition, select the operators with a lexical import.
The compiler supplies these bindings and erases this import from the
output. A type declares its checked bind implementation with
`:implements`. The import and the declaration are both needed for
contextual selection.

```lykn
(import "@lykn/fp" ((alias >>> compose) >>= >=>))
(type (Option T)
  :constructors ((Some :T value) None)
  :implements ((>>= join-option)))
(func (join-option A B)
  :args ((:Option :A) option (:function (:A) (:Option :B)) next)
  :returns (:Option :B)
  :body (match option
    ((Option:Some value) (next value))
    (Option:None Option:None)))
(bind (:function (:number) (:Option :number)) lookup
  (fn (:number key) (if (= key 0) (Option:Some 0) Option:None)))
(bind (:function (:number) (:Option :string)) describe
  (fn (:number n) (Option:Some (String n))))
(bind (:function ((:Option :number)) (:Option :string)) lifted
  (fn ((:Option :number) option)
    (match option
      ((Option:Some n) (describe n))
      (Option:None Option:None))))
(bind ordinary (compose lookup lifted))
(bind contextual (>=> lookup describe))
(bind direct (>>= (lookup 0) describe))
(console:log (JSON:stringify direct)
             (JSON:stringify (ordinary 0))
             (JSON:stringify (contextual 1)))
```

Ordinary composition passes the entire result to `lifted`, which
matches both cases. Contextual composition uses the owner's checked
implementation to pass only the payload onward. The stages are captured
once and called later. `Some 0` still calls the next stage, and `None`
skips it. Selecting the operators does not change ordinary shifts outside
their lexical bindings.

The [named reader example](../../examples/surface/applied-named-readers.lykn)
compares `(>=> lookup check-count)`, which saves two stages for later,
with a named function that takes a key and uses
`(>>= (lookup key) check-count)`. The key's written type and the earlier
stage signatures let the compiler check the operation at the function
definition. The declared result checks the selected owner and its slots.
Both readers preserve missing fields and validation errors. The example
also compares their call order and the identity of the original cause.

The Option example also reuses an earlier scalar result after saving and
calling other readers. A saved composition runs its stages when called.
The compiler can retain evidence for a local owner with scalar fields across
unrelated work. Mutable referents and values passed to opaque calls may lose
that evidence and need a fresh checked construction.

Parameterise over the things that belong to the caller. Make concrete
the things that belong to the domain. The [retry application](../../examples/surface/applied-constructor-callback.lykn)
knows the count is numeric and carries a concrete `RetryError` in
`ConfigError`. Its local result types allow a constructor callback.
The [checked callback example](../../examples/surface/checked-constructor-callback.lykn)
also passes `ConfigError:InvalidRetries` to generic `map-error` directly
and through an exact function binding. The declaration supplies the
`RetryError` input and `ConfigError` result. The stored reference is the
same JavaScript function.
The [reusable configuration reader](../../examples/surface/applied-result-composition.lykn)
leaves the reason in `ConfigError E` to the caller. It uses a typed
function to supply both the path and the reason. A constructor with two
fields takes two arguments in declaration order. Use a closure when the
caller needs to supply one of them. A zero-field case is a value and
cannot be called as a function.

See [the Option application](../../examples/surface/applied-option-composition.lykn),
[the changing middle slot](../../examples/surface/applied-middle-slot.lykn),
and [saved composition](../../examples/surface/saved-composition.lykn)
for traces, explicit error conversion, partials and receiver wrappers.

For an imported owner, import its callable from the same checked source,
and use a resolved module manifest when checking and compiling the consumer.
The [imported example](../../examples/surface/imported-composition/README.md)
shows an ordinary callable alias alongside contextual selection.
An interface or a matching name alone cannot establish that relationship.
The lexical import provides no runtime package. Ordinary source imports
still carry their normal module cost.

---

## ID-28: Prefer Pure Functions

**Strength**: SHOULD

**Summary**: A pure function has no side effects and always returns the
same output for the same input. lykn's immutable-by-default design
naturally encourages purity.

```lykn
;; Good — pure: testable, composable, predictable
(func calculate-tax
  :args (:number price :number rate)
  :returns :number
  :body (* price rate))

(func format-currency
  :args (:number cents)
  :returns :string
  :body (template "$" (-> (/ cents 100) (:toFixed 2))))

;; Bad — reads external mutable state
;; (bind tax-rate (cell 0.08))
;; (func calculate-tax :args (:number price) :returns :number
;;   :body (* price (express tax-rate)))
```

**Rationale**: Pure functions are trivially testable (call and assert),
safely composable in `->` pipelines, and can be memoized or reordered.
lykn's `bind` (immutable) and `assoc`/`conj` (non-destructive updates)
make purity the path of least resistance.

---

## ID-29: Isolate Side Effects at the Edges

**Strength**: SHOULD

**Summary**: Push side effects (I/O, logging, mutation) to the boundary.
Keep the core logic pure.

```lykn
;; Good — pure core
(func process-data :args (:string raw) :returns :array :body
  (bind records (parse raw))
  (bind filtered (records:filter valid?))
  (filtered:map normalize))

;; Side effects at the edge
(import "@lykn/consl" consl)

(async (func main :returns :void :body
  (bind raw (await (Deno:readTextFile "data.csv")))
  (bind result (process-data raw))
  (await (Deno:writeTextFile "output.json" (JSON:stringify result)))
  (consl:log (template "Processed " result:length " records"))))
```

**Rationale**: The goal is not purity for its own sake but containment
— knowing exactly where the world changes. The pure core is trivially
testable; the side-effect edges are where integration tests focus.

---

## ID-30: Multi-Clause `func` for Overloaded Dispatch

**Strength**: SHOULD

**Summary**: `func` supports multi-clause dispatch on arity and types.
This replaces JS overloading patterns.

```lykn
;; Good — multi-clause: different behavior by arity/type
(import "@lykn/consl" consl)

(func greet
  (:args (:string name)
   :returns :string
   :body (template "Hello, " name "!"))
  (:args (:string greeting :string name)
   :returns :string
   :body (template greeting ", " name "!")))

(consl:log-lines #a((greet "world") (greet "Howdy" "world")))
```

The helper logs two entries, `Hello, world!` and `Howdy, world!`, while
the two literal calls still exercise one-argument and two-argument dispatch.

**Rationale**: Multi-clause dispatch replaces the JS pattern of
checking `arguments.length` or `typeof` inside the function body. Each
clause has its own type annotations and contracts. The compiler
generates the dispatch logic.

Multi-clause dispatch currently requires fixed simple-parameter arity: a
top-level simple parameter cannot have a default or rest marker in a function
with more than one clause. Put defaults/rest inside a destructured parameter
when that pattern fits the API, or use a single-clause function for an ordinary
default/rest parameter. Dispatch selection does not infer omitted-argument or
variadic behavior.

Generated declaration parameter labels do not change this rule: each fixed
overload retains its declared argument slots and types.

---

---

## Best Practices Summary

### Quick Reference Table

| ID | Pattern | Strength | Key Insight |
|----|---------|----------|-------------|
| 01 | `func` for named functions | SHOULD | Types, contracts, multi-clause |
| 02 | `fn` for callbacks | SHOULD | Typed arrow functions |
| 03 | No `this` in callbacks | ELIMINATED | No `this` in surface lykn |
| 04 | Method syntax in classes | SHOULD | Kernel form for JS interop |
| 05 | Generator functions | SHOULD | Lazy sequences, `yield*` |
| 06 | Closures capture variables | MUST | Live binding reference |
| 07 | No `var`-in-loop bug | ELIMINATED | `for-of` always immutable |
| 08 | `cell` for encapsulated state | SHOULD | Replaces closure-over-`let` |
| 09 | Factory functions | SHOULD | Configuration injection |
| 10 | `cell` closures reflect current state | SHOULD | Copy to `bind` to freeze |
| 11 | Block scope | ELIMINATED | `bind` is always block-scoped |
| 12 | No TDZ confusion | ELIMINATED | No `var`/`let` distinction |
| 13 | Define before use | SHOULD | `func` hoists, but convention is top-down |
| 14 | Shadowing | SHOULD | Inner masks outer |
| 15 | Module scope | SHOULD | Private by default |
| 16 | No `this` rules | ELIMINATED | `this` doesn't exist |
| 17 | No `this` inheritance | ELIMINATED | Arrow's `this` irrelevant |
| 18 | Preserve host receivers | SHOULD | Wrap receiver-dependent methods |
| 19 | Lexical capture | SHOULD | Bind host methods when interop requires it |
| 20 | `:map`/`:filter`/`:reduce` | SHOULD | Transform, select, aggregate |
| 21 | `:find`/`:findIndex` | SHOULD | Short-circuit search |
| 22 | `:some`/`:every` | SHOULD | Boolean aggregates |
| 23 | `:flatMap` | SHOULD | Map + flatten in one pass |
| 24 | `for-of` for control flow | SHOULD | `break`, `continue`, `await` |
| 25 | `->` for immediate evaluation | SHOULD | Thread the current value |
| 26 | Closures for partial application | SHOULD | Named, flexible |
| 27 | Threading and saved composition | SHOULD | Save a closure for reuse |
| 28 | Pure functions | SHOULD | Same input → same output |
| 29 | Side effects at edges | SHOULD | Pure core, I/O at boundaries |
| 30 | Multi-clause `func` | SHOULD | Overloaded dispatch |

---

## Related Guidelines

- **Core Idioms**: See `01-core-idioms.md` for `func` vs `fn` (ID-09),
  `for-of` (ID-25), threading (ID-04)
- **API Design**: See `02-api-design.md` for iterator protocol
  (ID-20-22), factory patterns (ID-11, ID-13)
- **Error Handling**: See `03-error-handling.md` for async error
  patterns, contracts at boundaries
- **Values & References**: See `04-values-references.md` for `cell`
  model (ID-20), `assoc`/`conj` (ID-14)
- **Type Discipline**: See `05-type-discipline.md` for type annotations,
  contracts, `match` dispatch
- **Surface Forms Reference**: See `00-lykn-surface-forms.md` for
  `func`, `fn`, `lambda`, `->`, `->>`, `some->`, `some->>`
