# Lykn

[![][build-badge]][build]
[![][crate-badge]][crate]
[![][tag-badge]][tag]
[![][docs-badge]][docs]

[![][logo]][logo-large]

*A modern Lisp for ECMAScript, the browser, and the Deno JavaScript runtime*

**Lykn** is a Lisp designed for the modern web. Source is `.lykn` — typed
functions, algebraic data types, pattern matching, immutable bindings, and a
hygienic macro system. The `lykn` CLI is the language's surface: project
scaffolding, build, test, format, and publish are all `lykn <subcommand>`.
Compiled output (ECMAScript-conformant JavaScript) is an implementation
detail; users work in Lykn at the source level.

Lykn has two syntax layers. **Surface syntax** is what you write — the
language proper, with types, contracts, pattern matching, and macros.
**Kernel syntax** is the IR the surface compiles into; it's a thin
JavaScript dialect that exists for compiler maintainers and language
internals, not for end-user code. This README focuses on surface; for the
full surface reference, see [`skills/lykn/SKILL.md`](skills/lykn/SKILL.md).

For the design principles that govern Lykn's user experience, see
[`docs/philosophy.md`](docs/philosophy.md).

The name means *good luck* in Norwegian, *luck* in Swedish, and — if you
squint at the Icelandic — *closure*.

## Quick Start

```sh
# Install
brew install deno
cargo install lykn  # or: cargo build --release && cp target/release/lykn bin/

# Create a project
lykn new my-app
cd my-app

# Run it
lykn run packages/my-app/mod.lykn

# Run tests
lykn test
```

Project creation is handled by the native CLI and does not need Deno. The
generated project includes a copy of the CLI in `bin/lykn`; running its test
suite still uses Deno.

## Quick taste

The sample below imports `@lykn/consl`, a local source package that is not yet
published. In a Lykn checkout use `lykn build`; for a separate consumer, follow
the [local package resolution steps](lib/consl/README.md#local-package-resolution).

```lykn
(import "@lykn/consl" consl)

;; Immutable bindings
(bind greeting "hello, world")

;; Typed functions with runtime safety
(func greet
  :args (:string name)
  :returns :string
  :body (+ greeting ", " name "!"))

;; Threading macros
(bind result (-> 5 (+ 3) (* 2)))

;; Objects with keyword syntax
(bind user (obj :name "lykn" :version "0.6.0"))

;; Controlled mutation via cells
(bind counter (cell 0))
(swap! counter (=> (n) (+ n 1)))
(consl:log (express counter))

;; Generator with typed yields
(genfunc range
  :args (:number start :number end)
  :yields :number
  :body
  (for (let i start) (< i end) (+= i 1)
    (yield i)))

;; Macros still work — define your own forms
(macro when (test (rest body))
  `(if ,test (block ,@body)))

(when (> result 0)
  (consl:log "positive"))
```

The native console receives two entries, `1` and `positive`, in that order.
For the host-forwarding contract, local package mapping and synchronous line
helpers, see [`@lykn/consl`](lib/consl/README.md).

## Architecture

### htmx interoperability source

The development package `lib/htmx` contains a source-first Lykn implementation
of a limited native GET and selected-response swap path. It is not a complete
htmx port and does not yet provide forms, the full extension/configuration
surface, SSE or published type declarations. The source subset and provenance
are documented in the repository's `lib/htmx/README.md` and
`lib/htmx/UPSTREAM.md`. The pinned htmx notice is retained verbatim below; the
baseline is source commit
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`.

```
Zero-Clause BSD
=============

Permission to use, copy, modify, and/or distribute this software for
any purpose with or without fee is hereby granted.

THE SOFTWARE IS PROVIDED “AS IS” AND THE AUTHOR DISCLAIMS ALL
WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES
OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE
FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY
DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT
OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```

lykn has two compiler implementations sharing the same syntax and semantics:

**Rust compiler** (standalone binary, no runtime dependencies):

```
.lykn source → reader → expander → resolver → classifier → analyzer → emitter → codegen → JavaScript
```

**JS compiler** (browser bundle + Deno):

```
.lykn source → reader → surface macros → expander → compiler → astring → JavaScript
```

### Rust pipeline (`crates/`)

- **Reader** (`lykn-lang/reader`) — S-expression parser with source locations
- **Expander** (`lykn-lang/expander`) — macro expansion (user macros via Deno subprocess)
- **Resolver** (`lykn-lang/resolver`) — name resolution; tags each atom as bound
  or unresolved so every downstream stage reads one answer to "what does this
  name refer to?" (resolve-once)
- **Classifier** (`lykn-lang/classifier`) — S-expressions → typed surface AST
- **Analyzer** (`lykn-lang/analysis`) — type registry, exhaustiveness checking,
  scope tracking, unused binding detection
- **Emitter** (`lykn-lang/emitter`) — surface forms → kernel S-expressions
- **Codegen** (`lykn-lang/codegen`) — kernel S-expressions → JavaScript text
  (pure Rust, no external dependencies)

### JS pipeline (`packages/lang/`)

- **Reader** (`packages/lang/reader.js`) — parses s-expressions, handles `#` dispatch
  (`` ` ``, `,`, `,@`, `#a(...)`, `#o(...)`, `#NNr`, `#;`, `#|...|#`),
  dotted pairs
- **Surface macros** (`packages/lang/surface.js`) — transforms high-level surface forms
  to kernel forms
- **Expander** (`packages/lang/expander.js`) — three-pass macro expansion pipeline
  (Bawden's quasiquote algorithm)
- **Compiler** (`packages/lang/compiler.js`) — kernel forms → ESTree AST → JS via
  [astring](https://github.com/davidbonnet/astring)
- **Browser shim** (`packages/browser/mod.js`) — ~73 KB bundle with `<script
  type="text/lykn">` support and `window.lykn` API

## Toolchain

```sh
brew install deno         # runtime — needed to run compiled output
cargo install lykn        # the lykn CLI
```

### User commands (working on a Lykn project)

```sh
lykn new my-app           # scaffold a new project
lykn run main.lykn        # run a Lykn program
lykn test                 # discover and run .lykn/.lyk tests
lykn test test/surface/   # test a specific directory
lykn fmt main.lykn        # format Lykn source
lykn check main.lykn      # syntax check
lykn lint main.lykn       # lint Lykn source for idiom/style issues
lykn dist                 # stage all packages into target/lykn/dist/
lykn publish --jsr        # publish to JSR
lykn publish --npm        # publish to npm
lykn publish --jsr --dry-run   # verify without publishing
```

`lykn lint` is a native shipped command on the shared CLI host. It checks Lykn
source for idiom and style issues without a project or Deno installation, and
is part of the default `make check` gate — see
[`docs/philosophy.md`](docs/philosophy.md) §0.6.0 commitments for the rationale.
`lykn test` compiles discovered `.lykn`/`.lyk` tests under the ignored
`target/lykn/test/` tree before running Deno; use `--out-dir` to choose another
staging directory or `--compile-only` to stop after corpus compilation (any
selected docs still run). With `--docs` and no test patterns, it tests the
requested Markdown/HTML docs only.
`lykn dist` supersedes the older
`lykn build --dist` / `lykn build --npm` staging flags.

### Contributor commands (working on Lykn itself)

These commands are for people working on the Lykn compiler and CLI, not
for everyday Lykn users.

```sh
cargo build --release     # build the lykn compiler binary
cargo test                # Rust tests
cargo clippy              # lint Rust
cargo fmt                 # format Rust
```

The [browser bundle size check](docs/bundle-size.md) documents the calibrated
Deno version, size budget, and procedure for upgrading measurement tools.

## Usage

### Browser

```html
<script src="dist/lykn-browser.js"></script>
<script type="text/lykn">
  ;; Macros work inline in the browser!
  (macro when (test (rest body))
    `(if ,test (block ,@body)))

  (bind el (document:query-selector "#output"))
  (when el
    (set! el:text-content "Hello from lykn!"))
</script>
```

Or use the API directly:

```js
lykn.compile('(+ 1 2)')   // → "1 + 2;\n"
lykn.run('(+ 1 2)')       // → 3
await lykn.load('/app.lykn')
```

> **Note:** `import-macros` is not available in the browser (no file system
> access). Inline `macro` definitions work.

For portable macro libraries, export macros explicitly and use
`(alias original local)` in `import-macros` to rename a binding. The
compatibility spelling `as` is also accepted. A renamed macro retains its
original module's private helpers. See the
[named-option authoring guide](docs/guides/18-named-options.md) and
[filesystem guide](docs/guides/19-filesystem-macros.md) for the opt-in
local `@lykn/fs` read/write package, staging commands and permissions.
The locally staged packages are unpublished. Ordinary programs need no
runtime macro or schema helper. Native and public compilation require
explicit async authority or module top level for `await` and
`for-await-of`, including when macros generate them.

### CLI

```sh
# Create a new project
lykn new my-app

# Compile .lykn to JavaScript
lykn compile main.lykn                    # output to stdout
lykn compile main.lykn -o main.js         # output to file
lykn compile main.lykn --strip-assertions # omit type checks / contracts

# Run directly
lykn run main.lykn

# Format Lykn source with the native CLI (no Deno or project required)
lykn fmt main.lykn                        # stdout
lykn fmt -w main.lykn                     # in place
lykn fmt -c main.lykn                     # check without writing

# Syntax check
lykn check main.lykn

# Build browser bundle
lykn build --browser

# Inspect registered project-local tools
lykn plugin list
lykn test-plugin test-command
```

### Local executable commands

A project can register an explicit executable as a top-level `lykn` command in
`project.json`:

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

Run `lykn plugin list` to inspect registrations and `lykn test-plugin
test-command` to invoke one. `lykn --help`, `lykn -h`, and `lykn help` show one
alphabetically sorted root command list with shipped and valid project
commands. Core commands, all other shipped commands (including `fmt`), and
their aliases are protected from project registrations. Project commands are
rendered in root help only; `lykn help NAME` does not invoke one, while
`lykn NAME --help` is forwarded to the configured program and may run code.
The program path is explicit: relative paths resolve from the project root and are never
looked up through `PATH`. Lykn passes configured prefix arguments first, then
the command tail as separate native arguments. The child runs in the project
root and receives `LYKN` (the running CLI path) plus `LYKN_PLUGIN_CONTEXT`
(version, command, project root, invocation directory and CLI path).

The version-1 catalogue also supports a `lykn-project` provider from a distinct
local project. It names the provider project, exact workspace package and
public export key; Lykn builds that provider with the actual host executable,
then runs its exported program with provider config and consumer-root cwd.
Explicit consumer `runtimeArgs` carry Deno grants. Provider config, lock and
local import overlay remain provider-owned; a failed build cannot run stale
output. Package installation and same-workspace shortcuts are not part of this
local adapter. See [`docs/guides/15-lykn-cli.md`](docs/guides/15-lykn-cli.md)
for the schema, export rules and config/permission behavior, and the runnable
paired [local provider and consumer example](examples/plugins/README.md). Both
provider kinds retain core command ownership and exact command tails. They use
ordinary inherited process I/O: a cooperative provider may catch foreground
Ctrl-C and clean up, while terminating only the selected provider process
without a numeric exit produces a named host error. Lykn does not supervise
arbitrary descendants.

For the separate provider-author workflow—compiled exports, declared package
assets and a local JSR dry-run—see the
[publishable package provider example](examples/plugins/package-provider/README.md).
For the consumer-side pinned package preparation and command invocation
workflow, see the [package consumer example](examples/plugins/package-consumer/README.md).

Provider metadata v1 remains valid for existing packages. Version 2 can add
static command profiles and narrow capability requests; `lykn plugin add`
selects a profile with `--command` and records exact acknowledgements supplied
with repeatable `--grant=CATEGORY=RESOURCE`. The generated source starter uses
v2 metadata to suggest its greeter command while keeping permissions explicit.

A consumer can temporarily run a registered package command from a matching
local provider project with `lykn plugin link fixture-tool ../package-provider`.
Repeat `--runtime-arg=ARG` to replace the registration's Deno permissions for
that local run; these are consumer-owned permissions, not provider requests.
`lykn plugin unlink fixture-tool` restores the committed package command and
its original permissions without changing the package pin or lock. The paired
[package consumer example](examples/plugins/package-consumer/README.md) shows
the local build and the explicit read grant for the provider's declared asset;
no network or other permission is inferred.

Build from source:

```sh
mkdir -p ./bin
cargo build --release && cp ./target/release/lykn ./bin
```

### Run Examples

```sh
# Run a Lykn file directly
lykn run examples/surface/main.lykn

# ICU MessageFormat / i18n demo (plural, select, named slots)
lykn run examples/surface/i18n-notifications.lykn

# Serve the browser examples — any static file server works
python3 -m http.server 5099
# Then open http://localhost:5099/examples/surface/browser.html
```

Both `examples/surface/` (`.lykn`) and `examples/kernel/` (`.lyk`) are
available.

## Supported forms

### Surface forms

Surface syntax is the recommended way to write lykn. These forms expand to
kernel forms at compile time.

#### Bindings & mutation

| lykn | JS |
|---|---|
| `(bind x 1)` | `const x = 1;` |
| `(bind :number x (compute))` | `const x = compute();` with runtime type check |
| `(let (x 1 y (+ x 2)) (+ x y))` | Sequential immutable locals scoped to the body |
| `(bind counter (cell 0))` | `const counter = { value: 0 };` |
| `(swap! counter f)` | `counter.value = f(counter.value);` |
| `(reset! counter 0)` | `counter.value = 0;` |
| `(express counter)` | `counter.value` |
| `(set! el:prop value)` | `el.prop = value;` |

#### Functions

| lykn | JS |
|---|---|
| `(func add :args (:number a :number b) :returns :number :body (+ a b))` | `function add(a, b) { ... return a + b; }` with type checks |
| `(func now (Date:now))` | `function now() { return Date.now(); }` |
| `(fn (:number x) (* x 2))` | `x => { ...; x * 2; }` with type check |
| `(func f :args ((object :string host :number port)) :body ...)` | Destructured params with per-field types |
| `(genfunc range :args (:number a :number b) :yields :number :body ...)` | Generator with typed yields |
| `(genfn () (yield 1) (yield 2))` | Anonymous generator |

#### Types & pattern matching

| lykn | JS |
|---|---|
| `(type Option :constructors ((Some :any value) None))` | Declares the local `Option` family and its cases |
| `(match opt ((Option:Some v) v) (Option:None fallback))` | Match the declared owner and case |
| `(if-let ((Option:Some user) (find id)) (greet user) "none")` | Owner-and-case check + binding + branch |
| `(when-let ((Option:Some user) (find id)) (greet user))` | Same without else branch |

#### Objects

| lykn | JS |
|---|---|
| `(obj :name "x" :age 42)` | `{ name: "x", age: 42 }` |
| `(assoc user :age 43)` | `{ ...user, age: 43 }` |
| `(dissoc user :password)` | Spread + delete |
| `(conj items new-item)` | `[...items, newItem]` |

#### Threading macros

| lykn | JS |
|---|---|
| `(-> x (+ 3) (* 2))` | `(x + 3) * 2` |
| `(->> items (filter even?) (map double))` | `map(filter(items, isEven), double)` |
| `(-> user (get :name) (:to-upper-case))` | `user["name"].toUpperCase()` |
| `(some-> user (get :name) (:to-upper-case))` | IIFE with null checks + method call |

#### Equality & logic

| lykn | JS |
|---|---|
| `(= a b)` | `a === b` (strict equality, not assignment) |
| `(!= a b)` | `a !== b` |
| `(= a b c)` | `a === b && b === c` (variadic pairwise) |
| `(and x y)` | `x && y` (short-circuit) |
| `(or x y)` | `x \|\| y` (short-circuit) |
| `(not x)` | `!x` |

### Kernel forms

Kernel forms are the compilation targets for surface macros — the thin
JavaScript dialect the surface lowers into. Most are reachable when surface
syntax doesn't cover a specific JS feature, or you need low-level control or
JS interop. The exception is the kernel *declaration* forms — `const`, `let`,
`var`, `function`, `function*` — which collide with surface bindings: under
DD-58 strict mode a bare declaration form is a compile error in a `.lykn`
file. Reach one from surface code with the per-form escape (e.g.
`(kernel:const x 1)`), or write it in a `.lyk` kernel file, where the kernel
namespace is available directly.

#### Basics

| lykn | JS |
|---|---|
| `(const x 1)` | `const x = 1;` |
| `(let x 1)` | `let x = 1;` |
| `my-function` | `myFunction` |
| `consl:log` | `consl.log` |
| `this:-name` | `this.#_name` |
| `(get arr 0)` | `arr[0]` |

### Functions

| lykn | JS |
|---|---|
| `(=> (a b) (+ a b))` | `(a, b) => a + b` |
| `(function add (a b) (return (+ a b)))` | `function add(a, b) { return a + b; }` |
| `(lambda (a) (return a))` | `function(a) { return a; }` |
| `(async (=> () (await (fetch url))))` | `async () => await fetch(url)` |
| `(=> ((default x 0)) x)` | `(x = 0) => x` |
| `(function f (a (rest args)) ...)` | `function f(a, ...args) { ... }` |

### Modules

| lykn | JS |
|---|---|
| `(import "mod" (a b))` | `import {a, b} from "mod";` |
| `(import "mod" name)` | `import name from "mod";` |
| `(export (const x 42))` | `export const x = 42;` |
| `(export default my-fn)` | `export default myFn;` |
| `(dynamic-import "./mod.js")` | `import("./mod.js")` |

### Control flow

| lykn | JS |
|---|---|
| `(if cond a b)` | `if (cond) a; else b;` |
| `(? test a b)` | `test ? a : b` |
| `(for-of item items (f item))` | `for (const item of items) { f(item); }` |
| `(while cond body...)` | `while (cond) { body }` |
| `(try body (catch e ...) (finally ...))` | `try { body } catch(e) { ... } finally { ... }` |
| `(switch x ("a" (f) (break)) (default (g)))` | `switch(x) { case "a": f(); break; default: g(); }` |
| `(throw (new Error "oops"))` | `throw new Error("oops");` |

### Expressions

| lykn | JS |
|---|---|
| `(template "hi " name "!")` | `` `hi ${name}!` `` |
| `(tag html (template ...))` | `` html`...` `` |
| `(object (name "x") age)` | `{name: "x", age}` |
| `(array 1 2 (spread rest))` | `[1, 2, ...rest]` |
| `(regex "^hello" "gi")` | `/^hello/gi` |
| `(new Thing a b)` | `new Thing(a, b)` |

### Destructuring

| lykn | JS |
|---|---|
| `(const (object name age) person)` | `const {name, age} = person;` |
| `(const (array first (rest tail)) list)` | `const [first, ...tail] = list;` |
| `(const (object (alias data items)) obj)` | `const {data: items} = obj;` |
| `(const (object (default x 0)) point)` | `const {x = 0} = point;` |
| `(const (array _ _ third) arr)` | `const [, , third] = arr;` |

### Classes

Surface forms work inside class bodies — `bind`, `=` (equality), `set!`, threading macros all expand correctly.

| lykn | JS |
|---|---|
| `(class Dog (Animal) ...)` | `class Dog extends Animal { ... }` |
| `(assign this:name name)` | `this.name = name` (class body only) |
| `(field -count 0)` | `#_count = 0;` |
| `(get area () (return x))` | `get area() { return x; }` |
| `(static (field count 0))` | `static count = 0;` |
| `(async (fetch-data () ...))` | `async fetchData() { ... }` |

### Operators

| lykn | JS | Notes |
|---|---|---|
| `(+ a b c)` | `a + b + c` | Arithmetic |
| `(++ x)` | `++x` | Prefix increment |
| `(+= x 1)` | `x += 1` | Compound assignment |
| `(** base exp)` | `base ** exp` | Exponentiation |
| `(?? a b)` | `a ?? b` | Nullish coalescing |
| `(=== a b)` | `a === b` | Kernel strict equality |
| `(= x 1)` | `x = 1` | Kernel assignment (surface `=` is equality) |

### Macros

| lykn | What it does |
|---|---|
| `` (macro when (test (rest body)) `(if ,test (block ,@body))) `` | Define a macro with quasiquote template |
| `(import-macros "./lib.lykn" (when unless))` | Import macros from a local file |
| `(import-macros "jsr:@lykn/testing" (test is-equal))` | Import macros from a published package |
| `` `(if ,test ,@body) `` | Quasiquote with unquote and splicing |
| `temp#gen` | Auto-gensym (hygienic binding) |
| `(gensym "prefix")` | Programmatic gensym |

### Data literals and sugar

| lykn | JS |
|---|---|
| `#a(1 2 3)` | `[1, 2, 3]` |
| `#o((name "x") (age 42))` | `{name: "x", age: 42}` |
| `#16rff` | `255` (radix literal) |
| `#2r11110000` | `240` (binary) |
| `(cons 1 2)` | `[1, 2]` |
| `(list 1 2 3)` | `[1, [2, [3, null]]]` |
| `(car x)` / `(cdr x)` | `x[0]` / `x[1]` |
| `#; expr` | Expression comment (discards next form) |
| `#\| ... \|#` | Nestable block comment |

## Testing

lykn includes a testing DSL via the `@lykn/testing` macro module:

```lykn,skip
(import-macros "jsr:@lykn/testing" (test suite is-equal ok))

(suite "arithmetic"
  (test "addition"
    (is-equal (+ 1 1) 2))
  (test "positive"
    (ok (> 5 0))))
```

Compiles to `Deno.test()` + `@std/assert` — no runtime dependency or custom
test runner. Available assertions: `is`, `is-equal`, `ok`, `is-thrown`,
`matches`.

Test files use `*_test.lykn` / `*.test.lykn` (or `.lyk`) naming. Run with
`lykn test`.

## Design principles

These are summarized here; see [`docs/philosophy.md`](docs/philosophy.md)
for the full doc with rationale, implications, and audit checklist.

- **Source-only tree.** A Lykn project's source tree contains only
  `.lykn`/`.lyk` files (plus configuration). Compiled output lives in a
  build-artifact directory, gitignored. The pattern matches Rust, Go, and
  other cleanly-compiled languages.
- **Lykn-only tooling.** Every project operation is `lykn <command>`. The
  `lykn` CLI is the language's surface; underlying tools do their work
  invisibly. Users don't reach around the CLI.
- **Compiler-owned output quality.** The compiler is responsible for
  producing JavaScript that's properly formatted, lint-clean, and
  behaviorally correct. Errors in compiled JS are compiler bugs, not
  user-facing issues.
- **No mandatory runtime.** Surface code compiles to JavaScript without a
  required Lykn runtime library. Projects can opt into source packages such
  as `@lykn/consl`, which compile to ordinary ESM imports.
- **Self-contained.** The Rust compiler is a single binary with no runtime
  dependencies. The browser bundle is ~73 KB and inspectable.
- **Two implementations.** Rust for the compiler and dev-side tooling
  (fast, single binary). JS for the browser bundle and in-browser
  `<script>` workflow.

## References

- [EBNF grammar](https://github.com/lykn-lang/grammar/tree/main/ebnf) — formal
  grammar specification for lykn syntax
- [ESTree spec](https://github.com/estree/estree) — the AST format lykn
  targets
- [astring](https://github.com/davidbonnet/astring) — ESTree to JS code
  generation
- [Bawden 1999](https://citeseerx.ist.psu.edu/document?repid=rep1&type=pdf&doi=bc26d7c81e2db498dce94bd79fa5b6a8d68f3e45) — "Quasiquotation in Lisp", the algorithm
  behind lykn's macro expansion
- [Fennel](https://fennel-lang.org/) — inspiration for enforced gensym
  hygiene model
- [eslisp](https://github.com/anko/eslisp) — spiritual ancestor; reference
  implementation
- [BiwaScheme](https://www.biwascheme.org/) — inspiration for the in-browser
  `<script>` workflow

## License

Apache-2.0

[//]: ---Named-Links---

[logo]: assets/images/logo/v1-y250.png
[logo-large]: assets/images/logo/v1.png
[build]: https://github.com/lykn-lang/lykn/actions/workflows/ci.yml
[build-badge]: https://github.com/lykn-lang/lykn/actions/workflows/ci.yml/badge.svg
[crate]: https://crates.io/crates/lykn
[crate-badge]: https://img.shields.io/crates/v/lykn.svg
[docs]: https://docs.rs/lykn/
[docs-badge]: https://img.shields.io/badge/rust-documentation-blue.svg
[tag-badge]: https://img.shields.io/github/tag/lykn-lang/lykn.svg
[tag]: https://github.com/lykn-lang/lykn/tags

## Planning and design history

Project plans, design records, implementation prompts, and review evidence live
on the dedicated [planning branch](https://github.com/lykn-lang/lykn/blob/planning/README.md).
Locally, start at `.worktrees/planning/README.md`. Projects have stable names;
their YAML metadata records intended releases and dependencies. User and
developer documentation remains in `docs/`.
