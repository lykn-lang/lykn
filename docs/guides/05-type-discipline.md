# Type Discipline

Discipline for writing type-safe lykn code. lykn's surface language has
built-in type annotations on all function boundaries — `:number`,
`:string`, `:boolean`, `:any`, etc. — which the compiler enforces at
runtime. Combined with `type` constructors, `match` for exhaustive
dispatch, and `:pre`/`:post` contracts, lykn provides a type discipline
that is stricter than JS+JSDoc without requiring TypeScript.

This guide covers lykn's type system, runtime type checking, coercion
traps (inherited from JS), number edge cases, and typed collections.

Target environment: **Deno**, **ESM-only**, **`deno lint` + `deno fmt`** on compiled
output, lykn/surface syntax throughout.

---

## ID-01: Every Function Parameter Must Have a Type Annotation

**Strength**: MUST (compiler-enforced)

**Summary**: In `func` and `fn`, every parameter requires a type
keyword. Use `:any` as the explicit opt-out.

```lykn
;; Good — all params typed
(func add
  :args (:number a :number b)
  :returns :number
  :body (+ a b))

;; Good — :any for genuinely untyped params
(func identity :args (:any x) :returns :any :body x)

;; Good — fn also requires types
(bind double (fn (:number x) (* x 2)))
```

**Supported type annotations**:

| Annotation | Runtime check |
|---|---|
| `:number` | `typeof !== "number" \|\| Number.isNaN(...)` |
| `:string` | `typeof !== "string"` |
| `:boolean` | `typeof !== "boolean"` |
| `:function` | `typeof !== "function"` |
| `:object` | `typeof !== "object" \|\| === null` |
| `:array` | `!Array.isArray(...)` |
| `:symbol` | `typeof !== "symbol"` |
| `:bigint` | `typeof !== "bigint"` |
| `:promise` | non-null object that is an instance of `Promise` |
| `:any` | No check |
| `:void` | Suppresses only the implicit final-expression return (`:returns` only) |

`:promise` checks for a non-null object satisfying `instanceof Promise`. A
thenable or an object with a `tag` property alone is not sufficient. This is a
constructor test, not a settlement check, and it does not read a `then`
property.

**Rationale**: lykn replaces JSDoc annotations with built-in type
keywords that the compiler enforces at runtime. Every function boundary
is type-checked — no silent coercion. Use `--strip-assertions` to
remove checks in production builds.

**See also**: `00-lykn-surface-forms.md` Functions

---

## ID-02: Use `:returns` to Declare Return Types

**Strength**: SHOULD

Declare the return type with a keyword such as `:returns :number`.
For a concrete ADT, name the declared family, for example `:returns :Reading`.
The field types belong in the ADT declaration. A list such as
`:returns (:Reading :number)` is rejected during compilation, including
when compiling with `--strip-assertions`.

A direct local function can use an applied return annotation for a
parameterized family declared in the same file. For `(type (Option T) ...)`,
write `:returns (:Option :number)` to check a single return expression
with that expected instance. The parameter or return annotation cannot
justify an applied type without checking the argument or return expression.

```lykn
(import "@lykn/consl" consl)
;; Good — return type checked
(func parse-port
  :args (:string input)
  :returns :number
  :body
  (bind port (Number input))
  (if (or (not (Number:isFinite port)) (< port 0) (> port 65535))
    (throw (new RangeError (template "Invalid port: " input))))
  port)

;; Good — :void for side-effect functions
(func log-message :args (:string msg) :returns :void
  :body (consl:log msg))

;; Good — :any when return type varies
(func find-user :args (:string id) :returns :any
  :body (users:get id))
```

For an ordinary function with `:returns :number`, checked output tests
the returned value when the function runs. A wrong value can compile
successfully and then raise a `TypeError` on the call. Stripping
assertions removes this runtime check.

---

## ID-03: Use `type` for Algebraic Data Types

**Strength**: SHOULD

**Summary**: `type` defines local owner namespaces with typed cases.
This is lykn's native algebraic data type — no JSDoc `@typedef`, no
`kind` discriminant, no `switch` boilerplate.

```lykn
;; Define variants with typed fields
(type Shape
  :constructors
  ((Circle :number radius)
   (Rect :number width :number height)
   (Triangle :number base :number height)))

;; Qualified constructors validate fields automatically
(Shape:Circle 5)
(Shape:Circle "no")  ;; A field type mismatch raises TypeError.
```

**Rationale**: `type` replaces the JS pattern of discriminated unions
with `kind` properties and JSDoc `@typedef`. The constructor validates
fields. Qualified patterns check the local owner and declared case; the
visible `tag` field alone does not establish family membership.

Constructors freeze each case before returning it. The tag and fields
are fixed in checked and stripped builds, including bare constructors.
The compiler rejects a direct field write it can trace to a local case.
A JavaScript caller using `Reflect.set` on a frozen field gets `false`.
Construct a replacement to update a value.

```lykn
(type Reading :constructors ((Sample :object measurement) Missing))
(bind scale (obj :grams 17))
(bind original (Reading:Sample scale))
(bind updated (Reading:Sample (obj :grams 23)))
(set! scale:grams 19)
(console:log original:measurement:grams updated:measurement:grams)
```

This prints `19 23`. Freezing the case preserves the reference to
`scale`. An alias can still change the ordinary object that it names.
Do not infer deep immutability or trust a foreign value from its tag.

A local generic owner such as `(type (Option T) :constructors ((Some :T value) None))`
uses the same rule for every application. Type arguments guide source
checking. At runtime all applications share one namespace and one
empty case per evaluated declaration.

The required `:constructors` list holds the alternatives. A single
fielded case still has its own list, so
`(type Counter :constructors ((Count :number count)))` has two
levels of grouping after the clause name. Construct a value with
`(Counter:Count 3)` and select its case with a pattern such as
`(Counter:Count n)`. Export the existing owner with
`(exports (type Counter))`.

Read a nested field type from the inside out. For a parameter `:A`,
`(:Option :A)` describes an optional value. Putting it in
`(:Result (:Option :A) :string)` describes a result whose success
contains that optional value. The complete type precedes the field name
`answer` in this declaration.

```lykn
(type (Option T) :constructors ((Some :T value) None))
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))
(type (Response A)
  :constructors
  ((Reply
     (:Result (:Option :A) :string) answer)))
(bind (:Response :number) response
  (Response:Reply (Result:Ok (Option:Some 17))))
(console:log response:answer)
```

An ordinary local constructor can supply the nominal type of a generic
payload. Its declaration identifies `Parcel`, and the checked field
establishes that this construction is valid.

```lykn
(type Parcel :constructors ((Box :number mass) Unsent))
(type (Pocket T) :constructors ((Packed :T item) Empty))
(bind (:Pocket :Parcel) wrapped (Pocket:Packed (Parcel:Box 7)))
(console:log wrapped:item:mass)
```

The [nominal payload example](../../examples/surface/nominal-payloads.lykn)
also carries the same parcel through a nested delivery. Immutable aliases
retain the proved declaration identity. Another owner with the same fields,
an object with a matching tag, or a broad `:any` binding cannot establish
`Parcel`. A declared `:any` field permits its value without proving a
more specific type for that field.

Use a source manifest for newly built imports. See the module examples
in guide 15. The explicit v1 interface route below describes producers
with v1 companion exports. Never attach a v1 description to ordinary
frozen output.

For an ordinary v1 ADT used in another module, export the whole owner
with `(exports (type Reading))`. With a verified import graph,
`(import "./reading.js" ((alias Reading sample)))` makes `sample` the
local name for that owner. Use `:sample` on a parameter and
`sample:Ready` in the corresponding pattern. A renamed export keeps
the original owner. Two separately loaded copies have distinct owners
even when their case names and files match.

Supply the graph explicitly through `--type-interfaces` (CLI guide,
ID-02) or as trusted, inert `typeInterfaces` data to strict
`lykn(source, options)` or browser `compileLykn(source, options)`.
An optional `moduleId` must agree with the current module in the graph.
Those synchronous APIs validate the records and the current source.
Their caller must verify the actual dependencies. An ordinary import
by itself provides no imported type facts. A successful match on a
known constructor says nothing about an arbitrary helper's return type.
The resolved-module route can separately verify a restricted helper body
and its call arguments as described below.
For a guard on an imported owner with an ADT field, the field owner's
token must also be available. Import the field owner if it is public.
If it is private, perform that check in the defining module. The
compiler diagnoses an unavailable nominal check. This route excludes
generic interfaces and the frozen-outer trial.

For an imported generic owner, choose the experimental source-backed
route in `15-lykn-cli.md` ID-02. A forwarding import preserves the
defining owner. Check the positions of the type arguments as well as
the spelling of the alias. For example, with `Receipt` forwarded as
`Bill`, this assignment keeps the payload type.

```lykn,compile-fail
(import "./receipt.js" (Receipt))
(import "./billing.js" (Bill))

(bind (:Receipt :string) paid (Receipt:Issued "paid"))
(bind (:Bill :string) invoice paid)
(bind message
  (match invoice
    ((Bill:Issued text) text)
    (Bill:Pending "pending")))

(console:log message)
```

The example requires the matching producers from
`examples/surface/imported-receipts`. Ordinary standalone compilation
must reject it. With those inputs, changing the second annotation to
`(:Bill :number)` still fails. The compiler checks arguments statically.
The runtime token identifies the owner across applications. It cannot
distinguish string and numeric receipts. A separate installation gets
its own token. Keep the defining producer's profile when forwarding.
Freezing a case leaves any object it contains shared.

Prefer a qualified pattern when you need the payload's type. In the
`Bill:Issued` arm the checker knows that `text` is a string. A direct
`paid:value` lookup is ordinary property access. The pending case has
no such field, and a primitive annotation on that lookup can rely on
a runtime assertion that disappears under `--strip-assertions`.

For an isolated monomorphic package, declare `(exports (type Reading))`.
Use `lykn compile reading.lykn --adt-producer-profile frozen-outer-v2
--adt-producer-owner Reading --adt-producer-out-dir PATH` with a fresh
directory under an existing scratch parent. The explicit selector is
for the single-owner experiment. Ordinary `lykn compile` already
produces frozen cases and readonly case fields in declarations.

**See also**: `01-core-idioms.md` ID-30, `02-api-design.md` ID-11

---

### Applied results from verified imports

The opt-in resolved-module route can carry an applied owner through a
verified helper call. For example, `(sell true "paid")` can establish
`(:Receipt :string)` when the helper's source proves that result and the
argument types agree. Match both `Receipt:Issued` and `Receipt:Pending`.
The selected payload then has the proved argument type while its evidence
remains valid.

The manifest supplies the source dependency chain for rebuilding. A
declaration, a familiar tag, or a runtime assertion alone cannot establish
the owner and its type argument. For unknown values, retain an explicit
fallback and validate the payload before using it. A write or opaque operation
can invalidate earlier payload evidence. See
`examples/surface/imported-receipts/README.md` for the staged exercise.

## ID-04: Use `match` for Exhaustive Type Dispatch

**Strength**: SHOULD

**Summary**: `match` on a fresh, proved local `type` checks its declared
variants. A direct `:any` parameter also accepts values outside that
type, so its source match needs an unguarded fallback.

For generic constructor patterns, first ask what proves the subject's
family. A checked helper can supply that evidence. A matching JSON tag
or a foreign return declaration cannot. When the family is unknown,
include an unguarded catch-all even if you list every variant. See
`examples/surface/open-receipt.lykn`. Check the payload separately
before passing it to a typed consumer.

```lykn
(import "@lykn/consl" consl)
(type Shape
  :constructors
  ((Circle :number radius)
   (Rect :number width :number height)
   (Triangle :number base :number height)))

(func area :args (:any shape) :returns :number :body
  (match shape
    ((Shape:Circle r) (* Math:PI (* r r)))
    ((Shape:Rect w h) (* w h))
    ((Shape:Triangle b h) (/ (* b h) 2))
    (_ (do (throw (new Error "area: value is outside Shape"))))))
```

```lykn
(import "@lykn/consl" consl)

(type Shape
  :constructors
  ((Circle :number radius)
   (Rect :number width :number height)
   (Triangle :number base :number height)))

(func area :args (:any shape) :returns :number :body
  (match shape
    ((Shape:Circle r) (* Math:PI (* r r)))
    ((Shape:Rect w h) (* w h))
    ((Shape:Triangle b h) (/ (* b h) 2))
    (_ (do (throw (new Error "area: value is outside Shape"))))))

(consl:log-lines-with area
  #a((Shape:Circle 5) (Shape:Rect 3 4) (Shape:Triangle 6 10)))
```

This produces the native console entries `78.53981633974483`, `12`, and `30`.

**Rationale**: `match` replaces JS `switch` on discriminant properties.
Strict source compilation checks the declared cases when a fresh local ADT
proves the matched value. This applies to the Rust CLI and the strict Public
compilers (`lykn` and browser `lykn.compile`, both strict by default; the
browser also exports `compile`). A direct `:any` parameter is not a proved
closed ADT, so Public compilation does not check it for family completeness;
an unmatched value can still raise the runtime match error. The native CLI
requires an unguarded fallback for a direct `:any` subject. Adding a local
variant is checked in proved closed matches.

For a named subject, the native compiler can prove the complete local owner family
when an immutable `bind`, grouped `bind`, or sequential `let` value comes
directly from a qualified, fielded constructor. Simple immutable aliases keep
that evidence in their lexical scope. The proof follows the binding and
constructor occurrence, so another local type with the same case name does
not become interchangeable.

A qualified zero-field case is a frozen value, so the native compiler can also
prove the complete local owner family when that exact value initializes an
immutable binding. Immutable aliases preserve the evidence. This applies to
the zero-field case only: a fielded case name is a constructor function, and a
zero-argument call of a zero-field case is invalid.

The native compiler also keeps that proof when a surface `if`, `cond`, or
three-operand `?` chooses among values that each prove the same local owner.
Every reachable normal result must carry the proof; an unknown result, a
different owner, or a branch that can fall through without a proved value
leaves the joined subject unproved. Conditions run before their alternatives,
and each alternative is analyzed with its own effects. Only effects from
branches that can return normally reach code after the conditional. An
explicit `throw` branch has no normal result and does not add a case or carry
its effects into that continuation.

The joined proof retains every possible case and source value. A later
executable escape of the joined value invalidates the evidence for each
possible source. An escape of one source invalidates a derived join that may
contain it, without invalidating an independent source from another
alternative. Field inspection in an object pattern is safe only when every
possible case has that field; matching the generated `tag` field is safe for
the declared case names. An object pattern can inspect those fields without
invalidating the subject proof, but it does not count as a constructor row for
exhaustiveness. Nested constructor and object subpatterns also suspend the
whole-match coverage proof. Other patterns that inspect uncertain object shape
leave the subject unproved. These rules preserve exhaustive checks without
assuming that a conditional selects one branch at compile time.

Only unguarded constructor rows contribute to exhaustive coverage. Literal
boolean guards leave coverage checking enabled, but their guarded rows do not
count. A non-literal guard suppresses the completeness diagnosis because the
compiler cannot prove which cases pass it. Constructor owner errors are still
reported for guarded rows while the subject proof remains available. An
observation or effect that prevents proving the subject suppresses those owner
diagnostics as well.

The compiler drops that named-value evidence when the value escapes through a
call argument, a member-call receiver, an object or array, a property store, or
a deferred callable capture. Rebinding or other unsupported flows also leave
the subject unproved. In those cases the source match remains responsible for
handling every runtime value; a missing runtime case still throws. Payload
reads and writes do not establish or remove owner membership.

The analysis also tracks which known values a computation may carry when the
computation itself has no closed owner proof. For example, an `if` that returns
a known local on one branch and `null` on the other does not prove an owner,
but storing that result in a cell, object, array, or property, or passing it to
a call or updater, can invalidate the known local and its aliases. The open
branch never becomes proof, and unrelated bindings keep their evidence. These
effects follow the actual lexical binding: using a shadowing local inside a
container does not invalidate an outer value with the same spelling.

Call arguments are evaluated before the call body can receive them. A nested
call that has completed while evaluating an earlier argument can invalidate an
origin before a later argument is checked; direct arguments to the outer call
are invalidated after all of its arguments have been evaluated. Updater
arguments follow the same order. Reconstructing a fresh local after an escape
can establish new evidence for that local, while aliases of the escaped value
remain unproved.

---

## ID-05: Use `:pre`/`:post` Contracts for Domain Constraints

**Strength**: SHOULD

**Summary**: Type annotations check the JS type (string, number, etc.).
Contracts check domain constraints (positive, non-empty, in range).

```lykn
;; Type annotation: port is a number
;; Pre-condition: port is in valid range
;; Post-condition: result is non-null
(func connect
  :args (:string host :number port)
  :returns :object
  :pre (and (> host:length 0) (>= port 0) (<= port 65535))
  :post (not (= ~ null))
  :body (create-connection host port))
```

**Contract types**:
- `:pre` — **caller blame**: the caller passed invalid data
- `:post` — **callee blame**: the function itself has a bug. Use `~`
  to reference the return value.

For clauses with a function-tail `try`, return-type and postcondition checks
observe the outgoing value after finalizers, once per surviving return. The
return-type check runs first. A normally completed cleanup preserves the selected
value; an abrupt cleanup replaces it. A reachable empty or statement-only result
branch is diagnosed separately from an explicit `undefined` value.

**Rationale**: Contracts are self-documenting validation that lives in
the function signature. They throw with blame attribution, making
debugging faster. Use `--strip-assertions` in production.

**See also**: `02-api-design.md` ID-27, `03-error-handling.md` ID-23

---

## ID-06: Use `js:typeof` for Runtime Type Checks

**Strength**: MUST

**Summary**: Know the two `typeof` quirks: `null` returns `"object"`,
and functions return `"function"`. In lykn, use `js:typeof` for
explicit typeof checks.

```lykn
;; typeof quirks (JS facts that apply to lykn)
(= (js:typeof null) "object")        ;; true — historical bug
(= (js:typeof #a()) "object")        ;; true — arrays are objects

;; Correct null check
(= value null)

;; Correct array check
(Array:isArray value)

;; Correct object check (excludes null)
(and (= (js:typeof value) "object") (!= value null))
```

**Rationale**: In most lykn code, you don't need `js:typeof` — the
type annotations on `func`/`fn` handle type checking automatically.
Use `js:typeof` when you need manual type discrimination in non-`func`
code.

---

## ID-07: Use `Array:isArray`, Not `js:typeof` or `instanceof`

**Strength**: MUST

**Summary**: `Array:isArray` is the only reliable array check.

```lykn
;; Good — cross-realm safe
(Array:isArray #a(1 2 3))   ;; true
(Array:isArray "string")     ;; false

;; Bad — typeof returns "object" for arrays
(= (js:typeof #a()) "object")  ;; true, but not useful
```

---

## ID-08: Use `Number:isNaN`, `Number:isFinite`, `Number:isInteger`

**Strength**: MUST

**Summary**: The `Number:` methods do not coerce their arguments. The
global versions coerce first, producing wrong results.

```lykn
;; Good — no coercion
(Number:isNaN NaN)         ;; true
(Number:isNaN "abc")       ;; false — string is not NaN
(Number:isFinite 42)       ;; true
(Number:isFinite "42")     ;; false — string is not a number
(Number:isInteger 5.0)     ;; true
(Number:isInteger 5.1)     ;; false
```

**Note**: lykn's `:number` type annotation already checks for NaN —
`(func f :args (:number x) ...)` rejects NaN at the boundary. Manual
NaN checks are only needed for dynamic data inside function bodies.

---

## ID-09: Avoid Implicit Coercion — Use `template` for Strings

**Strength**: SHOULD

**Summary**: Use `template` for string building. Use explicit
conversion for type conversion. Avoid relying on `+` coercion.

```lykn
;; Good — explicit string building
(bind label (template "Count: " count))

;; Good — explicit conversion
(bind n (Number user-input))
(bind s (String count))

;; Bad — relying on + coercion
(bind label (+ "Count: " count))  ;; works but obscure
```

**Rationale**: The `+` operator in lykn (like JS) adds numbers OR
concatenates strings. Using `template` makes string-building intent
explicit.

---

## ID-10: Understand the `+` Operator's Dual Nature

**Strength**: MUST

**Summary**: `+` adds numbers or concatenates strings, depending on
operand types. This is a JS fact that lykn inherits.

```lykn
;; String wins — if either operand is a string, concatenation occurs
(+ "1" 2)      ;; "12"
(+ 1 "2")      ;; "12"

;; Good — be explicit about intent
(bind sum (+ (Number a) (Number b)))   ;; arithmetic
(bind label (template "Count: " count)) ;; string building
```

---

## ID-11: `NaN` Is Not Equal to Itself

**Strength**: MUST

**Summary**: `(= NaN NaN)` is `false` because `=` compiles to `===`
(DD-22), and `NaN === NaN` is `false` in JS. Use `Number:isNaN`.

```lykn
;; Bad — always false
(= NaN NaN)              ;; false
(= x NaN)               ;; always false

;; Good — precise NaN detection
(Number:isNaN NaN)        ;; true
(Number:isNaN "abc")      ;; false — no coercion
```

```lykn
(import "@lykn/consl" consl)
(consl:log-lines #a(
  (= NaN NaN)
  (Number:isNaN NaN)
  (Number:isNaN "abc")
  (Number:isNaN 42)))
```

This produces the native console entries `false`, `true`, `false`, and `false`.

**Note**: lykn's `:number` type annotation rejects NaN at function
boundaries, preventing NaN from entering your functions in the first
place.

---

## ID-12: `-0` Exists and `(= 0 -0)` — Use `Object:is` When It Matters

**Strength**: CONSIDER

**Summary**: JavaScript has both `+0` and `-0`. `=` (strict equality)
cannot distinguish them.

```lykn
(= 0 (- 0))              ;; true — = treats them as equal
(Object:is 0 (- 0))      ;; false — the only reliable check
```

---

## ID-13: Floating-Point Precision — `0.1 + 0.2 !== 0.3`

**Strength**: MUST

**Summary**: JavaScript numbers are IEEE 754 doubles. Most decimal
fractions cannot be represented exactly.

```lykn
;; The classic
(= (+ 0.1 0.2) 0.3)   ;; false! result is 0.30000000000000004

;; Good — integer arithmetic for money (store cents)
(bind price-in-cents 199)
(bind tax-in-cents 15)
(bind total-in-cents (+ price-in-cents tax-in-cents))  ;; 214 — exact
```

---

## ID-14: `BigInt` Cannot Be Mixed with `Number`

**Strength**: MUST

**Summary**: Arithmetic operators throw `TypeError` when mixing
`BigInt` and `Number`. Convert explicitly.

```lykn
;; Good — explicit conversion
(+ 2n (BigInt 1))       ;; 3n

;; Comparison works across types
(> 2n 1)                ;; true
(= 2n 2)               ;; false (different types, = is ===)
```

---

## ID-15: Safe Integers — Know the Limits

**Strength**: MUST

**Summary**: JavaScript numbers can only represent integers exactly up
to `2^53 - 1`. Beyond that, distinct values collide.

```lykn
Number:MAX-SAFE-INTEGER   ;; 9007199254740991

;; Good — validate before arithmetic
(func safe-add
  :args (:number a :number b)
  :returns :number
  :pre (and (Number:isSafeInteger a) (Number:isSafeInteger b))
  :body (+ a b))
```

---

## ID-16: lykn Type Annotations Replace JSDoc `@param`/`@returns`

**Status**: ELIMINATED BY LANGUAGE DESIGN

**Summary**: In JavaScript, JSDoc `@param` and `@returns` annotations
provide editor support and type checking without TypeScript.

lykn eliminates the need for JSDoc: type annotations on `func` and `fn`
(`:number`, `:string`, `:any`, etc.) are built into the language and
enforced at runtime. The compiled JS output carries the type checks
directly — no separate annotation layer needed.

```lykn
;; lykn — types are in the language
(func parse-port
  :args (:string input)
  :returns :number
  :body
  (bind port (Number input))
  (if (or (not (Number:isFinite port)) (< port 0) (> port 65535))
    (throw (new RangeError (template "Invalid port: " input))))
  port)
```

---

## ID-17: Use `type` Instead of `@typedef` for Object Shapes

**Status**: ELIMINATED BY LANGUAGE DESIGN

**Summary**: In JS, `@typedef` defines reusable types for complex
object shapes. In lykn, use `type` constructors — they are real values
with runtime validation, not just documentation annotations.

```lykn
(type ServerConfig
  :constructors
  ((Config :string host :number port)))

(func start-server :args (:any config) :returns :void :body
  (match config
    ((Config h p) (listen h p))
    (_ (do (throw (new Error "start-server: value is outside ServerConfig"))))))
```

---

## ID-18: Use `type` with Zero-Field Variants Instead of `@enum`

**Status**: ELIMINATED BY LANGUAGE DESIGN

**Summary**: In JS, `@enum` combined with `Object.freeze()` creates
a closed set of constants. In lykn, use `type` with zero-field
variants.

```lykn
(import "@lykn/consl" consl)
;; Good — type replaces frozen enum objects
(type LogLevel :constructors (Debug Info Warn ErrorLevel))

(func log :args (:string message :any level) :returns :void :body
  (match level
    (LogLevel:Debug (consl:debug message))
    (LogLevel:Info (consl:info message))
    (LogLevel:Warn (consl:warn message))
    (LogLevel:ErrorLevel (consl:error message))
    (_ (do (throw (new Error "log: value is outside LogLevel"))))))

(log "Server started" LogLevel:Info)
```

**Rationale**: `type` variants are tagged values with exhaustive
`match` dispatch when the subject is proved to be a fresh local value.
The `:any` level parameter can contain other values, so its source match
has an explicit fallback. No need for `Object:freeze` or `switch`.

---

## ID-19: Give a shared field type a name

**Strength**: MUST

Two `:any` annotations opt out independently. To describe fields that
share a type, introduce a parameter once and refer to its slot twice.
Check these declarations in a file of their own.

```lykn
(type T :constructors (Token))
(type (Change T) :constructors ((Revised :T before :T after)))
(type (History A) :constructors (Empty (Entry :T id (:Change :A) edit (:History :A) rest)))
```

`Change` binds its own `T`. The `:T` in `History` refers to the first
line because `History` binds only `A`. Parameters stay local to one
declaration, including its nested field arguments. Use distinct,
unqualified names in source order. Avoid keywords, `_`, built-in types
and the name of the family itself. An unused parameter is legal.

Keep the original parameters in order when referring back to the same
family. Here every tail is another `History` of the same `A`. Changing
those arguments or forming a cycle across declarations is unsupported.

A qualified constructor can infer only the slots its payloads determine.
Give a complete expected type when an argument is missing.

```lykn
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))
(bind (:Result :number :string) reading (Result:Ok 42))
(console:log reading:value)
```

The constructor contributes a numeric success. The annotation supplies
the string failure type and checks the success payload. Omitting it
leaves `Result.E` unresolved. An explicit `:any` opts out of an
argument relationship where supported. An unresolved parameter remains
an error. Reusing an already constructed value requires the same
instance, with evidence that its payloads still fit.

```lykn
;; A dynamic search result carries no static element relationship.
(func find :args (:array arr :function predicate) :returns :any :body
  (bind result (cell undefined))
  (for-of item arr
    (if (predicate item)
      (block (reset! result item) (break))))
  (express result))
```

---

## ID-20: Deno LSP Works with Compiled JS Output

**Strength**: SHOULD

**Summary**: Deno's LSP reads JSDoc annotations on the compiled JS
output. For libraries that publish compiled JS, you can add JSDoc
annotations to the compiled output or provide `.d.ts` files.

For lykn source files, the type annotations in `func`/`fn` serve as
the primary type documentation. The compiled JS carries the runtime
checks.

---

## ID-21: Distinguish `undefined` from `null`

**Strength**: SHOULD

**Summary**: Use `undefined` for system-level absence (missing
parameters, uninitialized). Use `null` for programmer-intentional
absence. Or use `type Option (Some :any value) None` for explicit
modeling.

```lykn
;; Good — type models presence explicitly
(type Option :constructors ((Some :any value) None))

(func find-config :args (:string key) :returns :any :body
  (bind val (config:get key))
  (if (js:eq val null) Option:None (Option:Some val)))

;; Caller uses match — can't forget to check
(match (find-config "theme")
  ((Option:Some v) (apply-theme v))
  (Option:None (use-default-theme))
  (_ (use-default-theme)))
```

**See also**: `02-api-design.md` ID-24

---

## ID-22: Use `??` and `some->` — They Understand Null/Undefined

**Strength**: MUST

**Summary**: `??` defaults only on `null`/`undefined`. `some->` short-
circuits on `null`/`undefined`. Both preserve `0`, `""`, and `false`.

```lykn
;; Good — ?? preserves valid falsy values
(bind timeout (?? options:timeout 5000))

;; Good — some-> chains safely
(bind zip (?? (some-> user :address :zip-code) "N/A"))

;; Bad — or discards valid falsy values
(bind timeout (or options:timeout 5000))  ;; 0 becomes 5000!
```

**See also**: `01-core-idioms.md` ID-03, ID-04

---

## ID-23: Use `(= x undefined)` or `(= x null)` — Not `js:typeof`

**Strength**: SHOULD

**Summary**: In lykn, `(= x undefined)` compiles to `x === undefined`.
The `(js:typeof x)` guard is a legacy pattern.

```lykn
;; Good — direct and modern
(if (= x undefined) (handle-missing))
(if (= x null) (handle-empty))
(if (js:eq x null) (handle-null-or-undefined))  ;; loose check
```

---

## ID-24: `type` + `match` Replaces Discriminated Unions

**Status**: ELIMINATED BY LANGUAGE DESIGN

**Summary**: In JS, the closest equivalent to algebraic data types is
discriminated unions with a `kind` property and `switch` dispatch.

lykn has native algebraic data types via `type` and dispatch via `match`.
No `kind` property or `switch` is needed. Source clauses state how known
variants and values outside them are handled.

```lykn
;; lykn — native ADT
(type Shape
  :constructors
  ((Circle :number radius)
   (Rect :number width :number height)
   (Triangle :number base :number height)))

(func area :args (:any shape) :returns :number :body
  (match shape
    ((Shape:Circle r) (* Math:PI (* r r)))
    ((Shape:Rect w h) (* w h))
    ((Shape:Triangle b h) (/ (* b h) 2))
    (_ (do (throw (new Error "area: value is outside Shape"))))))
```

---

## ID-25: Match Coverage for Proved ADTs and Direct `:any` Parameters

**Status**: ELIMINATED BY LANGUAGE DESIGN

**Summary**: A fresh, proved local ADT match checks its declared cases.
A match that directly targets a simple `:any` formal can receive values
outside its listed constructors, so provide an unguarded source fallback.
The same requirement applies when matching an unproved subject against
generic constructors (ID-04). A guarded wildcard can still fall through.

---

## ID-26: Use `Map`/`Set` for Dynamic Typed Collections

**Strength**: SHOULD

**Summary**: Use `Map` for dynamic key-value collections and `Set` for
unique-value collections.

```lykn
;; Good — Map for dynamic collections
(bind word-counts (new Map))
(word-counts:set "hello" 1)
(word-counts:set "world" 2)

;; Good — Set for unique values
(bind visited (new Set))
(visited:add "/home")
(visited:add "/about")
```

**See also**: `01-core-idioms.md` ID-16

---

## ID-27: Use TypedArray for Binary/Numeric Data

**Strength**: CONSIDER

**Summary**: For binary data and numeric-heavy computation, TypedArrays
enforce element type and are faster.

```lykn
;; Good — fixed-type, zero-initialized
(bind pixels (new Uint8ClampedArray (* width height 4)))
(bind samples (new Float32Array (* sample-rate duration)))
```

---

## ID-28: Homogeneous Arrays

**Strength**: SHOULD

**Summary**: Arrays should contain elements of a single type. Use
`type` constructors for collections of structured data.

```lykn
;; Good — homogeneous
(bind names #a("Alice" "Bob" "Carol"))
(bind scores #a(95 87 92))

;; Good — array of typed records
(type UserScore :constructors ((US :string name :number score)))
(bind results #a((UserScore:US "Alice" 95) (UserScore:US "Bob" 87)))
```

---

## ID-29: Validate at Boundaries with Type Annotations and Contracts

**Strength**: SHOULD

**Summary**: Use `func` type annotations for JS type checking and
`:pre` contracts for domain constraints. Trust types within.

```lykn
;; Good — boundary validation via func
(exports connect)

(func connect
  :args (:string host :number port)
  :returns :object
  :pre (and (> host:length 0) (>= port 0) (<= port 65535))
  :body (create-connection host port))

;; Internal functions trust the types — no redundant checks
(func format-address :args (:string host :number port) :returns :string
  :body (template host ":" port))
```

**Rationale**: `func` annotations generate type checks automatically.
`:pre` adds domain constraints. Internal functions trust the validated
types — redundant checking adds noise without safety.

**See also**: `03-error-handling.md` ID-23

---

## ID-30: `--strip-assertions` for Production Builds

**Strength**: SHOULD

**Summary**: Use `--strip-assertions` to remove all type checks and
contracts from production builds, leaving only the core logic.

```sh
# Development — full type checks and contracts
lykn compile main.lykn -o main.js

# Production — no type checks, no contracts
lykn compile main.lykn --strip-assertions -o main.js
```

```lykn
(func add
  :args (:number a :number b)
  :returns :number
  :pre (and (>= a 0) (>= b 0))
  :body (+ a b))
```

**Rationale**: Type checks and contracts are valuable during
development and testing but add runtime overhead in production. The
`--strip-assertions` flag removes all generated checks while preserving
the core logic.

---

---

## Best Practices Summary

### Quick Reference Table

| ID | Pattern | Strength | Key Insight |
|----|---------|----------|-------------|
| 01 | Type annotations on all params | MUST | `:number`, `:string`, etc. — compiler-enforced |
| 02 | `:returns` for return types | SHOULD | Catches wrong-type returns |
| 03 | `type` for algebraic data types | SHOULD | Owner-qualified cases with field validation |
| 04 | `match` for exhaustive dispatch | SHOULD | Bounded proof for proved local values; native `:any` needs fallback |
| 05 | `:pre`/`:post` contracts | SHOULD | Domain constraints with blame attribution |
| 06 | `js:typeof` quirks | MUST | `null` → `"object"`, arrays → `"object"` |
| 07 | `Array:isArray` | MUST | Only reliable array check |
| 08 | `Number:isNaN`/`isFinite`/`isInteger` | MUST | No coercion, unlike global versions |
| 09 | `template` for strings, explicit conversion | SHOULD | Avoid implicit `+` coercion |
| 10 | `+` dual nature | MUST | String wins in lykn just like JS |
| 11 | `NaN !== NaN` | MUST | `Number:isNaN` is the only check |
| 12 | `-0 === 0` | CONSIDER | `Object:is` for edge cases |
| 13 | Floating-point precision | MUST | Integer arithmetic for money |
| 14 | BigInt/Number mixing | MUST | Throws TypeError; convert explicitly |
| 15 | Safe integer limits | MUST | Beyond 2^53-1, values collide |
| 16 | JSDoc replaced by type annotations | ELIMINATED | lykn has built-in types |
| 17 | `@typedef` replaced by `type` | ELIMINATED | Real values, not documentation |
| 18 | `@enum` replaced by `type` variants | ELIMINATED | Zero-field variants + `match` |
| 19 | Shared field types | MUST | Keep type parameters local to their declaration |
| 20 | Deno LSP on compiled JS | SHOULD | Types in lykn, LSP on output |
| 21 | `undefined` vs `null` — use `Option` | SHOULD | `Option:Some`/`Option:None` is safer |
| 22 | `??` and `some->` | MUST | Preserve `0`, `""`, `false` |
| 23 | `(= x undefined)` not `js:typeof` | SHOULD | Direct check in modern code |
| 24 | `type`+`match` replaces discriminated unions | ELIMINATED | Native ADTs |
| 25 | `match` handles closed ADTs and explicit `:any` fallback | ELIMINATED | Native direct `:any` needs an unguarded source fallback |
| 26 | `Map`/`Set` for typed collections | SHOULD | Any key type, `.size` |
| 27 | TypedArray for binary/numeric | CONSIDER | Fixed type, faster |
| 28 | Homogeneous arrays | SHOULD | Consistent types, safe iteration |
| 29 | Validate at boundaries with contracts | SHOULD | `:pre` for domain constraints |
| 30 | `--strip-assertions` for production | SHOULD | Zero-cost types in production |

---

## Related Guidelines

- **Core Idioms**: See `01-core-idioms.md` for `=` equality (ID-02),
  `??` (ID-03), `some->` (ID-04), `type`+`match` (ID-30)
- **API Design**: See `02-api-design.md` for contracts (ID-27), `type`
  constructors (ID-11, ID-15), `?` predicates (ID-17)
- **Error Handling**: See `03-error-handling.md` for validation at
  boundaries (ID-23), fail-fast (ID-24)
- **Values & References**: See `04-values-references.md` for `Object:freeze`
  (ID-16), equality (ID-24), cell model (ID-20)
- **Surface Forms Reference**: See `00-lykn-surface-forms.md` for type
  annotation table, `func` syntax, `match` patterns
