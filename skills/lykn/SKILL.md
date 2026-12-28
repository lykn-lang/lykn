---
name: lykn-language-guidelines
description: |
  lykn (Lisp Flavoured JavaScript) best practices, idioms, and anti-patterns.
  Use when: writing new lykn code, converting JS to lykn, reviewing lykn for
  issues, designing lykn module APIs, working with surface forms (bind, func,
  type, match, cell, threading macros), handling errors in lykn, writing tests
  for lykn code, understanding kernel vs surface syntax, using the lykn CLI
  (compile, check, fmt), configuring the lykn toolchain, or answering lykn
  design questions. lykn compiles to clean, readable JS with no runtime
  dependencies. All code uses lykn/surface syntax targeting Deno with
  ESM-only modules and Deno's built-in linter/formatter on compiled output.
---

# lykn Skill — Language Reference

lykn is a Lisp-flavoured JavaScript — s-expression syntax compiling to clean, readable JS without a mandatory Lykn runtime library. A program can opt into source packages such as `@lykn/consl`, which compile to ordinary ESM imports. Expanding user-defined macros during CLI compilation requires Deno. lykn has two syntax layers: **surface syntax** (the recommended authoring language) and **kernel syntax** (the compilation target). All examples in this skill use surface syntax unless explicitly marked otherwise.

**Design principles**: thin skin over JS (no runtime, no invented semantics), JS-aligned naming over Lisp conventions, lisp-case→camelCase auto-conversion, functional by default (immutable bindings, controlled mutation), required type annotations on all boundaries, clean compiled output.

**Toolchain**: Deno (not Node.js), `deno lint` + `deno fmt` on compiled JS output, ESM-only modules. Lykn workflows do not require a user-managed npm install; the CLI macro evaluator uses its compiler-owned, frozen dependency lock.

For compiler-enforced protected host writes, see the [Protected host contract v1](../../docs/host-contract.md).

**Strength indicators** used throughout:

| Indicator | Meaning | Action |
|-----------|---------|--------|
| **MUST** | Required / compiler-enforced | Always follow |
| **SHOULD** | Strong convention | Follow unless specific reason not to |
| **CONSIDER** | Context-dependent | Evaluate for situation |
| **AVOID** | Anti-pattern | Do not use |

---

## Before You Do Anything

These three rules are load-bearing — violating any of them produces broken builds, broken packages, or silent data loss.

> **1. Use the lykn CLI for everything. Never reach around it. (MUST)**
>
> Run `lykn <command>` for every project operation: build, test, lint,
> format, run, publish. **Never** invoke `npm`, `deno publish`,
> `deno add`, `cargo build` (for the project), or `node` directly. The
> lykn CLI wraps these. If the wrapper seems to be missing something,
> ask before reaching around it. Common bypass patterns and the correct
> lykn equivalents:
>
> | Tempted to run | Use instead |
> |----------------|-------------|
> | `npm publish` | `lykn publish --npm` |
> | `deno publish` | `lykn publish --jsr` |
> | `npm install <x>` | add to `project.json` `imports` — Deno auto-caches online; for offline use `deno cache <spec>` |
> | `cargo build` (in a lykn user project) | `lykn build`; use `lykn dist` only when staging packages for publishing |
> | `deno run main.lykn` | `lykn run main.lykn` |
> | `deno test` | `lykn test` |
> | `deno fmt main.lykn` | `lykn fmt main.lykn` |
> | raw Deno lint/format over generated output | don't run these — compiler ensures output is formatted and lint-clean (Principle 3) |
>
> **2. Generated files are generated. Don't hand-write them. (MUST)**
>
> Never hand-write `package.json` or any file inside
> `target/lykn/dist/`. These are produced by `lykn dist` from the source
> `deno.json`. Hand-written versions get overwritten on the next dist stage
> and create silent divergence between what you committed and what
> ships. If you find yourself opening one of these in an editor, you
> are about to fight the build.
>
> **3. Source files at the package root. No `src/`. (MUST)**
>
> Place `.lykn` source files directly in the package directory:
> `packages/my-pkg/mod.lykn`, not `packages/my-pkg/src/mod.lykn`.
> `lykn dist` stages from the package root; files inside a
> top-level `src/` subdirectory are silently skipped. The dist will
> appear to build successfully but ship a package with no code. This
> is **not** stylistic — it is a load-bearing structural requirement.
>
> The user does not run `deno fmt` or `deno lint` against compiled
> output. The compiler is the only validator; bugs in compiled JS
> (malformed, ugly, or unidiomatic) are reported as compiler defects,
> not papered over post-hoc.

---

## Document Selection Guide

The inline content below is enough to write correct lykn code. Load the full guide files when you need deeper rationale, edge cases, or comprehensive examples.

Note: document paths are relative to the lykn project root.

| Task | Load These Guides |
|------|-------------------|
| **Any lykn code** | `docs/guides/09-anti-patterns.md` (always load first) |
| **New module from scratch** | `docs/guides/01-core-idioms.md`, `docs/guides/10-project-structure.md`, `docs/guides/02-api-design.md` |
| **Learning surface syntax** | `docs/guides/00-lykn-surface-forms.md`, `docs/guides/01-core-idioms.md` |
| **API design** | `docs/guides/02-api-design.md`, `docs/guides/06-functions-closures.md`, `docs/guides/05-type-discipline.md` |
| **Error handling** | `docs/guides/03-error-handling.md`, `docs/guides/07-async-concurrency.md` |
| **Refactoring JS to lykn** | `docs/guides/00-lykn-surface-forms.md`, `docs/guides/01-core-idioms.md`, `docs/guides/09-anti-patterns.md` |
| **Code review / quality audit** | `docs/guides/09-anti-patterns.md`, `docs/guides/01-core-idioms.md`, `docs/guides/08-performance.md` |
| **Writing tests (lykn DSL)** | `docs/guides/16-testing.md`, `docs/guides/03-error-handling.md` |
| **Writing tests (JS on compiled output)** | `docs/guides/12-deno/12-02-testing.md`, `docs/guides/03-error-handling.md` |
| **Type system & contracts** | `docs/guides/05-type-discipline.md`, `docs/guides/06-functions-closures.md` |
| **Values, mutation, immutability** | `docs/guides/04-values-references.md`, `docs/guides/01-core-idioms.md` |
| **Async & concurrency** | `docs/guides/07-async-concurrency.md`, `docs/guides/03-error-handling.md` |
| **Performance review** | `docs/guides/08-performance.md`, `docs/guides/07-async-concurrency.md` |
| **Documentation** | `docs/guides/11-documentation.md`, `docs/guides/05-type-discipline.md` |
| **Deno runtime** | `docs/guides/12-deno/12-01-runtime-basics.md` |
| **Lint/format (Deno built-in)** | `docs/guides/12-deno/12-01-runtime-basics.md` |
| **No-Node boundary** | `docs/guides/14-no-node-boundary.md`, `docs/guides/12-deno/12-01-runtime-basics.md` |
| **lykn CLI (compile, fmt, check)** | `docs/guides/15-lykn-cli.md` |
| **Publishing a package** | `docs/guides/15-lykn-cli.md` (ID-04d, ID-04e), `docs/guides/10-project-structure.md` (package layout for publishing) |
| **Template / i18n** | `docs/guides/17-template-and-i18n.md`, `docs/guides/01-core-idioms.md` (ID-05) |

---

## Workflows

### Writing New lykn Code

1. **Create project** (if starting fresh): `lykn new my-project`
2. **Load anti-patterns first**: Read `docs/guides/09-anti-patterns.md` — know what to avoid
3. **Load core idioms**: Read `docs/guides/01-core-idioms.md` for `bind`, naming, control flow
4. **Load topic-specific docs**: Based on what you're building (API design, async, etc.)
5. **Structure the module**: Named exports, `bind` for names in the surrounding scope, `func` for named functions
6. **Choose each binding's scope**: when drafting or refactoring, inspect consecutive declarations at the same scope. One surrounding name → single `bind`; related names needed by later pairs or sibling forms → grouped `bind`; names used only to produce one body's result → scoped `let`. Keep the group flat and sequential. Check for effects between adjacent declarations before combining them.
7. **Write code**: Type annotations on all `func` params, contracts for validation, `match` for branching on tagged data, threading macros for transformation pipelines
8. **Verify**: `lykn check <file>` for syntax, `lykn compile <file>` to inspect output
9. **Self-review**: Check against anti-patterns table before finishing
10. **When ready to publish**: see the **Publishing a Package** workflow below.

### Converting JS to lykn

1. **Load surface forms reference**: `docs/guides/00-lykn-surface-forms.md`
2. **Map declarations**: `const` → `bind`; use surface `let` for immutable body-local groups and `cell` for reassigned state; remove all `var`
3. **Map functions**: `function` → `func` (add type annotations, contracts), arrows → `fn`/`lambda`
4. **Map control flow**: `if/else` → `(if ...)`, ternary → `(? ...)`, `switch` on tagged data → `match`
5. **Map objects**: `{ key: val }` → `(obj :key val)`, `{ ...a, key: val }` → `(assoc a :key val)`
6. **Map member access**: `obj.prop` → `obj:prop`, `obj[expr]` → `(get obj expr)`
7. **Eliminate `this`**: Restructure as pure functions or use `cell` for state
8. **Verify**: `lykn check`, `lykn compile`, inspect JS output for correctness

### Code Review / Quality Audit

1. **Review binding scope**: For each name, ask who uses it and whether they need it after the current body. Keep one surrounding name as a single `bind`, group related names only when later pairs or sibling forms use them at that same scope, and choose `let` when names only feed one result. Check what each later initializer depends on, what effects cross a proposed group boundary, and whether grouping widens visibility. Leave independent declarations and interleaved effects separate.
2. **Scan for anti-patterns**: kernel forms where surface forms exist, missing type annotations, unnecessary `cell`, overuse of `js:` interop
3. **Check error handling**: No empty catches, errors wrapped with context, rejections handled
4. **Check API surfaces**: All `func` params typed, contracts for validation, consistent return types
5. **Check mutation discipline**: `cell` only where genuinely needed, `!` suffix on all mutating ops
6. **Check compiled output**: `lykn compile <file>` — output should be clean, readable JS

### Optional named-option filesystem macros

See `docs/guides/18-named-options.md` and
`docs/guides/19-filesystem-macros.md` for the opt-in producer and staging
commands. Import explicit bindings from the staged macro package.

```lykn
(import-macros "../../target/fs/current/fs/mod.lykn" ((alias read-file fs:read-file)))
```

Read and write selectors are literal keywords. Format defaults to `:text`
and mode to `:async`, which requires module top level or an explicitly async
callable. Writes also accept `:if-exists :replace` (default) or `:error`.
Expansion uses direct lexical Deno calls without a runtime schema helper.
Direct Deno promise APIs remain available when explicit promise handling is
needed.

### Publishing a Package

1. **Confirm `deno.json` has the required fields**: `name`,
   `version`, `exports`, and `lykn.kind`. Either a `license` field
   in `deno.json` *or* a `LICENSE` file at the package root is
   required for JSR; `lykn new` generates the LICENSE file by
   default, so adding a `license` field is optional.
2. **Run `lykn dist`**: stages compiled `.js`, generated
   `deno.json`, generated `package.json`, and copied `README.md`/
   `LICENSE` into `target/lykn/dist/<package>/`. Do **not** hand-write any
   file in `target/lykn/dist/`.
3. **Dry-run first**: `lykn publish --jsr --dry-run` then
   `lykn publish --npm --dry-run`. Read the output — JSR in particular
   has strict requirements that surface here.
4. **Publish**: `lykn publish --jsr` then `lykn publish --npm`.
5. **Counter-cue (read this if you're tempted to bypass):** if you
   reach for `npm publish` or `deno publish` directly, stop. Those
   commands skip `lykn dist` staging and produce a broken
   package. The lykn CLI wraps both — there is no scenario in normal
   project work where calling them directly is correct.

---

## Bindings & Mutation

- **`bind` for surrounding-scope values** — immutable by default. No `const`/`var` in surface syntax. **MUST**
- **Type annotation on `bind`** (DD-24): `(bind :number result (compute))`. Non-literal initializers get runtime type checks (same checks as `func`/`fn`). Literal initializers are verified at compile time (no runtime check). Type-incompatible literals are compile errors. Stripped by `--strip-assertions`. **SHOULD**
- **Grouped `bind` for related surrounding-scope values** (D-2608-LBND): one `(bind ...)` may contain several sequential name/value pairs. Later initializers can reference earlier names. Typed pairs use `:type name value` inside the group. Use `let` when the group belongs only to one body. Group module-level values only when later definitions deliberately share them, and add a brief comment explaining why the related group needs module scope. Independent module declarations need no routine comment. **SHOULD**
- **Surface `let` for body-local sequential values**: `(let (name value next-name next-value) body...)` creates immutable bindings visible to later initializers and the body, then discards their lexical scope. Each initializer runs before its own name is introduced. Typed pairs, destructuring patterns, defaults, discards and rest patterns are supported; each initializer runs once. Use `cell` for mutation; `kernel:let` remains the explicit mutable declaration escape.
- **`cell` for controlled mutation**: `(bind counter (cell 0))`. **MUST** use `cell` when mutation is needed; reserve `kernel:let` for explicit JavaScript declaration interop.
- **`swap!` to update**: `(swap! counter (fn (:number n) (+ n 1)))`. The `!` suffix signals mutation. **MUST**
- **`multi-set!` for ordered ordinary field writes**: `(multi-set! ((record:label "Canopy") (record:description (template "Open " record:label))))`. Clauses run top to bottom as statements; later writes observe earlier ones. A thrown write stops the group after completed earlier writes. Use for related writable fields when their order matters.
- **`multi-swap!` for ordered cell updates**: `(multi-swap! ((counter (fn (:number n :number amount) (+ n amount)) 2) (reported (fn (:number n) (+ n (express counter))))))`. Each updater receives the current cell value followed by its clause arguments. A cell may appear repeatedly, and later clauses observe prior updates. Groups are statements with no expression result; a thrown updater stops later clauses while preserving completed earlier updates.
- **`reset!` to replace**: `(reset! counter 0)`. **MUST**
- **`express` to read**: `(express counter)` reads the cell's current value. **MUST**
- **Keywords for string values**: `:name` compiles to `"name"`. Use keywords as object keys, enum-like values, and form labels. **MUST**
- **lisp-case for all identifiers**: `my-function` → compiles to `myFunction`. **MUST**

```lykn
(import "@lykn/consl" consl)
;; Immutable binding — no type annotation needed for literals
(bind greeting "hello")
(bind max-retries 3)

;; Type annotation — runtime check on non-literal (DD-24)
(bind :number result (compute-something))

;; Related values that feed one result — sequential and body-local
(let
  (email record:email
   role (?? record:role "user")
   label (role-label role))
  (obj :email email :role role :label label))

;; Related names used by a later sibling function — surrounding scope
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

;; Body-local values — each initializer runs before its own binding exists
(let (amount 4
      doubled (* amount 2))
  (+ amount doubled))

;; Mutation via cell
(bind counter (cell 0))
(swap! counter (fn (:number n) (+ n 1)))
(consl:log (express counter))  ;; => 1
(reset! counter 0)
```

The compiler emits an ESM import and runtime type-check helpers where needed.
The body-local `let` groups lower into nested blocks that preserve
initializer-before-binding scope; the generated temporary names are private
implementation details. The grouped rate example follows
`examples/surface/account-transitions.lykn`; the sequential awaited group in
`examples/surface/fish-messages.lykn` preserves request order. Keep listener
setup, sends, and awaits separate when effects interleave, as in
`examples/surface/message-channel.lykn`.

> **Note (DD-24):** `bind` type annotations are enforced at runtime for
> non-literal initializers. Literal initializers are verified at compile
> time (no runtime check emitted). Type-incompatible literals are compile
> errors. All `bind` type checks are stripped by `--strip-assertions`.

---

## Functions

- **`func` for named functions**: keyword-labeled clauses, required type annotations, optional contracts. **MUST**
- **`fn` for anonymous functions**: positional typed params, arrow function output. **SHOULD**
- **`lambda` for anonymous functions**: exact alias for `fn` — same output (arrow function). **CONSIDER**
- **All params require type annotations**: bare symbols in param lists are compile errors. `:any` is the explicit opt-out. **MUST**
- **Contracts with `:pre` / `:post`**: runtime validation, stripped by `--strip-assertions`. **SHOULD**
- **`:returns` for return type checking**: runtime check on return value. **SHOULD**
- A `:returns :void` annotation disables automatic last-expression returns and
  return-type checking. Explicit `return` statements keep their normal
  behavior. Value annotations on bindings, parameters, fields, and generator
  yields cannot use `:void`. **MUST**
- **Multi-clause `func`**: arity + type dispatch. Overlap is a compile error. **CONSIDER**
- **Zero-arg shorthand**: `(func name (body-expr))` for simple functions. **SHOULD**
- **Destructured params** (DD-25): `(object ...)` or `(array ...)` patterns in `:args` with per-field type annotations. Idiomatic for named/keyword parameters. **SHOULD** for 3+ related params.
- **Defaults in destructured params** (DD-25.1): `(default :type name value)` inside destructuring patterns. **SHOULD**
- **Nested destructuring** (DD-25.1): `(alias :type name (object/array ...))` for nesting in object params. Array nesting is positional. **CONSIDER**

```lykn
;; Full func with contracts
(func divide
  :args (:number a :number b)
  :returns :number
  :pre (!= b 0)
  :body (/ a b))

;; Zero-arg shorthand
(func now (Date:now))

;; Anonymous function
(bind doubled (fn (:number x) (* x 2)))

;; Destructured params — named/keyword argument pattern
(func connect
  :args ((object :string host :number port (default :boolean ssl true)))
  :body (open-connection host port ssl))
;; Called as: (connect (obj :host "localhost" :port 5432))

;; Multi-clause dispatch
(func describe
  :args (:string s)
  :body (template "string: " s))
(func describe
  :args (:number n)
  :body (template "number: " n))
```

**Built-in type keywords**: `:number` (excludes NaN), `:string`, `:boolean`, `:function`, `:object`, `:array`, `:symbol`, `:bigint`, `:any`, `:void`, `:promise`.

Prefer `(:-> (input-types...) result-type)` for an exact function type.
`(:function (input-types...) result-type)` is an equal spelling and
existing annotations need no migration. Bare `:function` promises only
callability. The threading form `->` and named declaration's `:returns`
retain their meanings.

For a locally stored callback, use a complete signature such as
`(:-> (:number) :number)` when its input and result must agree
with that type. An unannotated alias retains proved signature facts.
An alias of a broad `:function` or `:any` cannot restore that proof. A known finite
immutable offset can support arithmetic proof; arbitrary numbers can be
infinite. Broad factory returns remain callable without an inferred exact
signature. See [Guide 06](../../docs/guides/06-functions-closures.md#store-one-exact-callback-signature)
and [the runnable lesson](../../examples/surface/stored-functions.lykn).

For a local factory that proves its returned closure, use an exact
`:returns (:-> (:number) :number)` signature. Each generic factory
call fixes one instance, with stable scalar capture evidence for number,
string and boolean values. Aliases to mutable objects cannot establish capture lifetime.
See [returned closures](../../examples/surface/returned-closures.lykn) and
[Guide 06 ID-09](../../docs/guides/06-functions-closures.md#id-09-factory-functions-that-return-closures).

---

## Generators

- **`genfunc` for named generators**: keyword-labeled clauses like `func`, plus `:yields :type` for per-yield runtime checks. **SHOULD**
- **`genfn` for anonymous generators**: like `fn` but produces `function*`. Optional `:yields :type`. **SHOULD**
- **`yield` / `yield*`**: kernel forms, used inside generator bodies. `yield*` delegates to another iterable. **MUST** use inside `genfunc`/`genfn`/`function*` only.
- **`for-await-of`**: kernel form for async iteration. **MUST** use inside `async` context.
- **Async generators**: `(async (genfunc ...))` composes naturally. **CONSIDER**

```lykn
;; Typed generator with :yields runtime checks
(genfunc range
  :args (:number start :number end)
  :yields :number
  :body
  (for (let i start) (< i end) (+= i 1)
    (yield i)))

;; Anonymous generator
(bind gen (genfn () (yield 1) (yield 2)))

;; Async generator
(async (genfunc fetch-pages
  :args (:string url)
  :body
  (let page 1)
  (while true
    (bind response (await (fetch (template url "?page=" page))))
    (bind data (await (response:json)))
    (if (= data:results:length 0) (return))
    (yield data:results)
    (+= page 1))))
```

---

## Types & Pattern Matching

- **`type` for algebraic data types**: local owner namespaces with named cases and typed fields. **SHOULD**
- **Exporting an owner**: `(exports (type Counter))` names an existing monomorphic declaration. For a parameterized owner, see the source-backed producer setup in guide 15. **MUST**
- **Constructor lists**: every `type` requires `:constructors` followed by a nonempty list of cases. A bare case is a singleton. A fielded case has its own parentheses inside the list, as in `(type Counter :constructors ((Count :number count)))`. Construct with `(Counter:Count 3)` and select a case with a `match` pattern such as `(Counter:Count n)`. **MUST**
- **Parameterized owners**: write the parameters in the head, such as `(type (Option T) :constructors ((Some :T value) None))`. **MUST**
- **`match` for exhaustive pattern matching**: for a proved local family, include its variants or an unguarded wildcard `_`; a direct `:any` input needs an open-value fallback. **MUST**
- **`match` is an expression**: returns a value. **SHOULD** use as expression rather than statement when possible.
- **`cond` for ordered predicate/result decisions** (D-2608-COND): use `:else` in value position. **SHOULD** for three or more non-structural branches.
- **`if-let` / `when-let`**: conditional binding — test a pattern and bind in one step. **SHOULD**
- **Constructor patterns**: `(Option:Some v)` selects the `Some` case from the local `Option` family. **MUST** name the owner in ADT patterns; use `obj` for structural object checks.

```lykn
(import "@lykn/consl" consl)
;; Define a type
(type Option
  :constructors ((Some :any value) None))

;; Construct values
(bind found (Option:Some 42))
(bind missing Option:None)

;; Exhaustive pattern matching
(bind result
  (match found
    ((Option:Some v) (+ v 1))
    (Option:None 0)))

;; Conditional binding
(if-let ((Option:Some user) (find-user id))
  (greet user)
  "not found")

(bind label
  (cond
    ((= role "admin") "Administrator")
    ((= role "editor") "Editor")
    (:else "User")))

;; when-let (no else branch)
(when-let ((Option:Some user) (find-user id))
  (consl:log user:name))
```

---

## Objects & Immutable Updates

- **`obj` for object construction**: keyword-value pairs. **MUST**
- **`assoc` for immutable field update**: spread-based, original unchanged. **MUST**
- **`dissoc` for immutable field removal**: original unchanged. **SHOULD**
- **`conj` for immutable collection append**: works with arrays. **SHOULD**
- **Keywords as keys**: `:name` compiles to `"name"` — use keywords, not quoted strings. **MUST**

```lykn
;; Object construction
(bind user (obj :name "Alice" :age 30))

;; Immutable update — original unchanged
(bind updated (assoc user :age 31))

;; Remove a field
(bind safe (dissoc user :password))

;; Append to array
(bind items #a(1 2 3))
(bind more (conj items 4))
```

The compiler emits an ESM import, a plain object literal, a spread-based
immutable update, rest destructuring for `dissoc`, and a copied array for
`conj`.

---

## Threading Macros

- **`->` (thread-first)**: pipes a value through a series of transformations, inserting as first argument. **SHOULD**
- **`->>` (thread-last)**: inserts as last argument. **SHOULD**
- **`some->` / `some->>` (nil-safe threading)**: short-circuits on `null`/`undefined`. Replaces `?.` chaining. **SHOULD**
- **Method calls in threading**: `(:method-name)` calls a method on the threaded value in thread-first position. Thread-last inserts the value as the last argument of a function call. Use a data-last wrapper for a receiver method. **MUST**

```lykn
;; Thread-first: x is inserted as first arg at each step
(-> 5 (+ 3) (* 2))   ;; => (5 + 3) * 2 = 16

;; Thread-last: a local function accepts the collection last
(func scale-items :args (:number factor :array items) :returns :array
  :body (items:map (fn (:number n) (* n factor))))
(->> #a(1 2 3) (scale-items 2))  ;; [2, 4, 6]

;; Method call in threading position
(bind user (obj :name "Duncan"))
(-> user (get :name) (:to-upper-case))

;; Nil-safe threading (replaces ?. chains)
(func prefix-text :args (:string label :string value) :returns :string
  :body (template label value))
(some->> "x" (prefix-text "A") (prefix-text "B")) ;; BAx
(some->> null (prefix-text "A")) ;; null
```

Threading evaluates the supplied value immediately. Save a typed `fn`
for repeated calls, or use a local two-stage composer when stages are
supplied independently. `(>>> first next)` saves ordinary composition.
`(>=> first next)` saves Kleisli composition for stages returning a
common kind of container. `(>>= wrapped next)` binds a wrapped value to
the next function. For Result and Option, `Err` and `None` skip the next
stage, while `Ok` and `Some` pass their payloads, including zero or false.
Select the compiler-provided lexical bindings with
`(import "@lykn/fp" (>>> >>= >=>))`. The import is erased from output.
For contextual selection, the checked owner declares its implementation
with `:implements ((>>= and-then))` and supplies the matching generic
`and-then` function. An imported owner also requires its checked
callable from the same source through a resolved module manifest.
The guide contrasts a local composer with the checked lexical form.
Parameterise over the things that belong to the caller. Make concrete
the things that belong to the domain. For example, an application can
fix the reason in `InvalidRetries` to `RetryError`. A library can leave
the reason in `InvalidValue` to its caller with `(ConfigError E)`.
See [Guide 06, ID-27](../../docs/guides/06-functions-closures.md#id-27-threading-and-saved-composition)
and [saved composition](../../examples/surface/saved-composition.lykn).
Explicit partials fix arguments in a closure. Bind a scalar snapshot
outside the body for one-time evaluation, and read a cell with `express`
inside the body for current state. A parameter `_` discards its argument.

---

## Colon Syntax & Member Access

- **Colon for member access**: `consl:log` → `consl.log`. Ordinary Lykn console operations use the explicitly imported `consl` package; `console:log` is still a native host call when a compiler/kernel specimen specifically needs it. **MUST**
- **Chained access**: `a:b:c` → `a.b.c`. **MUST**
- **`get` for computed access**: `(get obj expr)` → `obj[expr]`. **MUST**
- **Leading colon = keyword**: `:name` → `"name"`. Reader-level type. **MUST**
- **`js:` namespace for JS interop**: escape hatch for JS features not in surface syntax. Greppable, auditable. **SHOULD** use sparingly.

```lykn
(import "@lykn/consl" consl)
;; Member access
(consl:log "hello")             ;; => consl.log("hello")
(bind len my-array:length)      ;; => const len = myArray.length

;; Computed access
(bind item (get my-array 0))    ;; => const item = myArray[0]

;; JS interop escape hatch
(js:eq value null)              ;; => value == null (loose equality)
```

---

## Console Output and Helper Selection

When the local source package is available, import the supported default
binding once and use `consl:*` for ordinary Lykn console operations. The
package is not published yet; use the [local package setup](../../lib/consl/README.md#local-package-resolution).

```lykn
(import "@lykn/consl" consl)
(bind user (obj :name "Ada"))
(bind first-name "Grace")

;; Same path, one result per call: pass raw values and keep native inspection.
(consl:log-lines #a(user first-name))

;; A common unary formatter runs and logs each value before the next value.
(func user-line :args (:string name) :returns :string :body
  (template "User: " name))
(consl:log-lines-with user-line #a("Ada" "Grace"))

;; Multiple arguments remain one native console entry.
(consl:log "request failed:" 404 (obj :code "NotFound"))
```

Use helpers only when their boundary matches the original execution path.
`log-lines` consumes its iterable one item at a time. With an array literal,
the array elements are evaluated before the helper call; keep direct calls if
an element can have an effect or throw before an earlier log. `log-lines-with`
calls a unary formatter, logs its single result as one native argument, and
then advances. Keep branches, separate callbacks, and loop bodies as written
when they teach distinct control flow. Do not join, stringify, or spread
variadic arguments to imitate native logging. The browser text/lykn development
shim cannot execute static imports; package-backed browser modules use compiled
ESM with an import map. Preserve native console calls in compiler/reader
specimens, host tests, and quoted historical source when the native call itself
is the subject.

## Modules

- **ESM only**: `import`/`export` forms. No `require()`, no CommonJS. **MUST**
- **Named module exports** (D-2608-XPRT): prefer top-level `(exports name1 name2 ...)` after or before declarations. Names must be top-level runtime bindings. **MUST**
- **Inline export compatibility**: `(export (func ...))`, `(export (bind ...))`, and `(export (type ...))` remain accepted for 0.6.0 compatibility, but do not use them as the default teaching style. **CONSIDER**
- **`mod.lykn` as barrel**: use `mod.lykn` for package/API re-exports from sibling modules; use `(exports ...)` to expose names defined in the current module. **SHOULD**
- **Import with binding list**: `(import "./module.js" (name1 name2))`. **MUST** — path first, then bindings.
- **Supported package default import**: `(import "@lykn/consl" consl)` binds the source package's default export. Import it once per module when available; do not use a star import or assume an implicit global. The package is currently unpublished; follow the [local setup](../../lib/consl/README.md#local-package-resolution).
- **`alias` for rename**: `(import "./module.js" ((alias original renamed)))`. **SHOULD**
- **File extensions required** on local imports. **MUST**
- **No `export *` or `import * as` namespace imports**: banned by design. The specific default `consl` package import above is supported and is not a namespace import. **MUST**

```lykn
;; Import — path first, then bindings
(import "@std/path" (join))
(import "./auth/mod.js" (login logout))

;; Module-level exports
(exports greet VERSION)

(func greet
  :args (:string name)
  :returns :string
  :body (template "Hello, " name))

(bind VERSION "0.6.0")

;; Barrel re-export in mod.lykn
(export "./auth/session.js" (names login logout))
```

---

## Error Handling

In `func`/`fn`/`lambda` result tails, `try` and selected `catch` branches
implicitly return their final value. Normal `finally` preserves it; the final
cleanup expression is statement-only. Explicit abrupt cleanup overrides the
incoming completion. For affected checked clauses, finalizers settle before
return type then postcondition checks, once on the surviving return. Keep source
awaits, local capture and TDZ behavior. Reachable valueless checked tails remain
diagnostics; explicit undefined remains a real checked value. This admits only
function result tails, not arbitrary expression try, and leaves generators alone.

- **`throw` only `Error` instances**: `(throw (new Error "message"))`. **MUST**
- **`try`/`catch`/`finally`**: kernel forms used directly in surface code. **MUST**
- **`Error.cause` for chaining**: `(throw (new Error "msg" (obj :cause err)))`. **SHOULD**
- **Never empty catches**: handle, rethrow, or both. **MUST**
- **`match` for error dispatch**: pattern match on error type for typed error handling. **CONSIDER**

```lykn
;; Error handling
(try
  (bind raw (await (Deno:read-text-file path)))
  (JSON:parse raw)
  (catch err
    (throw (new Error
      (template "Failed to load config from " path)
      (obj :cause err)))))

;; Guard clause with contract
(async
  (func fetch-user
    :args (:string id)
    :returns :any
    :pre (not (js:eq id null))
    :body (await (fetch (template "/api/users/" id)))))
```

---

## Async & Concurrency

- **`(async ...)` wrapper**: marks a callable as async. **MUST**
- **`(await expr)` unary**: await a promise in an async callable or at
  ESM module level. Native and public compilation reject suspension in synchronous
  nested callables, formal initializers and class field initializers. A
  nested async callback has its own context. **MUST**
- **Top-level `await`**: works directly in ESM modules. **SHOULD**
- **`Promise:all` for parallel ops**: never sequential `await` on independent calls. **SHOULD**
- **`AbortController` for cancellation**: every `fetch` in production should accept a signal. **SHOULD**

```lykn
;; Async function
(exports fetch-data)

(async (func fetch-data
  :args (:string url)
  :returns :promise
  :body (bind response (await (fetch url)))
        (if (not response:ok)
          (throw (new Error (template "HTTP " response:status)))
          (await (response:json)))))

;; Parallel operations
(bind #a(users posts)
  (await (Promise:all #a((fetch-users) (fetch-posts)))))
```

---

## Classes

Classes are available but de-emphasized in surface lykn. Prefer `type` + `func` for new designs. Use `class` for JS interop, framework requirements, or when `instanceof` checking is needed.

- **Surface forms expand in class bodies** (DD-27): `bind`, `=` (equality), `set!`, threading macros, `obj`, and all other surface forms work inside methods and constructors. **MUST** understand this.
- **`assign` for this-property assignment** (class body only): `(assign this:x value)` → `this.x = value`. Use in constructors. Compile error outside class bodies — use `set!` for mutation elsewhere. **MUST** (not `=`, which is equality).
- **Private fields via `-` prefix**: `-count` compiles to `#_count`. **MUST** for encapsulation.
- **`this` available inside class bodies**: surface forms eliminate `this` elsewhere, but inside `class` bodies it's available for property access.

```lykn
;; Class with surface forms in methods (DD-27)
(class Dog (Animal)
  (constructor (name breed)
    (super name)
    (assign this:breed breed))
  (speak ()
    (bind greeting (template this:name " says woof"))
    (if (= this:breed "poodle")
      (return (template greeting " (fancy)"))
      (return greeting))))

;; Prefer type + func for new designs
(type Counter :constructors ((Count :number count)))

(func increment
  :args (:Counter c)
  :body (Counter:Count (+ c:count 1)))
```

---

## Data Literals & Sugar

| lykn | JS | Notes |
|------|-----|-------|
| `#a(1 2 3)` | `[1, 2, 3]` | Array literal |
| `#o((name "x") (age 42))` | `{name: "x", age: 42}` | Object literal (kernel-style) |
| `#16rff` | `255` | Hex radix literal |
| `#2r11110000` | `240` | Binary radix literal |
| `#; expr` | *(discarded)* | Expression comment (JS compiler only; not in Rust CLI) |
| `#\| ... \|#` | *(discarded)* | Nestable block comment (JS compiler only; not in Rust CLI) |
| `(template "hi " name)` | `` `hi ${name}` `` | Template literal |
| `(tag html (template ...))` | `` html`...` `` | Tagged template |
| `(regex "^hello" "gi")` | `/^hello/gi` | Regular expression |

Use ordinary parentheses for structural groups such as `:constructors`
and `:args`. `#a` and `#o` introduce array and object literals and can
also appear in supported destructuring patterns.

---

## Anti-Patterns to AVOID

These are the most common mistakes in lykn code, especially when converting from JS or in AI-generated output.

| Anti-Pattern | Fix |
|---|---|
| Using kernel forms when surface forms exist (`const` instead of `bind`, `function` instead of `func`) | Always use surface forms for new code |
| Missing type annotations on `func`/`fn` params | All params require type keywords; `:any` is the opt-out |
| Forgetting `express` when reading a cell | `(express counter)`, not just `counter` (which is the cell object) |
| Using `cell` when immutability works | Prefer `bind` + `assoc`/`dissoc`/`conj` for data transforms |
| Overusing `js:` interop | `js:` is an escape hatch, not a primary tool; keep it greppable and rare |
| camelCase in lykn source | Use lisp-case: `my-function`, not `myFunction`. Compiler auto-converts. |
| Quoted strings as object keys | Use keywords: `(obj :name "x")`, not `(obj "name" "x")` |
| Using `===`/`==` kernel operators directly | Use `(= a b)` for equality — it compiles to `===`. Use `(js:eq x null)` for the `== null` idiom. |
| Using `&&`/`\|\|`/`!` kernel operators directly | Use `(and a b)`, `(or a b)`, `(not x)` — the surface operators. They compile to `&&`/`\|\|`/`!`. |
| Sequential `await` on independent ops | `(await (Promise:all #a(...)))` for parallel |
| Empty `catch` blocks | Handle, rethrow, or both |
| `import-macros` without explicit binding list | Always specify which macros you're importing |
| Bare symbols in destructuring without type context | Add type annotations where the compiler expects them |
| Using `object` (kernel) instead of `obj` (surface) for construction | `obj` uses keyword syntax; `object` is the kernel form |
| Assuming `bind` type annotations on literals generate runtime checks | Literal annotations are verified at compile time — no runtime check emitted. Non-literal annotations DO generate runtime checks (DD-24). |

**Run the linter.** `lykn lint <paths>` catches many of these on lykn **source**
(not the compiled JS): the anti-pattern rules above (`no-require`, `no-eval`,
`parseint-radix`, `prefer-surface-operators`, `for-in-on-arrays`, `no-arguments`,
…) plus `shadowing` (a binding that shadows an enclosing one). It is
resolution-aware — a param named after a form (`parseInt`, `array`) is a call to
your binding, not a false positive. Exit `0` clean / `1` findings / `2` usage;
`.lyk` kernel files are exempt. Each rule maps to a `09-anti-patterns.md` entry
labelled **Linted (`rule`)**. (This is separate from `deno lint`, which lints
the compiled JS output.)

**`?` vs `if` (DD-50 Rule 5):** prefer `?` for expression position; prefer `if` for statement position. The compiler treats them as functionally equivalent in expression position; the explicit form communicates intent at source level. For LLM-generated code, treat this as a hard rule (always use `?` in expression position, always use `if` in statement position).

---

## Naming Conventions

| Element | Convention | Example |
|---------|-----------|---------|
| Bindings, functions | lisp-case | `get-user-name`, `max-retries` |
| Type and case names | PascalCase | `Option`, `Some` (as `Option:Some`), `HttpError` |
| Type names | PascalCase | `Option`, `Result` |
| Keywords | lisp-case with `:` prefix | `:first-name` → `"firstName"` |
| Mutation ops | `!` suffix | `swap!`, `reset!` |
| Predicate functions | `?` suffix | `even?`, `valid?` |
| Private class fields | `-` prefix | `-count` → `#_count` |
| Module files | kebab-case `.lykn` | `http-client.lykn` |

**AVOID** weasel names: `Manager`, `Service`, `Handler`, `Utils`, `Data`, `process`, `handle`.

### Identifier Mapping Details (DD-49)

**Predicate prefix detection:** when a `?`-suffix identifier already starts with `is-`, `has-`, `can-`, `should-`, `will-`, `does-`, `was-`, or `had-`, the compiler strips the `?` and emits the camelCase form without prepending `is-`. So `has-items?` → `hasItems` (not `isHasItems`). Otherwise, the compiler prepends `is-` then camelCases: `valid?` → `isValid`.

**Embedded punctuation abbreviations:**

| Character | Abbreviation | Example |
|---|---|---|
| `?` (mid/leading) | `QMARK` | `func?-thing` → `funcQMARKThing` |
| `!` (mid/leading) | `BANG` | `set!-state` → `setBANGState` |
| `*` | `STAR` | `*globals*` → `STARGlobalsSTAR` |
| `+` | `PLUS` | `+constant+` → `PLUSConstantPLUS` |
| `=` (mid/leading) | `EQ` | (rare) |
| `<` / `>` | `LT` / `GT` | (rare in identifiers) |
| `&` | `AMP` | `&rest` → `AMPRest` |
| `%` | `PCT` | (rare) |
| `/` | `SLASH` | `path/to` → `pathSLASHTo` |
| `->` | `To` | `string->json` → `stringToJson` |
| `<-` | `From` | `json<-string` → `jsonFromString` |

Note: `$` is NOT in the abbreviation table — it's a valid JS identifier character (per ECMAScript spec) and passes through unchanged.

**Macro-name overrides:** the threading macros `->` and `->>` (the language-primitive forms, not embedded in longer identifiers) compile to `threadFirst` and `threadLast` respectively. These are language-design names rather than mechanical-rule outputs.

See [DD-49](https://github.com/lykn-lang/lykn/blob/planning/project01-mvp/arc12-identifier-mapping/artifacts/design/06-final/0049-identifier-mapping-lykn-js.md) for full rationale.

---

## lykn CLI

The `lykn` binary is the primary tool. Single binary wraps compilation, Deno test/lint/run, and publishing.

```sh
# Create a new project
lykn new my-app

# Compile to JS
lykn compile main.lykn -o main.js

# Strip type checks (production)
lykn compile main.lykn --strip-assertions -o main.js

# Run a .lykn file directly
lykn run packages/myapp/main.lykn

# Run tests
lykn test

# Test documentation examples (Markdown `lykn` fences by default)
lykn test --docs docs/guides/

# Opt into another Markdown fence tag, such as the 0.6.0 book's `lisp` fences
lykn test --docs src --fence lisp

# Lint lykn SOURCE for anti-patterns (not the compiled JS)
lykn lint packages/ examples/ test/

# Syntax check
lykn check main.lykn

# Format
lykn fmt -w main.lykn

# Preview provable missing :returns annotations. Keep :args as authored.
lykn fmt --add-missing-returns main.lykn

# Save the reviewed edits and normal formatting
lykn fmt --add-missing-returns --write main.lykn

# Publish to JSR / npm
lykn publish --jsr
lykn publish --npm
lykn publish --npm --dry-run
```

The opt-in return suggestion uses definition-local evidence, including
immutable bindings, agreeing constructor branches and simple typed closures.
It leaves uncertain arithmetic, effects and later-use specialization alone.
For applied types and exact function results, write `:args ()` on zero-argument
functions to keep the suggested source portable. See Guide 15 for limits.

### Project-local executable commands

Projects may explicitly register executable commands in `project.json`:

```json
{
  "lykn": {
    "plugins": {
      "version": 1,
      "commands": [
        {
          "name": "test-plugin",
          "summary": "Run the example tool",
          "provider": {
            "kind": "executable",
            "program": "./tools/test-plugin",
            "args": []
          }
        }
      ]
    }
  }
}
```

Use `lykn plugin list` to inspect registrations and `lykn test-plugin
test-command` to invoke one. Root help lists sorted summaries; provider help is
forwarded by `lykn test-plugin --help`. The configured program path is explicit
and relative paths resolve from the project root; Lykn does not search `PATH`.
Configured prefix arguments precede the unchanged native command tail. The
child runs in the project root and receives `LYKN` and a JSON
`LYKN_PLUGIN_CONTEXT` with the version, command, project root, original
invocation directory and actual Lykn executable path.

The catalogue also supports a `lykn-project` provider in a distinct local
project. Its registration names an exact workspace package and public export
key. Invocation builds the provider with the actual Lykn host, then runs the
selected program with provider config and consumer-root cwd. `runtimeArgs` are
explicit consumer-owned Deno flags; provider config, lock and local import
overlay remain provider-owned. A failed build cannot fall back to stale output.
Catalogue help/list stay metadata-only. Core commands and aliases remain
reserved, invalid registrations are isolated, and neither provider kind gets
implicit permissions. See `docs/guides/15-lykn-cli.md` for the schema, allowed
flags, config ownership and failure behavior.
For a runnable separate provider/consumer workflow and its foreground process
lifecycle boundary, see [`examples/plugins/README.md`](../../examples/plugins/README.md).
For authoring a compiled provider package with a static descriptor and declared
assets, see ID-04h in `docs/guides/15-lykn-cli.md` and the
[`package-provider` example](../../examples/plugins/package-provider/README.md).
For registering a pinned published provider command, preparing its verified
package cache and applying explicit consumer-owned runtime grants, see ID-04i
and the [`package-consumer` example](../../examples/plugins/package-consumer/README.md).

For a reversible local source override of a registered package command, use
`lykn plugin link NAME PROVIDER_PROJECT` and `lykn plugin unlink NAME` as
described in ID-04j of `docs/guides/15-lykn-cli.md`. A repeatable
`--runtime-arg=ARG` replaces the committed consumer registration's runtime
policy for that local selection; it never imports permissions from provider
metadata. Link and unlink keep the consumer's package pin and lock unchanged.

### Build from source

```sh
mkdir -p ./bin
cargo build --release && cp ./target/release/lykn ./bin
```

### Project config

The CLI auto-discovers `project.json` by walking up from the current directory. This is the workspace root config that maps imports and defines tasks.

When CLI compilation expands user-defined macros, the evaluator uses Lykn's
embedded `packages/lang/deno.json` and frozen `deno.lock` (which pins
`astring` 1.9.0). The caller's arbitrary Deno configuration is not passed
through. Lykn's intentional `import-macros` resolution tiers still apply.
This describes the CLI evaluator; it does not change public-JavaScript or
browser macro entry points, or the separate nested `deno info` and remote
macro-fetch path.

---

## Deno Runtime & Testing

lykn targets Deno exclusively. The compiled JS output runs in Deno with ESM-only modules.

- **Deno APIs**: `Deno.readTextFile`, `Deno.serve`, `Deno.env.get()`, etc. **MUST**
- **Web Platform APIs**: `fetch`, `Request`, `Response`, `URL`, `AbortController`, `structuredClone`. **SHOULD**
- **Permissions**: `--allow-net`, `--allow-read`, etc. Never `--allow-all` in production. **MUST**
- **Testing**: `Deno.test()` + `@std/assert`. Test files named `*_test.js` (on compiled output) or `*_test.lykn`. The lykn testing DSL (`import-macros "testing"`) provides `test`, `suite`, `step`, and assertion macros that compile to `Deno.test()` + `@std/assert`. Documentation tests use Markdown `lykn` fences by default; use repeatable `lykn test --docs PATH --fence TAG` only when a document intentionally uses another fence tag for Lykn code. See `docs/guides/16-testing.md`. **MUST**

---

## Linting & Formatting (Deno Built-in)

Deno's built-in `deno lint` and `deno fmt` operate on compiled JS output. The lykn formatter (`lykn fmt`) handles `.lykn` source formatting.

- **Pipeline**: `.lykn` → `lykn compile` → `.js` → `deno lint` + `deno fmt` → results. **MUST**
- **No external tools needed**: `deno lint` and `deno fmt` are built into the Deno binary. **MUST**
- **Configure via `deno.json`**: lint rule exclusions and format options go in `deno.json`. **SHOULD**

---

## No-Node Boundary

lykn targets Deno exclusively. The same no-Node boundary from the JS guides applies:

| Node.js Pattern | Replacement |
|----------------|-------------|
| `require()` | ESM `import` (lykn: `(import ...)`) |
| `module.exports` | ESM `export` (lykn: `(export ...)`) |
| `package.json` | `project.json` (workspace root) + `deno.json` (per package) |
| `node_modules` | Global cache via `jsr:`/`npm:` specifiers |
| `process.env` | `Deno:env:get` in lykn |
| `__dirname` | `import:meta:dirname` in lykn |
| `Buffer` | `Uint8Array` + `TextEncoder`/`TextDecoder` |
| Jest / Mocha | `Deno.test()` + `@std/assert` |
| ESLint + Prettier | `deno lint` + `deno fmt` on compiled output, `lykn fmt` on source |

---

## Kernel vs Surface: When to Use Kernel Forms

Surface syntax covers the vast majority of use cases. Drop to kernel forms only when:

1. **JS interop requires it**: a JS construct with no surface equivalent
2. **Class bodies**: `class` is a kernel form; method bodies use kernel syntax
3. **Low-level control flow**: `switch`, `for`, `do-while`, `label` — kernel forms. In `(do-while test body...)`, the test comes first and every later form is a statement in the body.
4. **Debugging**: `(debugger)` is a kernel form
5. **The `js:` escape hatch isn't enough**: very rare

When mixing, surface forms can contain kernel forms freely. The compiler handles the boundary.

---

## Worked Examples

### Task: "Write a module that fetches and caches API responses"

1. **Load**: `docs/guides/09-anti-patterns.md`, `docs/guides/01-core-idioms.md`, `docs/guides/07-async-concurrency.md`
2. **Apply**:
	   - `(bind cache (new Map))` for the cache
	   - `(exports fetch-cached)` plus `(async (func fetch-cached ...))` with `:string url` param, typed
   - Contract: `:pre ((not (js:eq url null)) "url is required")`
   - `(if-let ((Option:Some cached) (find-in-cache url)) cached (do-fetch url))` pattern
   - `(await ...)` for async, `AbortSignal` via options parameter
   - `(try ... (catch err (throw (new Error msg (obj :cause err)))))` for error chaining

### Task: "Define a result type with success/failure handling"

1. **Load**: `docs/guides/05-type-discipline.md`, `docs/guides/06-functions-closures.md`
2. **Apply**:
   - `(type Result :constructors ((Ok :any value) (Err :string message)))` — local algebraic data type
   - `(func map-result :args (:Result r :function f) :returns :Result :body (match r ((Result:Ok v) (Result:Ok (f v))) ((Result:Err e) (Result:Err e))))` — owner-qualified match and construction
   - `(func unwrap :args (:Result r) :returns :any :body (match r ((Result:Ok v) v) ((Result:Err e) (do (throw (new Error e))))))` — unwrap or throw

### Task: "Convert a JS options-object API to lykn"

1. **Load**: `docs/guides/00-lykn-surface-forms.md`, `docs/guides/02-api-design.md`
2. **Apply**:
   - JS `function createServer({ port = 8080, host = "localhost" } = {})` → lykn `(func create-server :args (:object opts) :body ...)` with `(bind :number port (?? opts:port 8080))`
   - Or use kernel destructuring for the options object
	   - Named exports: `(exports create-server)` plus `(func create-server ...)`
   - Type annotations on all parameters

### Task: "Refactor imperative JS with mutable state to lykn"

1. **Load**: `docs/guides/04-values-references.md`, `docs/guides/01-core-idioms.md`
2. **Apply**:
   - Replace `let count = 0; count++` → `(bind counter (cell 0)) (swap! counter (fn (:number n) (+ n 1)))`
   - Replace `arr.push(x)` → `(bind new-arr (conj arr x))` (immutable append)
   - Replace `obj.key = val` → `(bind updated (assoc obj :key val))` (immutable update)
   - Only use `cell` when the value genuinely needs to change over time
   - Thread pipelines replace intermediate mutable variables: `(-> data (transform-a) (transform-b) (transform-c))`

### Task: "Investigate compiled-output lint concerns"

1. **Load**: `docs/guides/12-deno/12-01-runtime-basics.md`
2. **Apply**:
   - Do not add a user workflow that runs `deno lint` or `deno fmt` over `target/lykn/`
   - Treat malformed, ugly, or lint-unclean generated JS as a compiler defect
   - Many JS anti-patterns (like `var`, `==`) are structurally impossible in lykn's output
   - Use `lykn lint` for source anti-patterns and normal tests for behavior
