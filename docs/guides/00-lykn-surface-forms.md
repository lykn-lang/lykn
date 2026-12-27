# lykn Surface Forms Reference

The complete catalog of lykn syntax. Every form compiles to
kernel forms, which compile to JavaScript. No runtime dependencies.

Target environment: **Deno**, **ESM-only**, **`deno lint` + `deno fmt`** on compiled
output, lykn/surface syntax throughout.

All examples verified by `lykn test --docs`.

The compiler's protected host write rules are documented in the
[Protected host contract v1](../host-contract.md).

---

## How to Read This Guide

- **lykn column**: the surface syntax you write
- **Notes**: caveats, edge cases, related forms
- Forms marked **(surface)** are high-level forms that expand to kernel forms
- Forms marked **(kernel)** are low-level forms that map directly to JS

---

## Syntax Fundamentals

### Colon Syntax (member access)

Colons in identifiers compile to `.` property access at compile time. No
runtime cost.

| lykn | JS | Notes |
|---|---|---|
| `console:log` | `console.log` | Member access |
| `items:length` | `items.length` | Property access |
| `user:to-string` | `user.toString` | camelCase applied |
| `Math:floor` | `Math.floor` | Stdlib access |
| `this:-name` | `this.#_name` | Private field (leading `-`) |

Colons split left-to-right. `a:b:c` becomes `a.b.c`. The leading `-`
prefix on the last segment maps to a `#_` private field.

### Keywords (leading colon)

A leading colon makes an atom a keyword. Keywords serve two purposes:

1. **Object keys** in `obj`, `assoc`, `dissoc` — `:name` becomes the key `"name"`
2. **Type annotations** in `func`, `fn`, `type` — `:number`, `:string`, `:any`, etc.

Keywords are not values at runtime. They are compile-time markers that the
surface macros consume.

### lisp-case to camelCase Conversion

Hyphens in identifiers are automatically converted to camelCase:

| lykn | JS |
|---|---|
| `my-function` | `myFunction` |
| `first-name` | `firstName` |
| `method-result` | `methodResult` |
| `abs-val` | `absVal` |

This applies to bindings, function names, object keys, and all
identifiers. The conversion is purely lexical.

### Comments

| Syntax | Scope | Notes |
|---|---|---|
| `; text` | Line | Everything after `;` to end of line |
| `;; text` | Line | Convention for top-level comments |
| `#; expr` | Expression | Discards the next form (JS compiler only; see Known Gaps) |
| `#\| ... \|#` | Block | Nestable block comments (JS compiler only; see Known Gaps) |

---

## Bindings & Mutation

### bind (surface)

Immutable binding. Compiles to `const`.

Choose the form by asking where each name is used:

- Use one `bind` when one name is needed by later forms in the surrounding scope.
- Group related `bind` pairs when later pairs or sibling forms need several names
  in that same surrounding scope.
- Use `let` when related names are used only to produce the result of one body.

The declaration stays immutable in all three cases. This choice concerns name
visibility; use `cell` separately when a value must change.

```lykn
(bind x 42)
```

Type annotation with runtime enforcement (DD-24):

```lykn
(bind :number age 42)
```

Literal values are verified at compile time with no runtime cost.
Type-incompatible literals are compile errors. A selected ADT field with
a known type can also be checked at compile time, including inside `do`.
Here `grams` is a number. Changing `(bind :number amount grams)` to
`(bind :string amount grams)` is rejected at the use of `grams`.

```lykn
(type (Reading T) :constructors ((Measured :T grams) Missing))
(bind (:Reading :number) reading (Reading:Measured 0))
(match reading
  ((Reading:Measured grams) (do (bind :number amount grams) amount))
  (Reading:Missing 0))
```

For non-literal initializers whose types are unknown, a runtime type check
is emitted:

```lykn
(bind :number result (compute-something))
```

Runtime checks can be stripped with `--strip-assertions`.

`bind` always produces `const`. For mutable state, use `cell`.

Grouped `bind` introduces several related names into the surrounding scope.
Its flat name/value pairs initialize from left to right, so each later pair
can use earlier names and later sibling forms can use every name in the group.
The account example keeps both rates visible to a later function that uses
them together:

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

The final single `bind` gives the result a name for a later sibling form.
Grouped bindings are sequential; duplicate names in one group are compile
errors. Typed pairs are supported inside the group:

```lykn
(bind
  :string email record:email
  :string role (?? record:role "user"))
```

Single declarations also support type annotations and destructuring patterns.
Grouped pairs support typed names and untyped destructuring patterns, including
patterns that bind no names, such as an empty array/object pattern or a pattern
made only of `_` discards. These patterns still evaluate the initializer and
perform their normal destructuring work.

### let (surface)

`let` introduces a sequential group of immutable local bindings for a body.
Each initializer runs before its own target becomes visible; later
initializers can use earlier targets, and the body can use every target.
The bindings do not escape the body. As with `bind`, the binding itself is
immutable, though an object or array value is not frozen.

```lykn
(import "@lykn/consl" consl)

(bind x 41)
(consl:log
  (let (x (+ x 1)
        y (* x 2))
    (+ x y))
  x)
```

The call logs the computed value followed by the unchanged outer `x`:
`126 41`.

Typed pairs use `:type name initializer`; destructuring patterns, discards,
and defaults are also supported. Initializers and destructuring defaults are
evaluated once. Use `cell` for explicitly mutable state. The explicit
`kernel:let` escape retains the JavaScript-like mutable declaration role for
compiler and interop code.

In an eligible ordinary named function, a simple-name `bind` initializer can
consume a result-producing `do`, `if`, or `match` without moving source
`return`, `break`, or `continue` into an extra function. A transfer keeps its
original function or loop target and skips the original `const` and following
statements; a normally completed path initializes that `const` in its original
scope. The public JavaScript direct-bind path currently covers untyped and
`:any` simple names. Other typed public binds and destructuring keep their
existing paths.

In the same eligible function region, an `if` test and a `match` subject or
guard may also run a statement prefix before producing their value. A subject
prefix runs before candidate selection; a guard prefix runs after that
candidate's pattern bindings. Source returns still exit the original function.
The surface `and` and `or` forms, and recognized `kernel:&&`, `kernel:||`, and
`kernel:??` forms, evaluate later operands only when selected and preserve the
selected operand's value. Pure value-only forms keep their ordinary expression
output.

### cell / express / swap! / reset! (surface)

Controlled mutation via cell containers. A cell wraps a value in an
object with a `.value` property, giving you explicit, visible mutation
points.

**cell** — create a mutable container:

```lykn
(bind counter (cell 0))
```

**express** — read the cell's current value:

```lykn
(express counter)
```

**swap!** — update the cell by applying a function to the current value:

```lykn
(swap! counter (=> (n) (+ n 1)))
```

`swap!` accepts extra arguments that are passed after the current value:

```lykn
(swap! counter f a b)
```

**reset!** — set the cell to a new value directly:

```lykn
(reset! counter 0)
```

Single mutation forms accept value expressions in their operand positions, so
conditionals and scoped computations can produce the value being written.
Only the selected conditional branch runs.

**multi-set!** — apply related ordinary field writes in order:

```lykn
(bind link (obj :label "" :description ""))
(multi-set!
  ((link:label "Canopy")
   (link:description (template "Open " link:label))))
```

Each clause is a statement, and later clauses see earlier writes. Group
ordinary writable fields when their sequence is meaningful; if a write throws,
later clauses do not run and earlier completed writes remain.

**multi-swap!** — apply ordered cell updates. A cell may appear more than once;
each later clause sees its earlier updates. Each clause takes a cell,
an updater, and optional arguments passed after the cell's current value:

```lykn
(bind completed (cell 0))
(bind reported (cell 0))
(multi-swap!
  ((completed (fn (:number current :number amount) (+ current amount)) 2)
   (reported (fn (:number previous) (+ previous (express completed))))))
```

The second updater reads the completed first update. These groups are
statement forms, including when used as a function's only body form, and do
not produce an expression value. If an updater throws, later clauses stop and
earlier cell updates remain. Use ordinary `set!` or `swap!` for a single
operation.

**Putting it together:**

```lykn
(import "@lykn/consl" consl)

(bind x 42)
(consl:log x)

(bind counter (cell 0))
(consl:log (express counter))
(swap! counter (=> (n) (+ n 1)))
(consl:log (express counter))
(reset! counter 99)
(consl:log (express counter))
```

The successive reads log `42`, `0`, `1`, and `99`; each read is kept
next to the state operation it demonstrates.

---

## Functions

Native and public compilation validate suspension in its lexical execution region.
`await` and `for-await-of` are allowed at ESM module level and in an
explicitly async callable. A nested synchronous callable has its own
scope, even inside an async function. Formal initializers and class
field initializers cannot suspend. A nested async callable inside a
default has its own async body. The runnable `await-context` surface example
illustrates this boundary.

### func (surface) — named, with contracts

`func` defines named functions with optional typed parameters, return
type checks, and pre/post contracts.

For a local, fixed-arity generic function, list the type parameters
after the function name in the head. Use each parameter as a type in
the signature. Each direct call gets its own instance.

```lykn
(func (identity A)
  :args (:A value)
  :returns :A
  :body value)
(console:log (identity 42) (identity "tea"))
```

Give this form a complete `:args` and `:returns` signature.
Supply value arguments only. An expected result can fill a missing
type argument. If there is still a hole, use a typed binding at the
call. For a single stored instance see
[functions and closures](06-functions-closures.md#preserve-a-type-across-a-call).

**Zero-arg shorthand** — last expression is implicit return:

```lykn
(func now (Date:now))
```

In a single-clause `func` with no postcondition and no return annotation (or
`:returns :any`), explicit `return` and the implicit final result return
directly from that function. Returns inside a nested function still belong to
the nested function; typed returns, postconditions, generators, and
multi-clause functions keep their own lowering rules.

On these direct statement, simple-name `bind` initializer, and explicit
return-operand paths, a call through a bare lexical binding remains an
ordinary call even when its name matches a surface form, such as a parameter
named `and`. The callable is evaluated before its arguments, which run
left-to-right. In an argument lowered as a statement sequence, a direct
`return`, `break`, or `continue` keeps its surrounding function or loop target
and skips later arguments and the call. A lexical call with a spread argument
and an argument whose evaluation needs a statement sequence is rejected.

On the same paths, a single ordinary static colon member call such as
`(receiver:read-entry arg)` also preserves JavaScript evaluation order when an
argument needs a statement sequence: the receiver is evaluated first, its
property is read once before the arguments, and the saved method is invoked
with the original receiver. A direct transfer in an argument skips the later
arguments and invocation. A lifted member call with a spread argument is
rejected; a member call without lifted arguments keeps its ordinary form.

A computed member call can use the same paths by grouping `get` as the callee,
for example `((get receiver key) arg)`. When receiver, key, or argument
evaluation needs a statement sequence, the receiver is saved before the key,
the property is read once, and the method keeps its receiver when called. A
spread argument is rejected when any part of the call needs lifting. An
unlifted call keeps its ordinary computed-access form.

Multi-expression body:

```lykn
(func pick
  (bind idx (Math:floor (* (Math:random) taglines:length)))
  (taglines:at idx))
```

**Single clause with type annotations:**

```lykn
(func add
  :args (:number a :number b)
  :returns :number
  :body (+ a b))
```

A function annotated with `:returns :void` does not return its final expression
implicitly, and Lykn does not check its return type. Explicit `return`
statements keep their normal behavior. Use `:void` only for `:returns`.
Bindings, parameters, fields, and generator yields cannot use `:void`.

```lykn
(import "@lykn/consl" consl)

(func greet
  :args (:string name)
  :returns :void
  :body (consl:log name))
```

**Supported type annotations:**

| Annotation | JS check |
|---|---|
| `:number` | `typeof !== "number" \|\| Number.isNaN(...)` |
| `:string` | `typeof !== "string"` |
| `:boolean` | `typeof !== "boolean"` |
| `:function` | `typeof !== "function"` |
| `:object` | `typeof !== "object" \|\| === null` |
| `:array` | `!Array.isArray(...)` |
| `:symbol` | `typeof !== "symbol"` |
| `:bigint` | `typeof !== "bigint"` |
| `:any` | No check |
| `:void` | Suppresses only the implicit final-expression return (`:returns` only) |
| `:<UserType>` | A declared local ADT boundary checks owner/case identity; a visible `tag` alone is not proof of membership. |

**Pre-conditions** (`:pre`) — caller blame:

```lykn
(func pos
  :args (:number x) :returns :number
  :pre (> x 0)
  :body x)
```

**Post-conditions** (`:post`) — callee blame. Use `~` (tilde) to
reference the return value:

```lykn
(func abs-val
  :args (:number x) :returns :number
  :post (>= ~ 0)
  :body (if (< x 0) (- 0 x) x))
```

**Multi-clause** — overloaded on arity and types:

```lykn
(func greet
  (:args (:string name) :returns :string
   :body (+ "Hello, " name))
  (:args (:string g :string name) :returns :string
   :body (+ g ", " name)))
```

**`--strip-assertions` flag** removes all type checks and contracts:

```sh
lykn compile file.lykn --strip-assertions
```

```lykn
(func add :args (:number a :number b) :returns :number :body (+ a b))
```

**Destructured parameters** (DD-25) — a destructuring pattern
(`object` or `array`) can appear in `:args` where a `:type name`
pair would go. Every field inside the pattern requires a type keyword.

```lykn
;; Object destructuring — fields are typed
(func greet
  :args ((object :string name :number age))
  :returns :string
  :body (template name " is " age))
```

```lykn
;; Array destructuring with rest
(import "@lykn/consl" consl)

(func first-and-rest
  :args ((array :number head (rest :number tail)))
  :body (consl:log head tail))

;; Mixed destructured + simple
(func handler
  :args ((object :string method :string url) :any body)
  :body (consl:log method url body))
```

**Default values** (DD-25.1) — `(default :type name value)` inside
a destructuring pattern:

```lykn
(func connect
  :args ((object :string host
                 :number port
                 (default :boolean ssl true)))
  :body (open-connection host port ssl))
```

**Nested destructuring** (DD-25.1) — use `alias` for object
nesting (names the intermediate property). Array nesting is
positional (no alias needed).

```lykn
(func f
  :args ((object :string name
                 (alias :any addr (object :string city :string zip))))
  :body (template name " in " city))
```

**Multi-clause dispatch**: destructured `object` params dispatch as
`:object`, destructured `array` as `:array`. Two clauses that both
destructure objects at the same position overlap — compile error.

### fn (surface) — anonymous, arrow output

`fn` creates typed arrow functions. Same typed parameter syntax as
`func`, including destructured params.

```lykn
(fn (:number x) (* x 2))
```

Zero-arg:

```lykn
(fn () (Date:now))
```

With `:any` (no type check):

```lykn
(fn (:any x) x)
```

With destructured params (DD-25):

```lykn
(import "@lykn/consl" consl)

(fn ((object :string name :number age)) (consl:log name age))
```

### lambda (surface) — alias for fn

`lambda` is an exact alias for `fn`. Same syntax, same output.

```lykn
(lambda (:number x) (+ x 1))
```

### genfunc (surface) — named generator with typed yields

`genfunc` defines named generator functions with optional typed
parameters, `:yields` type checking, and contracts. Parallels `func`.

```lykn
(genfunc range
  :args (:number start :number end)
  :yields :number
  :body
  (for (let i start) (< i end) (+= i 1)
    (yield i)))
```

`:yields :type` emits per-yield runtime type checks in dev mode via
IIFE wrappers. `:yields :any` skips checks. Omitting `:yields`
also skips checks. `yield*` (delegation) is never instrumented —
the delegated generator is responsible for its own checks.

Zero-arg shorthand (no `:args`):

```lykn
(genfunc fibonacci
  :yields :number
  :body
  (let a 0) (let b 1)
  (while true
    (yield a)
    (let temp a) (= a b) (= b (+ temp b))))
```

Async generators: `(async (genfunc ...))`. Export a named async generator
with `(exports name)` at module top level.

### genfn (surface) — anonymous typed generator

`genfn` creates anonymous generator expressions. Same typed
parameter syntax as `fn`, with optional `:yields` annotation.

```lykn
(bind gen (genfn (:number start :number end)
  :yields :number
  (for (let i start) (< i end) (+= i 1)
    (yield i))))
```

Without `:yields`:

```lykn
(bind gen (genfn () (yield 1) (yield 2)))
```

**Putting it together:**

```lykn
(import "@lykn/consl" consl)

(func add
  :args (:number a :number b)
  :returns :number
  :body (+ a b))
(consl:log (add 3 4))

(func greet
  :args (:string name)
  :returns :void
  :body (consl:log (template "Hello, " name "!")))
(greet "world")

(func double
  :args (:number x) :returns :number
  :post (> ~ x)
  :body (* x 2))
(consl:log (double 5))
```

These examples log `7`, then `Hello, world!`, then `10`.

---

## Types & Pattern Matching

### type (surface) — algebraic data types

Define a local family of cases with typed fields. Construct or match a case
through its owner namespace, such as `Shape:Circle`; case names do not create
flat bindings. A zero-field case is a value such as `Shape:Point`.

```lykn
(import "@lykn/consl" consl)

(type Option :constructors ((Some :any value) None))
```

With typed fields:

```lykn
(type Shape
  :constructors
  ((Circle :number radius)
   (Rect :number width :number height)
   Point))
(bind circle (Shape:Circle 5))
```

The `:constructors` clause is required and its list must be nonempty.
Each fielded case is a list inside that list. Even a family with one
fielded case needs both pairs of parentheses, as in
`(type Counter :constructors ((Count :number count)))`.
The outer list holds the alternatives and the inner list names the case
and its type-first fields.

Fielded case constructors validate their fields. The zero-field case is the
singleton `Shape:Point`, not a function call.

**Option and Result** — the compiler has metadata for these familiar names,
but Lykn does not provide runtime `Some`, `None`, `Ok`, or `Err` constructors.
Declare a local family (or use a real provider) before constructing or matching
these values.

### Parameterized declarations

In strict source, give a top-level owner one or more parameters.
Introduce each name once and use its keyword form in field types.
The following file checks as a unit.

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

`:A` supplies the one argument to `Option`, giving `(:Option :A)`.
That type and `:string` supply the two arguments to `Result`, giving
`(:Result (:Option :A) :string)`. This complete type comes before the
field name `answer`. Each parameter stands for
one complete type. Applying `:A` or `:number` to an argument is an error.
Write `(type Color :constructors (Red Blue))` for a family with no parameters.

Use an owner-qualified constructor to create a local value. A complete
payload may supply the arguments. Use a typed `bind` when the payload
leaves a slot empty.

```lykn
(type (Option T) :constructors ((Some :T value) None))
(bind weight (Option:Some 0))
(bind (:Option :number) missing Option:None)
(console:log weight:value missing:tag)
```

The first initializer supplies `:number`. The second gets it from
the annotation. `None` is a singleton value. Its runtime owner
identity is shared across applications of `Option`. The type
arguments are erased after checking. See Guide 05, ID-19, for scope
and recursion.

### match (surface) — exhaustive pattern matching

Pattern match on values. In value position, `match` wraps in an IIFE and
returns the selected clause value. At a direct, unprotected statement
position, it evaluates the subject once, tries clauses in order, and continues
after a guard fails. A selected clause runs in the surrounding function and
loop, so `return`, `break`, and `continue` keep their ordinary targets. If no
clause selects, direct statement-position `match` throws
`match: no matching pattern` unless an unguarded wildcard or binding clause
makes the match exhaustive. Matches inside existing consumed wrappers and
checked-exit function bodies keep their current path.

In an ordinary named function with no postcondition and no return annotation
(or `:returns :any`), a match used as an explicit return operand or implicit
final result keeps its clauses in the function's lexical region and returns
the selected result directly from that function. Other value-position matches
retain their existing wrapper.

The subject is evaluated in the incoming scope. A constructor pattern names
its owner and case; an `obj` pattern tests ordinary object fields. Bindings
scope only over that clause's guard and ordered body; body declarations are
visible to later expressions in the same clause.

**Literal patterns:**

```lykn
(match status
  (200 "ok")
  (404 "not found")
  (_ "unknown"))
```

**ADT constructor patterns:**

```lykn
(type Option :constructors ((Some :any value) None))
(match opt
  ((Option:Some v) v)
  (Option:None 0)
  (_ "outside Option"))
```

**Structural object patterns:**

```lykn
(match resp
  ((obj :ok true :data d) d)
  (_ "error"))
```

**Guard clauses** (`:when`):

```lykn
(type Option :constructors ((Some :any value) None))
(match opt
  ((Option:Some v) :when (> v 10) "big")
  ((Option:Some v) "small")
  (Option:None "none")
  (_ "outside Option"))
```

**Pattern types summary:**

| Pattern | Matches | Binds |
|---|---|---|
| `_` | Anything (wildcard) | Nothing |
| `42` | Number literal | Nothing |
| `"ok"` | String literal | Nothing |
| `true` / `false` / `null` | Literal | Nothing |
| `x` | Anything (binding) | `const x = target` |
| `Option:None` | Zero-field case of `Option` | Nothing |
| `(Option:Some v)` | Case of `Option` | Named fields |
| `(obj :key v)` | Structural object | Selected fields |

Without a wildcard or binding as the last clause, `match` adds a
`throw new Error("match: no matching pattern")` fallback.

### if-let / when-let (surface) — conditional binding

**if-let** — bind + branch in one form. Always an IIFE.

Simple binding (null check):

```lykn
(if-let (user (find-user id))
  (greet user)
  "not found")
```

ADT pattern:

```lykn
(type Option :constructors ((Some :any value) None))
(if-let ((Option:Some v) (find-user id))
  (greet v)
  "none")
```

**when-let** — same as `if-let` but without the else branch:

```lykn
(when-let (user (find-user id))
  (greet user))
```

**Putting it together:**

```lykn
(type Option :constructors ((Some :any value) None))

(bind a (Option:Some 42))
(bind b Option:None)

(consl:log-lines #a(
  (match a
    ((Option:Some v) v)
    (Option:None "nothing"))
  (match b
    ((Option:Some v) v)
    (Option:None "nothing"))
  (match 404
    (200 "ok")
    (404 "not found")
    (_ "unknown"))))
```

The three results are logged in order: `42`, `nothing`, and `not found`.

---

## Objects & Immutable Updates

### obj (surface) — construction

Build objects from keyword-value pairs. Keywords become camelCase keys.

```lykn
(obj :name "Duncan" :age 42)
```

Kebab-case keys auto-convert:

```lykn
(obj :first-name "Duncan")
```

Empty object:

```lykn
(obj)
```

### assoc (surface) — immutable field update

Returns a new object with updated fields via spread:

```lykn
(assoc user :age 43)
```

Multiple fields:

```lykn
(assoc obj :a 1 :b 2)
```

### dissoc (surface) — immutable field removal

Returns a new object without the specified keys. Compiles to an IIFE
with destructuring:

```lykn
(dissoc obj :password)
```

Multiple keys:

```lykn
(dissoc obj :a :b)
```

### conj (surface) — immutable collection append

Returns a new array with an item appended:

```lykn
(conj items 42)
```

With an expression:

```lykn
(conj items (+ 1 2))
```

**Putting it together:**

```lykn
(import "@lykn/consl" consl)

(bind user (obj :name "Duncan" :age 42))
(consl:log-lines #a(user:name user:age))

(bind updated (assoc user :age 43))
(consl:log updated:age)

(bind items #a(1 2 3))
(consl:log (conj items 4))
```

The helper logs the original name and age as two native entries. The later
calls log the updated age and appended array: `Duncan`, `42`, `43`,
`[1, 2, 3, 4]`.

---

## Threading Macros

### -> (thread-first)

Threads a value through a series of forms, inserting it as the **first**
argument.

```lykn
(-> 5 (+ 3) (* 2))
```

With bare functions (not lists):

```lykn
(-> x f g)
```

**Keyword method calls** — a keyword step calls a method on the threaded value:

```lykn
(-> user (get :name) (:to-upper-case))
```

### ->> (thread-last)

Threads a value as the **last** argument:

```lykn
(import "@lykn/consl" consl)
(func larger-than :args (:number floor :array items) :returns :array
  :body (items:filter (fn (:number n) (> n floor))))
(func scale-items :args (:number factor :array items) :returns :array
  :body (items:map (fn (:number n) (* n factor))))
(consl:log (->> #a(-1 2 3) (larger-than 0) (scale-items 2))) ;; [4, 6]
```

With bare functions, `->` and `->>` behave identically (single-arg calls):

```lykn
(->> 3 String)
```

### some-> / some->> (nil-safe threading)

Like `->` / `->>` but short-circuits on `null`/`undefined`. Compiles to
an IIFE with null checks at each step.

```lykn
(import "@lykn/consl" consl)
(bind user (obj :name "Duncan"))
(consl:log (some-> user (get :name) (:to-upper-case))) ;; DUNCAN
(consl:log (some-> null (get :name) (:to-upper-case))) ;; null
```

```lykn
(import "@lykn/consl" consl)
(func prefix-text :args (:string label :string value) :returns :string
  :body (template label value))
(consl:log (some->> "x" (prefix-text "A") (prefix-text "B"))) ;; BAx
(consl:log (some->> null (prefix-text "A"))) ;; null
(func identity-value :args (:any value) :returns :any :body value)
(consl:log (some->> 0 (identity-value)) (some->> false (identity-value))) ;; 0 false
```

The null check uses `== null` (loose equality), which catches both
`null` and `undefined`. Zero and false continue through the steps.
Each form evaluates the supplied value immediately. For a reusable
sequence, put threading in a `fn` body or save a composed function.

**Putting it together:**

```lykn
(import "@lykn/consl" consl)

(consl:log-lines #a(
  (-> 5 (+ 3) (* 2))
  (-> "hello world" (:to-upper-case))))
```

The results are `16` and `HELLO WORLD`.

---

## Modules

### import

```lykn
(import "./utils.js" (add subtract))
```

Default import:

```lykn
(import "./config.js" config)
```

### export

Module-level named exports use `(exports name1 name2 ...)`:

```lykn
(exports greet VERSION)

(func greet
  :args (:string name)
  :returns :string
  :body (template "Hello, " name))

(bind VERSION "0.6.0")
```

`exports` is a top-level declaration for names defined in the current
module. Names must resolve to top-level runtime bindings such as `func`,
`bind`, imported locals, class names, or type constructor values. Duplicate
or missing names are compile errors.

Inline export wrappers remain accepted for 0.6.0 compatibility:

```lykn
(export (func legacy-greet
  :args (:string name)
  :returns :string
  :body (template "Hello, " name)))
```

Prefer `(exports ...)` for new module code. Use `mod.lykn` as a package
entrypoint/barrel module with selective re-exports from sibling modules:

```lykn
(export "./auth/session.js" (names login logout))
```

Default export:

```lykn
(export default main-fn)
```

### Generated TypeScript declarations

When the native CLI emits a `.d.ts` file, parameter labels for `_` and
anonymous destructured parameters are compiler-chosen labels. They describe
the argument positions and types; they do not create Lykn source bindings or
change runtime guards. `_value` remains an ordinary named parameter.

Declaration exports follow the source bindings that an inline `bind` actually
introduces. A module whose explicit exports consist only of handled,
discard-only inline `bind`s has an empty TypeScript module surface
(`export {}`). A default export or re-export prevents that marker. An ordinary
source `bind` does not create a declaration by itself. Object keys and ADT
fields named `_` remain data and schema fields when they appear in those
shapes; discard handling does not remove those properties.

### dynamic-import

```lykn
(dynamic-import "./mod.js")
```

---

## Control Flow (kernel forms)

### do — sequence of expressions, position-aware

`(do expr1 expr2 ... final)` evaluates each expression in order and
yields the value of the final expression.

**Position-aware:**
- **Statement position:** emits a block. The final expression's value
  is discarded.
- **Expression position:** IIFE-wrapped, with the final expression
  returned.

In an ordinary named function with no postcondition and no return annotation
(or `:returns :any`), a `do` used as an explicit return operand or implicit
final result keeps its sequence in the function's lexical region. Its final
value returns from that function; loop transfers in its statements keep their
surrounding loop target. Other value-position `do` forms retain their existing
wrapper.

```lykn
;; Statement position — sequence with no value flow
(import "@lykn/consl" consl)

(do
  (consl:log "step 1")
  (consl:log "step 2"))

;; Expression position — value of `(+ a b)` flows out
(bind result
  (do
    (validate! a)
    (validate! b)
    (+ a b)))
```

**Not to be confused with `do-while`** — that's a separate kernel
loop form (see "Control flow" section below).

See DD-50.5 for full position-aware emission rules.

### if / ? (ternary)

```lykn
(import "@lykn/consl" consl)

(if (> x 0)
  (consl:log "positive")
  (consl:log "non-positive"))
```

Ternary expression:

```lykn
(? (> x 0) "yes" "no")
```

**Position-aware compilation (DD-50):** `if` in expression position
compiles to a ternary `cond ? then : else` when both branches are
pure expressions, or an IIFE when a branch is a statement form
(`throw`, `return`, etc.). `if` in statement position emits a
standard `if`-statement. A no-else `if` in expression position is
also a compile/check error — use `?` explicitly, add an else branch, or
restructure as a statement. Each statement arm is emitted in its own lexical
block. An arm can see incoming names, and declarations inside it stay in that
arm. The alternate starts from the same incoming scope as the consequent. In a
grouped `bind`, later initializers can use earlier names in that group. These
blocks do not add functions, so `return`, `break`, and `continue` still reach
their surrounding function or loop.

In an ordinary named function with no postcondition and no return annotation
(or `:returns :any`), a returned or implicit-tail `if` with a statement arm
keeps its branches in that function's lexical region and returns each selected
value directly. Pure value arms remain a ternary; other value-position `if`
forms retain their existing wrapper.

**Style:** Prefer `?` for expression position; prefer `if` for
statement position. The compiler treats them as functionally
equivalent in expression position, but explicit forms communicate
intent at the source level.

For LLM-generated code, treat this preference as a hard rule
(always use `?` in expression position, always use `if` in
statement position). LLMs flatten soft style preferences toward
uniform compliance, so explicit phrasing makes the convention
reliable in generated output.

### cond (surface) — ordered predicate/result clauses

Use `cond` for a sequence of predicate/result clauses:

```lykn
(cond
  ((= role "admin") "Administrator")
  ((= role "editor") "Editor")
  (:else "User"))
```

Clauses are checked in order. Each clause is a two-item list of predicate
and result; `:else` is the default branch and must be the final clause.
In expression position, `cond` requires `:else` so the emitted JavaScript
always returns a value:

```lykn
(bind label
  (cond
    ((= status "ok") "Ready")
    (:else "Blocked")))
```

A statement-position `cond` may omit `:else`; if no predicate matches,
no branch runs and the statement produces no value. Use `?` for compact
binary expression choices, `if` for one-off statement branches, `cond`
for ordered predicate chains, and `match` for structural or ADT dispatch.

### for-of / while / for / do-while

```lykn
(import "@lykn/consl" consl)

(for-of item items (consl:log item))
```

```lykn
(import "@lykn/consl" consl)

(while (> n 0) (consl:log n) (= n (- n 1)))
```

C-style for:

```lykn
(import "@lykn/consl" consl)

(for (let i 0) (< i 10) (++ i) (consl:log i))
```

The first three forms are the initializer, test, and update headers. The
initializer may declare a binding; expressions consumed in these headers
require values. Every following form runs in order as a statement in the loop
body.

do-while:

```lykn
(import "@lykn/consl" consl)

(do-while (> n 0) (consl:log n) (= n (- n 1)))
```

The test is the first form. Every following form runs in order as a statement
in the loop body.

### try / catch / finally

In the result tail of `func`, `fn` or `lambda`, the selected try or catch
branch supplies its final value. This also applies through tail branches and
body-local groups. A normally completed `finally` preserves that result; its
ordinary final expression does not become the function result. Explicit return,
throw, break and continue in cleanup retain their usual overriding behavior.

```lykn
(func try-tail :args (:number x) :returns :number :body
  (try (+ x 3) (catch error 0) (finally 99)))
(try-tail 39) ;; => 42
```

Ordinary statement try remains a statement. Try is not a general value for a
binding initializer or call argument. Empty or statement-only selected branches
can fall through without a value; checked result tails diagnose that possibility.
Explicit `undefined` is a value and receives the declared runtime checks.
This rule does not change generator tail/yield policy.

```lykn
(import "@lykn/consl" consl)

(try
  (risky)
  (catch e (consl:log e))
  (finally (cleanup)))
```

### throw

```lykn
(throw (new Error "oops"))
```

### switch / break / continue

```lykn
(import "@lykn/consl" consl)

(switch status
  ("ok" (consl:log "good") (break))
  (default (consl:log "bad")))
```

---

## Expressions (kernel forms)

### template (template literals)

```lykn
(template "hi " name "!")
```

Strings become literal text segments; everything else becomes
`${...}` interpolations.

### tag (tagged templates)

```lykn
(tag html (template "<p>" text "</p>"))
```

### regex

```lykn
(regex "^hello" "gi")
```

### new

```lykn
(new Thing 1 2)
```

### get (computed access)

```lykn
(get arr 0)
```

```lykn
(get user :name)
```

---

## Data Literals

### #a(...) — array

```lykn
#a(1 2 3)
```

### #o(...) — object

```lykn
#o((name "x") (age 42))
```

### #NNr — radix literals

```lykn
#16rff
```

```lykn
#2r11110000
```

Radix literals are evaluated at read time and compiled as plain numbers.

**Putting it together:**

```lykn
(import "@lykn/consl" consl)

(consl:log-lines #a(#a(1 2 3) #16rff #2r11110000))
```

The three logged values are `[1, 2, 3]`, `255`, and `240`.

---

## Operators

### Arithmetic (kernel)

| lykn | JS | Notes |
|---|---|---|
| `(+ a b c)` | `a + b + c` | Variadic |
| `(- a b)` | `a - b` | |
| `(* x y)` | `x * y` | |
| `(/ a b)` | `a / b` | |
| `(% a b)` | `a % b` | Remainder |
| `(** base exp)` | `base ** exp` | Exponentiation |

### Equality (surface — DD-22)

| lykn | JS | Notes |
|---|---|---|
| `(= a b)` | `a === b` | **Strict equality** (not assignment!) |
| `(!= a b)` | `a !== b` | Strict inequality |
| `(= a b c)` | `a === b && b === c` | Variadic pairwise chain |

`=` means equality in surface lykn — matching every Lisp dialect.
There is no assignment operator in surface syntax; all mutation goes
through named forms: `bind`, `reset!`, `swap!`, `assoc`, `dissoc`,
`conj`.

For the rare `== null` idiom, use the `js:eq` escape hatch:

```lykn
(js:eq x null)
```

### Logical (surface — DD-22)

| lykn | JS | Notes |
|---|---|---|
| `(and a b)` | `a && b` | Short-circuit AND |
| `(or a b)` | `a \|\| b` | Short-circuit OR |
| `(not x)` | `!x` | Logical NOT (unary only) |
| `(and a b c d)` | `a && b && c && d` | Variadic left-to-right |
| `(or a b c d)` | `a \|\| b \|\| c \|\| d` | Variadic left-to-right |
| `(not (not x))` | `!!x` | Nested |

`and`/`or` are short-circuit operators (not function calls). `not`
accepts exactly one argument.

**Putting it together:**

```lykn
(import "@lykn/consl" consl)

(consl:log-lines #a(
  (= 1 1)
  (!= 1 2)
  (and true true false)
  (or false false 42)
  (not false)))
```

The five results are `true`, `true`, `false`, `42`, and `true`.

### Comparison (kernel)

| lykn | JS | Notes |
|---|---|---|
| `(< a b)` | `a < b` | |
| `(> a b)` | `a > b` | |
| `(<= a b)` | `a <= b` | |
| `(>= a b)` | `a >= b` | |

### Nullish (kernel)

| lykn | JS |
|---|---|
| `(?? a b)` | `a ?? b` |

### Assignment (kernel — not available in surface)

These operators are used internally by the compiler and in kernel
passthrough. Surface code should use `bind`, `reset!`, `swap!` instead.

| lykn | JS | Notes |
|---|---|---|
| `(= x 1)` | `x = 1` | Kernel assignment (surface `=` is equality) |
| `(+= x 1)` | `x += 1` | Compound assignment |
| `(-= x 1)` | `x -= 1` | |
| `(++ x)` | `++x` | Prefix increment |
| `(-- x)` | `--x` | Prefix decrement |

> **Note:** In surface lykn, `(= a b)` compiles to `a === b` (strict
> equality). The kernel `=` (assignment) is only used internally by
> surface macros like `reset!` and `swap!`, and in kernel passthrough
> for classes and `for` loops. See DD-22.

---

## Macros

### macro (definition)

Define compile-time macros with quasiquote templates:

```lykn
(macro when (test (rest body))
  `(if ,test (block ,@body)))
```

To make a macro available to another file, wrap its definition in
`export`:

```lykn,skip
(export (macro answer () `41))
```

An explicitly exporting module keeps its other local and imported macros
private. Surface macros registered by `surface-macros` remain available.
The native compiler also accepts local macros from legacy modules with no
explicit macro exports. Use explicit exports for portable modules.

After definition, `when` expands at compile time:

```lykn
(import "@lykn/consl" consl)

(when true
  (consl:log "it works"))

(when false
  (consl:log "you should not see this"))
```

The first branch logs `it works`; the second branch emits no log.

### import-macros

Import macros from a local file or published package. Only the listed
macros are imported.

**Local file** (relative path, must end with `.lykn` or `.lyk`):

```lykn,skip
(import-macros "./lib.lykn" (when unless))
```

Rename a macro with `(alias original local)`. The older `as` spelling
is also accepted. Names retain their exact spelling.

```lykn,skip
(import-macros "./lib.lykn" ((alias answer fs:answer)))
(fs:answer)
```

**Published package** via `jsr:` or `npm:` specifier (DD-34):

```lykn,skip
(import-macros "jsr:@lykn/testing" (test is-equal ok))
```

**Bare name** resolved via the project import map in `project.json`:

```lykn,skip
(import-macros "my-macros" (my-form))
```

Resolution uses a three-tier scheme:
1. **Scheme-prefixed** (`jsr:`, `npm:`, `file:`, `https:`) — delegated
   to Deno's module resolver
2. **Bare names** — looked up in the project import map
3. **Filesystem paths** (`./`, `../`) — relative to the importing file

The macro entry point in a resolved package is found via:
1. `deno.json` field `lykn.macroEntry`
2. Fallback files: `mod.lykn`, `mod.lyk`, `macros.lykn`, `macros.lyk`,
   `index.lykn`, `index.lyk`
3. `deno.json` field `exports` if it points to a `.lykn`/`.lyk` file

### Quasiquote (`` ` ``, `,`, `,@`)

| Syntax | Meaning |
|---|---|
| `` `(if ,test ,body) `` | Template with holes |
| `,expr` | Unquote — insert value |
| `,@expr` | Splice — insert list elements |

### gensym / #gen

Hygienic symbol generation for macros:

| Syntax | Purpose |
|---|---|
| `(gensym "prefix")` | Programmatic gensym |
| `temp#gen` | Auto-gensym suffix — each unique `name#gen` in a macro body gets a fresh symbol |

---

## JS Interop

### js: namespace

Surface forms for explicit JS interop:

| lykn | JS | Notes |
|---|---|---|
| `(js:typeof x)` | `typeof x` | typeof operator |
| `(js:eq a b)` | `a == b` | Loose equality |
| `(js:call console:log "hi")` | `console.log("hi")` | Explicit method call |
| `(js:bind obj:method obj)` | `obj.method.bind(obj)` | Bind method |
| `(js:eval code)` | `eval(code)` | eval |

### Kernel form passthrough

Strict Source has explicit entrances for kernel forms; raw kernel IR examples
are not automatically Source syntax. Use the admitted `kernel:` escape for
kernel-only declarations such as `const`, `let`, `var`, `function`, and
`function*`. Surface arrows keep their Source spelling, while admitted
passthrough forms such as `yield`, `yield*`, and `for-await-of` use their
ordinary spellings. `class` and `class-expr` are native Source forms; their
`kernel:` prefixes are not admitted escapes.

---

## Raw kernel IR function reference

The table below describes compiler-facing raw kernel IR for the direct
`codegen::emit_module_js` writer. Its first-column examples are not all normal
strict Source spellings. For the declaration rows, strict Source uses
`(kernel:const ...)`, `(kernel:let ...)`, `(kernel:var ...)`,
`(kernel:function ...)`, and `(kernel:function* ...)`. Surface arrows and
admitted passthrough forms keep their actual spellings, such as `(=> ...)`,
`(yield ...)`, `(yield* ...)`, and `(for-await-of ...)`. The raw lambda row is
only a literal IR example: normal Source uses the typed
`(lambda (:any name) body...)` form, while `kernel:lambda` is not admitted.
Likewise, Source `(class ...)` and `(class-expr ...)` remain available, while
`kernel:class` and `kernel:class-expr` are not admitted. The raw codegen writer
keeps supplied `_` parameters and references literal; it does not add Source
escapes or perform Source discard preparation.

| lykn | JS | Notes |
|---|---|---|
| `(=> (a b) (+ a b))` | `(a, b) => a + b` | Arrow function |
| `(function add (a b) (return (+ a b)))` | `function add(a, b) { return a + b; }` | Declaration |
| `(lambda (a) (return a))` | `function(a) { return a; }` | Anonymous function expression |
| `(async (=> () (await (fetch url))))` | `async () => await fetch(url)` | Async wrapper |
| `(=> ((default x 0)) x)` | `(x = 0) => x` | Default parameter |
| `(function f (a (rest args)) (return args))` | `function f(a, ...args) { return args; }` | Rest parameter |
| `(function* gen () (yield 1) (yield 2))` | `function* gen() { yield 1; yield 2; }` | Generator |
| `(yield expr)` | `yield expr` | Yield value |
| `(yield* other)` | `yield* other` | Delegate to iterable |
| `(for-await-of item stream (process item))` | `for await (const item of stream) { process(item); }` | Async iteration |
| `(async (function* gen () ...))` | `async function* gen() { ... }` | Async generator |
| `(= this:x value)` | `this.x = value` | Raw assignment operator; Source class bodies use `(assign this:x value)` as shown below (DD-27) |

**Class bodies** (DD-27): Surface forms expand inside `class`
method and constructor bodies. `=` is equality, `bind` produces
`const`, `set!` works, threading macros work. Use `assign` for
`this`-property assignment in constructors.

```lykn
(class Dog ()
  (constructor (name)
    (assign this:name name))
  (greet ()
    (bind msg (template "Hi, I'm " this:name))
    (return msg)))
```

---

## Destructuring

Surface destructuring is written with `bind` (the underlying kernel form
is `const`; reach it explicitly with `(kernel:const …)` when needed).

### Object patterns

```lykn
(bind (object name age) person)
```

### Alias

```lykn
(bind (object (alias data items)) obj)
```

### Default

```lykn
(bind (object (default x 0)) point)
```

### Array patterns

```lykn
(bind (array first (rest tail)) list)
```

### Skip with _

```lykn
(bind (array _ _ third) arr)
```

In an ordinary binding pattern, `_` discards that binding value without
creating a source name; `_value` remains an ordinary name. Array-pattern `_`
is an elision, while object-pattern shorthand `_` still reads the property
named `_` and discards its value. Defaults, rest/spread operations, and nested
patterns keep their normal evaluation behavior. These binding-pattern rules
apply in public source roles including `bind`, explicit `kernel:` declarations
and loops, callable parameters, and class method parameters. The legacy
`catch` parameter uses the writer's expression grammar: in
`(catch (array _) ...)`, `_` reads the thrown array item but creates no source
binding, so `_` in the body still resolves an enclosing or global value. This
distinction describes the bare catch array slot; nested catch expressions
continue to follow their individual writer forms. The public source expander
prepares these positions while preserving their evaluation behavior. Raw
compiler entry points such as
`compile(read(...))` keep `_` literal; use a public source form for source
discard semantics. Generated ADT schema fields also keep `_` as a real field
name. An underscore in an initializer, default expression, property key/value,
assignment target or function name keeps that role's ordinary meaning.

---

## Classes (kernel forms)

`class` and `class-expr` are native Source forms and raw IR forms; they are not
admitted as `kernel:class` or `kernel:class-expr` escapes.

```lykn
(class Dog (Animal)
  (field -count 0)
  (constructor (name)
    (super name)
    (= this:-count (+ this:-count 1)))
  (speak () (return (+ this:name " barks")))
  (static (field species "Canine")))
```

| Feature | lykn | JS |
|---|---|---|
| Extends | `(class Dog (Animal) ...)` | `class Dog extends Animal { ... }` |
| Private field | `(field -count 0)` | `#_count = 0` |
| Static | `(static (field count 0))` | `static count = 0` |
| Private access | `this:-count` | `this.#_count` |

---

## Misc Kernel Forms

Parentheses in a declaration, parameter list, or match clause group source
syntax. Reader shorthands such as `#a(1 2)` and `#o((name "x"))`
produce array and object values. They also work in supported destructuring
patterns. Use ordinary parentheses for a `:constructors` list or a function
parameter group. The names `array` and `object` remain available as ordinary
names where the surrounding form permits them.

| lykn | JS | Notes |
|---|---|---|
| `(object (name "x") age)` | `{name: "x", age}` | Object literal (kernel) |
| `(array 1 2 (spread rest))` | `[1, 2, ...rest]` | Array literal (kernel) |
| `(seq a b c)` | `a, b, c` | Comma expression |
| `(typeof x)` | `typeof x` | typeof operator |
| `(debugger)` | `debugger` | Debugger statement |
| `(block stmts...)` | `{ stmts }` | Block scope |

---

## Known Gaps

The following forms appear in design documents (DD-15 through DD-21) or
the README but behave differently than documented, or are only available
in one compiler:

### JS compiler only (not in Rust compiler)

- **`#;` (expression comment)** — The `#;` reader dispatch for discarding
  the next form is implemented in the JS reader but not yet in the Rust
  reader. The Rust compiler reports `unknown dispatch character after #`.
- **`#|...|#` (block comment)** — Nestable block comments are
  implemented in the JS reader but not the Rust reader.
- **`cons`, `list`, `car`, `cdr`** — Listed in the README as data
  literals producing linked-list structures (`[1, 2]`, `[1, [2, [3, null]]]`,
  `x[0]`, `x[1]`). In the Rust compiler, these compile as ordinary
  function calls. They require user-defined runtime functions.

### Fixed in v0.4.0 (DD-22)

The following v0.3.0 issues have been resolved:

- **`=` is now strict equality** — `(= a b)` compiles to `a === b`,
  matching every Lisp dialect. Assignment is handled by named forms
  (`bind`, `reset!`, `swap!`).
- **`!=` is now strict inequality** — `(!= a b)` compiles to `a !== b`.
- **`and`/`or`/`not` are now logical operators** — `(and x y)` compiles
  to `x && y` (short-circuit), not `and(x, y)` (function call).
