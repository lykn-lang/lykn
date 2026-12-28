# lykn CLI

The lykn command-line tool compiles, formats, and syntax-checks `.lykn` source
files. Macro-free native compilation is self-contained. Deno-backed execution
and user-defined macro evaluation use Deno and may acquire their own runtime
dependencies.

---

## ID-00: `lykn new` — Create a New Project

**Strength**: SHOULD

**Summary**: Create a new lykn project with the workspace convention.

`lykn new` is a native CLI command. Creating the project and copying its
project-local `bin/lykn` executable do not require Deno; generated test and
run commands use Deno when they execute.

```sh
lykn new my-app
cd my-app
./bin/lykn run packages/my-app/mod.lykn
```

**Generated structure**:

```
my-app/
├── project.json              ← workspace root
├── README.md
├── LICENSE                    ← Apache-2.0
├── bin/
│   └── lykn                   ← project-local CLI binary
├── packages/
│   └── my-app/
│       ├── deno.json          ← package config (name, version, exports, lykn.kind)
│       └── mod.lykn           ← entry point
├── test/
│   └── mod_test.lykn          ← starter test (using @lykn/testing DSL)
└── .gitignore
```

When `lykn new` is run from a source checkout before the matching
`@lykn/testing` package has been published, it may also write a gitignored
`project.local.json` overlay that points the starter test macros at the local
checkout. The committed `project.json` remains registry-oriented.

**Options**:

| Flag | Description |
|------|-------------|
| `--path DIR` | Create in a specific parent directory |

**Name rules**: kebab-case only — lowercase letters, digits, hyphens.
Must start with a letter.

The generated project is immediately runnable (`./bin/lykn run`) and
testable (`./bin/lykn test`). Git is initialized automatically.

### `lykn plugin create` — Create a source-only plugin project

`lykn plugin create NAME [--path DIR]` creates the bundled source-only greeting
project in an existing parent directory. The name must start with a
lowercase letter and contain only lowercase letters, digits, and hyphens.
`--path` names the parent directory; without it, the current working directory
is used. The destination must not already exist.

```sh
lykn plugin create weather-tool --path ./examples
cd examples/weather-tool
lykn build
lykn test
lykn dist
lykn run --allow-read=target/lykn/build/weather-tool/templates target/lykn/build/weather-tool/cli.js test-command Ada
```

The bundled generator creates a source-only greeting starter with a pure Lykn
library, an asset-backed CLI, package exports, and a starter test using the
Lykn testing DSL. The generated CLI's `test-command`, `inspect`, and `help`
modes show a small tool shape; the child itself is not another project
generator or the bundled executable adapter. It does not include the compiled
binary or initialize Git. Creating files uses the bundled generator and does
not fetch project dependencies; later `lykn test` resolves the starter test's
declared testing dependency through Deno. See the [bundled provider
reference](../../crates/lykn-cli/bundled/plugin-create/README.md) for the
ordinary provider's own build/run recipe and its caller-owned grants.
For the separate public consumer and staged generated-child workflow, see the
maintained [`create-consumer` walkthrough](../../examples/plugins/create-consumer/README.md).

The starter pins `testing` and `testing/` to `jsr:@lykn/testing@0.5.2`
and its subpath prefix. Its four checks cover greeting, default-name greeting,
Unicode greeting and empty-name greeting. The host and testing package versions
are independent. A failure loading dependencies before test names execute
calls for checking resolution and access. The macros compile to Deno tests
and an assert import. The child's `deno.lock` records resolved runtime
dependencies and may list testing as a workspace declaration. Review and
commit that actual lock. The compiler has a separate frozen lock.
`lykn test -- --cached-only --frozen` replays a warm runtime lock and cache
without establishing that all macro acquisition and compilation are offline.

The facade derives exact read/write scopes for its bundled runtime resources
and the new destination. It doubles literal commas in those paths as required
by Deno's permission-list syntax. On the observed Deno 2.9.6 host, however, a
comma-containing scoped path fails before the generator starts with
`Empty path is not allowed`; space and Unicode parent paths succeed. The
implementation retains the documented encoding and exact grants. It does not
broaden permissions or add a runtime-version workaround. Recheck the comma
control after the upstream fix tracked in
[deno#37114](https://github.com/denoland/deno/issues/37114).

If destination acquisition fails, an existing path remains unchanged and no
new project is created. An I/O failure after the new destination directory is
acquired can leave a partial project; the command reports its location and
does not remove it.

---

## ID-01: Install — Build from Source

**Strength**: MUST

```sh
# Build the release binary
cargo build --release

# Copy to project bin/
mkdir -p bin/
cp target/release/lykn bin/

# Verify
./bin/lykn --version
```

The lykn binary is self-contained for compilation that does not evaluate
user-defined macros. When compilation expands a user-defined macro, the CLI
starts Deno with Lykn's embedded `packages/lang/deno.json` and `deno.lock`,
using the frozen lock that pins `astring` 1.9.0. The caller's arbitrary Deno
configuration is not passed through to this evaluator. Lykn's own
`import-macros` resolution tiers remain in effect.

---

## ID-02: `lykn compile` — Compile `.lykn`/`.lyk` to JavaScript

**Strength**: MUST

```sh
# Output to stdout
lykn compile packages/myapp/main.lykn

# Output to file
lykn compile packages/myapp/main.lykn -o target/lykn/build/myapp/main.js

# Strip type checks and contracts (production)
lykn compile packages/myapp/main.lykn --strip-assertions -o target/lykn/build/myapp/main.js

# Output kernel JSON (debugging)
lykn compile packages/myapp/main.lykn --kernel-json
```

**Options**:

| Flag | Description |
|------|-------------|
| `-o`, `--output FILE` | Write to file (default: stdout) |
| `--strip-assertions` | Remove type checks and contracts |
| `--kernel-json` | Output kernel S-expression JSON |
| `--add-missing-returns` | Suggest proven `:returns` annotations on stderr without editing source or changing compiled output |

**Note**: `lykn compile` operates on a single file and is best treated as a
low-level command reference. For normal multi-file projects, use `lykn build`.
It preserves module specifiers exactly as written and does not build or resolve
relative `.lykn`/`.lyk` dependencies; use a workspace package workflow for
those imports. The documented relative `.js` convention remains supported.
For a small static deployment with explicit `.js` imports, compile each file
to its corresponding path. Create the output parent first:

```sh
mkdir -p target/site/dist
lykn compile packages/shortn-ui/api.lykn --strip-assertions -o target/site/dist/api.js
lykn compile packages/shortn-ui/render.lykn --strip-assertions -o target/site/dist/render.js
lykn compile packages/shortn-ui/app.lykn --strip-assertions -o target/site/dist/app.js
cp index.html target/site/index.html
```

The HTML is copied separately. Keep the generated modules beside their
relative imports and copy the whole site layout to a fresh deployment
destination. `lykn build` builds workspace packages and `lykn dist` stages
package payloads. Neither command replaces this static-file layout. See the
deployment recipe in the Book for a separate consumer and local preview.

---

### Verify local ADT imports with `--type-interfaces PATH`

Use one strict `.lykn` entry and an explicit `lykn.type-interfaces`
v1 JSON graph for it. Each module lists its exact static imports, ADT
definitions and exported names. The graph associates a name in a
forwarding module with the original declaration and records the
JavaScript namespace, owner token and case exports at that boundary.
This explicit route describes the v1 ABI. Use it only with matching
v1 producers. The default compiler now emits frozen v2 case exports.
Use the source manifest below for new projects. Chapter 16 shows a
renamed import through that route.

Use relative `.js` or `.mjs` imports. Resolve them beside the output,
or beside the entry source for `check` and stdout. Keep each producer's
`.lykn` source, JavaScript and any generated `.d.ts` together. The CLI recompiles dependencies
in memory and compares their bytes before writing the entry. It accepts
checked or stripped v1 producers and preserves distinct URLs including
queries and fragments. Rebuild dependencies in order after a change.
The adapter does not execute modules, evaluate user macros, or discover
graphs from installed packages. The graph is incompatible with lax
compilation, source path overrides and frozen producer selection.

### Build and check a generic import

Copy the files in `examples/surface/imported-receipts` into a fresh
directory. Run these commands there. Expect `paid`.

```sh
lykn compile receipt.lykn --producer-modules modules.json -o receipt.js
lykn compile billing.lykn --producer-modules modules.json -o billing.js
lykn check display.lykn --resolved-modules modules.json
lykn compile display.lykn --resolved-modules modules.json -o display.js
deno run --no-config display.js
```

Each manifest entry supplies a strict Lykn source, output URL relative
to the manifest, and `checked` or `stripped` assertions. Omit `profile`
to freeze all locally declared cases. The same rule applies to
`lykn build`, standalone compilation and ordinary calls from a host.
The compiler constructs a new case for each fielded constructor call.
Every zero-field case has a single value per evaluated declaration.

For controlled comparisons the manifest still accepts
`{"kind":"mutable"}` or `{"kind":"frozen-outer","owner":"Receipt"}`
for an explicitly selected owner. Rebuild the whole graph after a
representation change.
A forwarding unit reexports the original namespace and companion bindings.
Use direct type declarations with explicit type exports, a restricted
verified helper, or a separate forwarding module of named imports and
exports. Rebuild each changed dependency before checking the consumer.

The checker resolves relative JS imports beside the consumer source.
Compilation resolves them beside its output, or beside the source for
stdout. The native compiler checks the actual JavaScript and declaration
bytes for every required dependency, including unused imports. Stripping
the consumer's runtime assertions preserves static type checks. A verified
helper's source and the actual call arguments can establish an applied
result. An ordinary foreign declaration supplies no such evidence.

### Stage and check a verified helper

Copy `receipt.lykn`, `helper.lykn`, `shop.lykn`, `counter.lykn` and
`helpers.json` from `examples/surface/imported-receipts` to a fresh directory.
Build the producer chain in dependency order.

```sh
lykn compile receipt.lykn --producer-modules helpers.json -o receipt.js
lykn compile helper.lykn --producer-modules helpers.json -o helper.js
lykn compile shop.lykn --producer-modules helpers.json -o shop.js
lykn check counter.lykn --resolved-modules helpers.json
lykn compile counter.lykn --resolved-modules helpers.json -o counter.js
deno run --no-config counter.js
```

The manifest lets Lykn rebuild the sources and compare their products.
Standalone compilation of the helper lacks the imported owner evidence.
The consumer calls the forwarded helper and matches both receipt cases.
An ordinary foreign import remains available for interoperation. Its
declaration cannot establish a verified result application.

A stale producer diagnostic can refer to a transitive dependency. Check
both the emitted JavaScript and its declaration. Rebuild from the defining
module through each helper and forwarding module before compiling the
consumer again. Keep the manifest, assertion settings and installed paths
together. Directly running an older emitted JS file skips this check.

For an exported generic owner such as `Receipt`, use the source-backed
manifest above. The single-owner `--adt-producer-out-dir` experiment
targets monomorphic exports. A v2 type interface can describe writable
or frozen cases. Omitting the profile chooses frozen cases.

### Select a module compiler from a host

Import `buildModules` and `compile` from `@lykn/lang/modules` or
`@lykn/browser/modules`. The compile-only classic bundle
`dist/lykn-browser-modules.js` provides the same operations on
`lyknModules`. The ordinary browser entry still owns automatic scripts
and `run`. Use the module entry explicitly for v2.

The host resolves the actual graph and supplies inert data. A producer
unit has `moduleId`, `source`, `options` and `imports`. Repeat the same
ID in `options.moduleId`. Omit both `profile` and `owner` to use the
frozen default throughout. A single-owner trial supplies both
`profile: "lykn.adt.v2"` and `owner: "Receipt"`. Each import carries its
literal `specifier` and resolved `targetModuleId`. Preserve queries,
fragments and installation identity.

1. Call `buildModules({ currentModuleId, units })` with a producer ID
   and all required dependency units. Retain the returned array.
2. Install or compare each product's `javascript` at its exact module ID.
   Reject different bytes for the same physical file. The synchronous
   compiler performs no file or network discovery.
3. Call `compile(source, { moduleId, modules: { imports, units, products } })`
   with the consumer ID, its own edges and the same array and inputs.
   Use strict checked compilation. Rebuild after any input changes or
   across compiler instances. A serialized graph is insufficient.

## ID-03: `lykn fmt` — Format `.lykn`/`.lyk` Source

**Strength**: SHOULD

```sh
# Preview formatted output (stdout)
lykn fmt packages/myapp/main.lykn

# Format in place
lykn fmt -w packages/myapp/main.lykn

# Format multiple files
lykn fmt -w packages/myapp/auth/*.lykn

# Use a 60-column display width for this invocation
lykn fmt --line-width 60 packages/myapp/main.lykn
```

The formatter uses an 88-column display width by default. It reads
`fmt.lineWidth` from the nearest `project.json` when present; the CLI
`--line-width N` option overrides that value. Widths must be positive
integers. `project.local.json` does not configure formatting. Without a
project directory, the default is still 88 columns.

Columns use Unicode display width, including wide and combining characters;
tabs advance to the next eight-column stop. Existing fitting multiline layout
and source gaps are retained. Long indivisible tokens, literals, comments, and
protected source may exceed the width. `--check` is read-only and takes
precedence over `--write` when both are supplied.

`lykn fmt` formats Lykn source directly with the native Rust CLI. It does not
require Deno. Compiled JavaScript is compiler-owned output; users do not run a
separate formatter over it. Use `-c` / `--check` to check formatting without
writing; `-w` / `--write` writes formatted source in place.

### Fill in a missing return annotation

For a single source file, try the following commands in order.

```sh
lykn compile --add-missing-returns limits.lykn
lykn fmt --add-missing-returns limits.lykn
lykn fmt --add-missing-returns --write limits.lykn
lykn fmt --add-missing-returns --check limits.lykn
```

The compiler reports each suggestion with its source location. The
formatter previews the edited source, including normal formatting.
Only `--write` saves it. With `--check`, pending edits count as formatting
changes. Plain compilation and formatting never request suggestions.

```lykn
(func retry-limit :args (:number n) :body (if (< n 0) 0 n))
```

Both branches return a number. The formatter can insert `:returns :number`
before `:body`. The parameter list stays as written. A zero-argument
shorthand such as `(func limit 10)` gains the required `:body` marker
along with its return annotation. It still has no `:args` clause.

The compiler checks ordinary top-level `func` clauses with simple parameters.
It follows immutable sequential bindings in `let` and `do`, scalar literals,
checked parameters, safe scalar operations and agreeing branches. A local
constructor can establish a nominal or applied result. For example,
`(if flag (Option:Some 0) Option:None)` establishes `(:Option :number)`.
The singleton alone cannot determine the type argument. A simple typed
closure can establish an exact function result.
For applied results, conditions use direct operands in comparisons or a
direct scalar value. Computed comparison operands and compound conditions
remain unannotated. Exact function suggestions require a directly returned
simple closure.

Use an explicit `:args ()` for a zero-argument function returning an
applied type or exact function signature. Public and browser compilation require an authored
`:args` for these annotations, so shorthand remains unchanged in that case.
Scalar and nominal shorthand remain supported. Existing annotations, including
`:any` and both exact function spellings, remain as written.

The proof excludes unknown calls, effects, mutations and uncertain results.
Arithmetic must rule out `NaN`: a checked number can be infinite, so
`(* n 0)` is unsafe. The compiler also checks and emits the proposed module.
If a proposal makes a checked use invalid, it can omit that proposal while
retaining other valid suggestions.

Use ordinary strict source for this feature. Kernel files and files with
user macro declarations or macro imports receive no suggestions. The
formatter does not run macros. The compiler option is unavailable with
module manifests, type interfaces, producer profiles or lax mode.

---

## ID-04: `lykn check` — Source Check

**Strength**: SHOULD

```sh
# Check a single file
lykn check packages/myapp/main.lykn

# Check multiple files
lykn check packages/myapp/**/*.lykn
```

`lykn check` parses and analyzes the source without producing output files.
The native check also diagnoses `await` and `for-await-of` in
synchronous callables and suspension in formal or class field
initializers. Native compile, including stripped and kernel JSON output,
uses the same validation before writing output.
It reports syntax and classification errors, reserved-name and other compile
validation errors, and semantic errors such as incompatible typed literals,
unknown constructors, and incomplete top-level matches. Compilation runs the
same analysis, reports analysis warnings such as unused bindings, and then
emits output.

Use it in CI to catch issues before compilation.

---

## ID-04a: `lykn run` — Run `.lykn`/`.lyk` or `.js` Files

**Strength**: SHOULD

**Summary**: Run a file directly via Deno. Workspace package `.lykn`/`.lyk`
files are built into `target/lykn/build/<pkg>/` first, then executed from
that generated path so relative imports resolve beside the rest of the package
build output. Source files outside a workspace package are compiled under
`target/lykn/run/` when a project root exists, otherwise to a temporary `.js`
file. Within one workspace member, literal relative imports and static
re-exports ending in `.lykn` or `.lyk` are checked against that member's source
files and rewritten to the corresponding `.js` outputs. This applies to
side-effect imports and literal dynamic imports too. Missing, escaping, or
ambiguous source outputs fail the build. Ordinary `.js`, `.ts`, bare, registry,
and compile-time macro specifiers keep their existing handling.

Standalone source `lykn run` still supports a single file, but reports an
actionable error if that file contains a relative `.lykn` or `.lyk` module
import because no package graph is available to build. Plain `lykn compile`
keeps the written suffix unchanged. A computed dynamic import is emitted with
its runtime semantics unchanged, so its value must name a module resolvable
from the generated JavaScript location.

```sh
# No permissions are added by lykn; Deno can prompt interactively
lykn run packages/myapp/main.lykn

# Grant only the access the program needs; fail instead of prompting
lykn run --no-prompt --allow-read=./data --allow-write=./output packages/myapp/main.lykn

# The same options apply to compiler-generated JavaScript
lykn run --no-prompt --allow-read=./data target/lykn/build/myapp/main.js

# Runtime options precede FILE; everything after FILE belongs to the script
lykn run --allow-net=localhost:3000 packages/myapp/main.lykn -- --port 3000
```

Usage: `lykn run [OPTIONS] FILE [ARGS]...`. Lykn adds **no permission grants**
by default. Missing access follows Deno's ordinary prompting policy; use
`--no-prompt` for deterministic permission failures in unattended work.
These permissions constrain the launched program, not the compiler's file access.

For each of `read`, `write`, `net`, `env`, `run`, `sys`, `ffi`, and `import`,
Lykn accepts `--allow-NAME` and `--deny-NAME`, either bare or with `=LIST`.
A bare flag applies to the category; a list scopes it. Scope values require
`=` so a bare flag cannot consume FILE. Quote scopes containing spaces, for
example `--allow-read="./input data"`. Repeated scoped flags accumulate, as in
`--allow-read=./config --allow-read=./data`. As in Deno, when a bare occurrence
is mixed with scoped occurrences, the supplied scopes determine access.
An empty `=LIST` is passed through for Deno to reject, never broadened.
Explicit deny flags exclude resources from a grant.

`-A` / `--allow-all` grants all permissions only when explicitly requested.
`--cached-only` requires cached remote dependencies; `--frozen` (equivalent to
`--frozen=true`) and `--frozen=false` control lockfile enforcement. Deno validates
scope values and reports options unsupported by the installed runtime.

Everything after FILE, including `--allow-read`, `-A`, or `--help`, is a script
argument and cannot grant runtime access. An optional `--` immediately after
FILE is consumed as the script separator; subsequent `--` arguments are passed
through. Use `--` before FILE to select a filename beginning with `-`.
The child process's exit code is returned by Lykn.

Normal execution uses `deno run`. Lykn passes the script directly to Deno;
it does not insert a pre-script `--` (which prevents script selection on Deno
2.9.6). A leading-hyphen local filename receives a `./` prefix so it cannot be
interpreted as a runtime option. Other paths retain their spelling, without
canonicalizing symlinks. For example, `lykn run -- --allow-all.js` executes that
file without granting permissions. A single `-` is passed through for Deno to
read JavaScript from stdin; it does not select Lykn source compilation.
Non-Lykn entries such as `file:` URLs retain the existing Deno pass-through
behavior and remain subject to Deno's resolution and permission rules.

The CLI discovers `project.json` from the current directory and passes it with
`--config`. When a local import overlay is present, it passes the generated
effective configuration instead. This run contract does not change the separate
`lykn test` permission policy.

---

## ID-04k: `lykn add` — Add a Registry Library

**Strength**: SHOULD

`lykn add npm:astring@1.9.0` adds the library to the nearest owning
`project.json`, even when invoked from a nested directory. A `jsr:@scope/name`
specifier is also accepted. Omit the version to resolve the registry's latest
version and store its exact pin. The root `imports` receives both the bare key
and a slash key, with matching pinned specifiers.

Lykn prepares the dependency with Deno using that committed configuration and
the owning root as its working directory. The local development overlay and
member package metadata are left alone. Deno follows the owner's
`nodeModulesDir` and lock settings, including custom relative or disabled
locks. Inspect any generated lock and `node_modules` changes. If latest lookup
fails, imports are unchanged. If preparation fails after the pair is written,
the command exits unsuccessfully and leaves the pair in place. Correct the
cause and retry, or remove both aliases when abandoning the add.

Ordinary add imports a library. Use `lykn plugin add` for a project command.

---

## ID-04f: Local executable plugin commands

**Strength**: SHOULD

**Summary**: Explicitly register an executable under `lykn.plugins` to add a
project-local top-level command without changing Lykn's core command set.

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
            "args": ["--format", "json"]
          }
        }
      ]
    }
  }
}
```

```sh
lykn plugin list
lykn test-plugin test-command --verbose
lykn test-plugin --help
```

The program is an explicit absolute path or a path relative to the discovered
project root. Lykn does not search `PATH`. Configured `args` are passed first;
then every argument after `test-plugin` is passed unchanged as a separate
native argument. The child working directory is the project root. Lykn
overwrites `LYKN` with the current executable path and
`LYKN_PLUGIN_CONTEXT` with JSON containing exactly `version`, `command`,
`projectRoot`, `invocationCwd`, and `lyknExecutable`.

Root help and `lykn plugin list` read registration metadata without starting,
building, fetching or checking provider executables. Root help also shows
one alphabetically sorted Commands list containing the shipped commands and
valid project commands. `lykn --help`, `lykn -h`, and `lykn help` show the same
root help. `lykn help NAME` is reserved for known Lykn help and does not invoke
a project command; use `lykn NAME --help` to pass `--help` to that explicitly
selected provider, which may run code. Project commands appear in rendered
root help only; they do not become Lykn parser commands.

Core commands (`check`, `compile`, and `run`), every other shipped command
(including `fmt`), and their aliases are protected from project registrations.
Invalid entries and duplicate names are diagnosed; all duplicate claimants
are disabled, while unrelated valid entries remain available. Plugin-list
diagnostics return status 2; a child’s numeric status is returned unchanged.
Launch and wait failures return 1.

The executable adapter runs its explicitly configured program; it does not
build provider source or install packages. If the configured executable is a
runtime such as Deno, permission options belong in its configured `args`;
Lykn adds no implicit grants. The child is a normal process, not an
operating-system sandbox. Provider help is executed by that provider, so
`lykn NAME --help` may run code.

## ID-04g: Local Lykn project plugin commands

**Strength**: SHOULD

**Summary**: Register a command from a separate, locally owned Lykn project.
The consumer owns the registration and runtime permissions; the provider owns
its source build, Deno config, lock and local import overlay.

### Add a local provider from the consumer

For a provider that advertises one v1 plugin package and one CLI export, use
the public installer instead of hand-writing the nested registration:

```sh
# In the provider, the author builds the source first.
cd ../greeter
lykn build

# In the separate consumer, inspect the proposed edit, then add it.
cd ../consumer
lykn plugin add ../greeter --dry-run
lykn plugin add ../greeter
lykn plugin list
lykn greeter test-command Ada
```

`lykn plugin add SOURCE` resolves `SOURCE` from the original caller directory,
then discovers the consumer root normally. `--package PACKAGE` and
`--entrypoint EXPORT` select exact metadata when the provider has multiple
eligible packages or exports. `--command NAME` selects one provider-declared
v2 command profile; when only one declaration applies it is selected
automatically. An entrypoint with no matching declaration remains available
as a bare-export fallback. `--as COMMAND` changes the installed command name;
it does not change a selected declaration's static summary or permissions.
Without a declaration, the package basename supplies the command name and
`Run NAME plugin` summary fallback. Ambiguity lists available choices.
`--dry-run` reports the selected provider, package, export, command, grants and
before/after command catalogue without changing the manifest or Deno cache.

The generated provider has `buildPolicy: "existing"`. Add remains static and
does not build, import, evaluate or run provider code. It may register an
admitted but unbuilt export, but invocation then fails with an instruction to
run `lykn build`; it never builds implicitly. On invocation, Lykn rechecks the
source declaration, selected output and declared assets, requiring confined
regular built files and exact source/built asset bytes before launching the
program. The build has no source-freshness manifest, so authors must rebuild
after changing source. This check does not claim that an existing JavaScript
output matches source edits made after its build.

By default the consumer grants only `LYKN`, `LYKN_PLUGIN_CONTEXT` and the exact
built files declared as provider assets. Repeat `--runtime-arg=ARG` to extend
that policy with a bounded `--allow-read=PATH`, `--allow-write=PATH`,
`--allow-env=NAME` or `--allow-net=HOST[:PORT]` scope. Broad, wildcard, bare,
run, FFI, import and all-permission grants are rejected. An asset path containing
a comma cannot be encoded as a narrow Deno read scope and is refused unchanged;
Lykn never broadens it to a directory.

A v2 provider may declare extra read, write, environment or network scopes on
each command. `plugin add` shows these separately from automatic asset and
context grants. A declaration requires an exact repeatable
`--grant=CATEGORY=RESOURCE` for each requested scope; broad `--runtime-arg`
permissions do not acknowledge a declaration during installation. Missing or
mismatched installer acknowledgment refuses before changing the consumer
manifest or package cache. This is not a universal runtime-consent protocol:
legacy and manually written registrations retain consumer-owned runtime
policy, and the selected runtime enforces its actual permissions. Paths are
consumer-relative, and a single leading `./` is normalized for matching.

The consumer manifest editor preserves object order and exact signed/unsigned
64-bit integers. It refuses add or dry-run unchanged when any JSON number in the
manifest is a decimal, exponent, negative zero or outside the supported range,
even in an unrelated setting. This deliberate safe-editing boundary is visible
in `lykn plugin add --help`; advanced users can keep using the manual adapter
below. Repeated identical registration is a byte-preserving no-op; a conflicting
claim is rejected without rewriting the file.

### Add a published package command

For a published CLI package, use the exact JSR version pin from the consumer:

```sh
lykn plugin add jsr:@lykn/plugin-fixture@0.1.0 \
  --dependency plugin-fixture --as fixture-tool --dry-run
lykn plugin add jsr:@lykn/plugin-fixture@0.1.0 \
  --dependency plugin-fixture --as fixture-tool
lykn fixture-tool Ada
```

`--dependency KEY` selects the root `project.json` imports key. Without it,
add reuses the sole key whose string value exactly equals the pin; multiple
matches require an explicit key. With no match, it selects the canonical
package identity and refuses if that key already has another value. It never
retargets an existing application import. `--package` remains local-source
only. `--entrypoint` selects a descriptor-advertised CLI export. `--command`
selects a v2 provider declaration, with one applicable declaration selected
automatically; an export with no declaration remains a bare-export fallback.
`--as` changes the installed command name without replacing a declaration's
static summary. Without a declaration, the package basename supplies the name
and `Run NAME plugin` summary fallback.

Registry add accepts only `jsr:@scope/package@X.Y.Z`, not ranges, npm pins or
latest tags. It verifies version metadata and the descriptor against the
published file inventory, prepares the selected graph and tool lock, then
activates the combined import and command registration in `project.json` last.
It does not build the consumer or evaluate provider code. The default runtime
policy grants the Lykn context environment names and exact declared asset
files from the verified package generation. The generated asset grant is stored
relative to the consumer root, for example
`target/lykn/plugins/packages/<scope>/<name>/<version>/<integrity>/files/<asset>`;
it resolves against each consumer's working directory after preparation. This
lets another consumer use the same manifest and tool lock while preparing its
own package files. Repeat `--runtime-arg=ARG` to add bounded explicit
permissions. `--dry-run` reads bounded metadata and descriptor bytes and reports
the plan, but writes no persistent consumer cache, lock or manifest and does not
preflight the unexecuted dependency graph.

Version-2 declarations may request extra read, write, environment or network
scopes for one command. The installer lists them apart from automatic context
and asset grants. Each request needs an exact repeatable
`--grant=CATEGORY=RESOURCE`; an explicit `--runtime-arg` does not satisfy this
consent. Missing consent refuses before prepared cache, tool lock or manifest
changes. Paths are consumer-relative, and one leading `./` is normalized for
matching.

Use `--offline` only when the selected import alias already has a matching
committed package pin and entrypoint, an admitted graph state (a null graph is
valid for a dependency-free package), a verified local generation, and the
required Deno dependency material. A warm global DENO_DIR, an unlocked
generation or another alias's graph is not sufficient. A known missing
selected entrypoint is rejected before dry-run success; dry-run does not
preflight Deno's frozen dependency graph. An online repeat can restore missing
prepared state, while corrupt existing selected cache refuses without silently
refetching it. If tool-lock replacement commits but parent-directory sync fails,
plugin add returns nonzero `COMMITTED` and does not attempt manifest activation.
The new command remains inactive; an identical registration that was already
active remains active. Ordinary `lykn add` remains a library import; package
add is the command-install path. The manually authored package registration
below remains available for advanced consumers.

The consumer catalogue remains v1. Provider source metadata accepts v1 and v2;
v1 remains strict and unchanged. The provider registration grammar gains the
optional `buildPolicy` field. An older/pre-onboarding host rejects that field
for the generated entry instead of auto-building it; its existing entry
isolation keeps unrelated valid commands available. Manual
registrations which omit the field retain the historical build-on-invocation
behavior described below.

In the consumer's `project.json`, use the same version-1 command catalogue:

```json
{
  "lykn": {
    "plugins": {
      "version": 1,
      "commands": [
        {
          "name": "example-tool",
          "summary": "Run the local Lykn tool",
          "provider": {
            "kind": "lykn-project",
            "project": "../example-tool",
            "package": "@example-tool/example-tool",
            "entrypoint": ".",
            "runtimeArgs": ["--no-prompt"]
          }
        }
      ]
    }
  }
}
```

From the consumer directory, `lykn new example-tool --path ..` creates that
sibling provider. Its generated package metadata declares
`name: "@example-tool/example-tool"` and `exports: "./mod.js"`, so `.` is
the real public export key. Keep the provider project separate; add the
registration above to the consumer's `project.json`.

```sh
lykn new example-tool --path ..
lykn plugin list
lykn example-tool
```

The command prints the scaffold greeting after building the provider. To expose
a named CLI entrypoint instead, add a source file such as `cli.lykn` and set
that package's `exports` object to `{ "./cli": "./cli.lykn" }`; register
`entrypoint: "./cli"` in the consumer.

`project` is an explicit absolute path or a directory relative to the
consumer root. It must contain its own `project.json` and be a distinct
project. `package` must exactly match one workspace package. `entrypoint` is
an exact public export key (`.` or `./...`) in that package's `deno.json`;
string `exports` supplies only `.`, while object exports select an exact
string value. Lykn accepts `.lykn`, `.lyk` and `.js` targets, preserves nested
paths, and does not guess a private `mod.js` or fall back to a registry.

For this manual legacy registration, invocation runs the actual host
executable's `build` command with the provider root as its working directory,
then runs the selected built program with the provider's `project.json` and the
consumer root as runtime cwd. The whole provider workspace is built; the
consumer workspace is not built. A failed build or missing authored export
source never runs an old build output. Root help and `lykn plugin list` remain
metadata-only. `plugin add` selects the existing-output policy explicitly, so
its generated command follows the build-first workflow above.

`runtimeArgs` is an optional array of existing `lykn run` Deno flags, such as
scoped `--allow-read`, deny flags, `--allow-all`, `--no-prompt`,
`--cached-only` and `--frozen`. It is consumer-owned and relative permission
paths use the consumer root. Config, lock, import-map, permission-set, watch,
inspector and script-selection flags are rejected. Version-2 provider
capabilities are requests only; each needs explicit consumer consent with
`--grant`. The provider's project config, lock (default
`deno.lock`, explicit path, or `false`) and `project.local.json` imports remain
provider-owned. A nonempty overlay produces an import map under the provider's
ignored `target/lykn/plugins/`; it does not rewrite either project's config or
consumer lock. An overlay cannot be combined with a provider `importMap` field.

The existing five-field `LYKN_PLUGIN_CONTEXT`, exact native command tail,
inherited I/O and numeric runtime exit behavior apply to both provider kinds.
Provider source and compiler/macro execution remain trusted; Deno runtime
permissions do not sandbox the build. This local adapter does not install
packages or implement a same-workspace build shortcut.
See the runnable [paired local provider and consumer example](../../examples/plugins/README.md)
for build, help, runtime arguments, file permissions and cooperative watch
mode. Both adapters inherit stdin, stdout and stderr and return the selected
child's numeric exit status. A provider may install its own signal listener for
foreground Ctrl-C cleanup; terminating only the selected provider process
without a numeric exit leaves Lykn to report the named command failure. Lykn
does not supervise arbitrary descendants or promise their cleanup.

## ID-04h: Prepare a publishable Lykn provider package

**Strength**: SHOULD

**Summary**: A package author may declare selected public exports and explicit
assets for a compiled runtime/tooling package, then inspect the generated
descriptor and validate its JSR payload locally.

```json
{
  "name": "@lykn/plugin-fixture",
  "version": "0.1.0",
  "exports": {".": "./mod.lykn", "./cli": "./cli.lykn"},
  "lykn": {
    "kind": "tooling",
    "plugin": {
      "version": 1,
      "entrypoints": ["./cli"],
      "assets": ["templates/greeting.txt"]
    }
  }
}
```

Version 2 preserves the existing package identity and entrypoint/asset
representations and may add an optional static command profile:

```json
{
  "lykn": {
    "plugin": {
      "version": 2,
      "entrypoints": ["./cli"],
      "assets": ["templates/greeting.txt"],
      "commands": [{
        "name": "greeter",
        "entrypoint": "./cli",
        "summary": "Greet a person",
        "capabilities": [
          {"kind": "env", "name": "GREETING_STYLE"},
          {"kind": "read", "base": "consumer", "path": "config/greeting.json"}
        ]
      }]
    }
  }
}
```

### Provider metadata versions and v2 declarations

The version inside `lykn.plugin` and the generated `lykn-plugin.json`
descriptor describes provider metadata. It is separate from package SemVer.
Version 1 remains strict: a v1 source or descriptor must not contain
`commands`, including `null` or an empty array. Version 2 is supported by hosts
that implement it; older hosts reject it. This does not change the consumer
catalogue, invocation context, or `lykn.plugins.lock.json`, which remain version
1. The published `@lykn/plugin-fixture@0.1.0` example is v1; the v2 examples
here describe local, staged and generated providers, not a published v2 package.

The source metadata and generated descriptor have different shapes:

| Field | `lykn.plugin` source | Generated `lykn-plugin.json` descriptor |
|---|---|---|
| `version` | Required integer `1` or `2` | Required supported metadata version |
| `package`, `packageVersion` | Taken from the enclosing package metadata | Required exact package identity and SemVer |
| `entrypoints` | Required list of public export keys | Required map from public export keys to emitted JavaScript files |
| `assets` | Optional list; omitted means `[]` | Required array, including when empty |
| `commands` | Optional in v2; omitted/empty means fallback, `null` is invalid | Optional in v2 with the same fallback/null rules |

Version 1 rejects a `commands` field altogether. Version 2 accepts up to 32
command declarations. Each declaration has a required `name` (1–128 ASCII
bytes, matching `[a-z][a-z0-9-]*`) and an `entrypoint` naming an advertised
executable export. An optional, non-null `summary` is nonblank, 1–160 Unicode
scalar values, and contains no terminal, line-separator or bidi-formatting
controls. Duplicate JSON fields are rejected during strict metadata decoding.
Optional `capabilities` is a non-null array of at most 32 requests; omission
means an empty list. Unknown fields or capability kinds, duplicate names,
duplicate normalized requests, and malformed declarations are rejected even
when a declaration is not selected. Omitted or empty v2 `commands` preserves
the existing package-basename fallback.

The only capability request shapes are:

| Kind | Fields and limits |
|---|---|
| `read`, `write` | `{ "kind": "read", "base": "consumer", "path": "config/greeting.json" }`; path is 1–4096 UTF-8 bytes, relative to the consumer, with an optional single leading `./`. Clean slash-separated components are required; absolute paths, drive paths, backslashes, controls, empty/traversal components, wildcards and commas are refused. `.` explicitly requests the consumer project directory and still needs consent. Existing or lexical filesystem-root scopes are refused; a scoped non-root symlink is allowed. This is not a promise of confinement after filesystem changes. |
| `env` | `{ "kind": "env", "name": "GREETING_STYLE" }`; name is 1–128 ASCII bytes matching `[A-Za-z_][A-Za-z0-9_]*`. `LYKN` and `LYKN_PLUGIN_CONTEXT` are supplied automatically and cannot be requested. |
| `net` | `{ "kind": "net", "host": "example.org:443" }`; host is 1–259 ASCII bytes. Its nonempty host portion uses only ASCII letters, digits, `.` and `-`; an optional port is nonempty ASCII decimal digits parsed as an unsigned 16-bit integer (0–65535). This is not DNS-label validation. Wildcards and the existing unsupported IPv6 forms are refused. |

New summaries and capability resources reject Unicode control characters plus
U+061C, U+200E/U+200F, U+2028/U+2029, U+202A–U+202E and U+2066–U+2069.
Ordinary Unicode paths remain supported. These are v2 metadata limits; they do
not add bounds to v1 metadata, manual registrations, `--as`, or existing
consumer runtime policy.

One declared command is selected per add. A sole declaration is inferred;
multiple declarations require `--command` or an `--entrypoint` that uniquely
selects one. Supplied selectors must agree. `--as` changes only the installed
alias and cannot disambiguate profiles. An advertised executable export with
no matching declaration remains eligible for bare-export fallback, but a
matching declaration cannot bypass selection or consent. `--command` selects
metadata only: it adds no provider argument or new context field. The static
summary remains fixed when the consumer renames the command; fallback help uses
the selected installed name.

For every capability on the selected declaration, installation requires an
exact repeatable `--grant=CATEGORY=RESOURCE`, even if `--runtime-arg` already
grants a broader runtime scope. Paths match after only the optional leading
`./` normalization; environment names and hosts preserve their exact spelling.
No ancestor, case or coverage inference is performed. Duplicate, unrequested or
unsupported grant tokens are refused. Assets and the two Lykn environment
variables are automatic, not extra capability requests. Missing acknowledgment
is reported by both add and dry-run before persistent preparation or manifest
activation. This records the installer's acknowledgment of the declaration;
it does not establish a universal runtime consent protocol.

`lykn build` validates source metadata and emits the compiled JavaScript and
assets. `lykn dist` emits the package descriptor. Authors should rebuild after
editing source or metadata; Lykn does not store a source-freshness hash for the
compiled output.

Workspace runtime imports belong in the root `project.json`, where Lykn resolves
them for source runs and derives the staged JSR import map. For example, the
provider workspace declares its pinned path helper there:

```json
{
  "imports": {"path-util": "jsr:@std/path@1.1.4"}
}
```

Per-package `deno.json` imports are not a second Lykn runtime authority. Existing
package import entries remain available to legacy npm dependency metadata.

The entrypoint list uses public export keys; the target filenames may differ.
Lykn compiles `.lykn`/`.lyk` targets to their staged `.js` files and copies only
the declared regular-file assets. `lykn dist` generates `lykn-plugin.json` from
the package identity, version, selected export targets and asset list. Do not
write generated payload files under `target/lykn/dist/`.

```sh
lykn build
lykn run --no-prompt --allow-read=target/lykn/build/plugin-fixture/templates packages/plugin-fixture/cli.lykn Ada
lykn dist
lykn publish --jsr --dry-run
```

The runtime grant is explicit and scoped to the built asset directory. The
dry-run validates the local staged payload; it does not create or publish a
registry package. The package installation workflow is described in
[Add a published package command](#add-a-published-package-command). See the complete
[publishable provider example](../../examples/plugins/package-provider/README.md)
for its separate pure library export, executable CLI export and module-relative
asset read.

Commit the provider workspace's generated root `deno.lock` with its source and
configuration. After changing the authored dependency graph, run the normal
source workflow to update the lock, then commit those changes before any
publish command, including `--dry-run`; the clean-tree gate includes the lock.

## ID-04i: Prepare and run a pinned package command

**Strength**: SHOULD

**Summary**: A consumer may register one exact root JSR pin and an explicit
public export key, prepare its verified package files and import graph, then
invoke the selected compiled command.

```json
{
  "imports": {"plugin-fixture": "jsr:@lykn/plugin-fixture@0.1.0"},
  "lykn": {
    "plugins": {
      "version": 1,
      "commands": [{
        "name": "fixture-tool",
        "summary": "Run the published package provider",
        "provider": {
          "kind": "package",
          "dependency": "plugin-fixture",
          "entrypoint": "./cli",
          "runtimeArgs": [
            "--allow-read=target/lykn/plugins/packages/lykn/plugin-fixture",
            "--allow-env=LYKN,LYKN_PLUGIN_CONTEXT"
          ]
        }
      }]
    }
  }
}
```

The dependency names a string key in the root `project.json` `imports`
object. Its value must be one exact `jsr:@scope/name@version` pin. The
entrypoint is a public key from the package's exports; package subpaths and
ranges are not accepted. A manually written command has explicit
consumer-owned `runtimeArgs`; no grant is inferred for that manual registration.

```sh
lykn plugin list
lykn plugin prepare fixture-tool
lykn fixture-tool Ada
lykn plugin prepare --frozen --offline fixture-tool
```

Preparation downloads and verifies registry metadata and regular files, checks
the package descriptor, prepares the selected compiled entrypoint graph and
writes `lykn.plugins.lock.json`. It does not build or evaluate provider code.
The native lock records metadata integrity, selected public keys and the
entrypoint graph. Offline preparation requires a matching verified generation
and does not contact the registry. Frozen mode preserves the selected graph.
Invocation preflights that graph from the prepared cache, then runs the actual
compiled entrypoint with the consumer's working directory and the exact native
argument tail. The provider returns its numeric process status.

The native tool-lock replacement has an atomic commit point. Errors before the
rename preserve the previous lock. If parent-directory sync fails after the
rename, `plugin prepare` returns status 2 with a `COMMITTED`
durability-unconfirmed diagnostic; the selected prepared state is committed,
and the error does not mean the prior state was restored. For `plugin add`, a
committed lock durability error stops before manifest activation, as described
above.

The package provider remains publisher-controlled and should be trusted. Its
explicit runtime grants apply to invocation; they do not sandbox publication,
preparation or Lykn's build step. See the runnable
[package-backed consumer example](../../examples/plugins/package-consumer/README.md)
and the paired [provider authoring example](../../examples/plugins/package-provider/README.md).
The provider example's local JSR dry-run validates only its staged payload.
The `@lykn/plugin-fixture@0.1.0` version used by the paired consumer is
published on JSR, and that consumer's committed tool lock was generated from
the actual public version metadata by `lykn plugin prepare`. For another pin,
use the normal preparation command to generate its lock; never hand-author the
registry integrity or package graph.

## ID-04j: Reversible local override for a package command

**Strength**: SHOULD

**Summary**: Select a separate local source project for an already registered
package command, then restore the committed package pin with `unlink`.

From the package consumer example, link the matching provider project by the
registered command name:

```sh
lykn plugin link fixture-tool ../package-provider \
  --runtime-arg=--allow-read=../package-provider/target/lykn/build/plugin-fixture/templates
lykn fixture-tool Ada
lykn plugin unlink fixture-tool
```

The provider must declare the same package identity and public entrypoint in a
valid `lykn.plugin` descriptor. Linking records the canonical local project in
the consumer's ignored `lykn.plugins.local.json`; it does not fetch, build or
execute provider code. Invocation builds the selected provider with the actual
Lykn executable in provider cwd, then runs it from consumer cwd with the
provider's config, lock and import overlay. A selected broken or incompatible
source fails without falling back to a cached public package.

Each `--runtime-arg=ARG` is one repeatable value. The supplied vector replaces
the registration's `runtimeArgs` as a whole; it does not add to the committed
grants or infer permission from the provider path. With no `--runtime-arg`, the
validated source-policy vector from the committed consumer registration is
used. Relinking without arguments clears an earlier replacement. Relative
permission paths are rooted at consumer cwd. `unlink` removes the local
selection and restores the unchanged pin, package lock, cache and committed
permissions. Link appends the anchored state-file rule to the consumer
`.gitignore`, preserving existing bytes. In a detected Git worktree, selection
uses Git's effective-ignore check, so a later harmless line does not invalidate
an ignored state file; a tracked state file or failed/unverifiable Git check is
an error. An ordinary non-Git root needs no Git invocation. Unlink does not
read or change `.gitignore`, so it can remove an orphaned selection or recover
when that file is missing or unusable, provided the state is strict and Git can
verify the state file is untracked in a detected Git context. An absent
selection is already unlinked.

The ignore-file and local-state writes are separate atomic replacements, not a
two-file transaction. A failed link can leave only the safe ignore rule behind.
If local-state replacement reports `COMMITTED` with durability unconfirmed,
the new selection is active and is not rolled back; inspect it, then retry or
unlink as needed. Static help and `lykn plugin list` remain metadata-only.

---

## ID-04b: `lykn test` — Run Tests

**Strength**: SHOULD

**Summary**: Run tests via Deno's test runner.

```sh
# Run all tests
lykn test

# Run specific test directory
lykn test test/forms/

# Run a single test file
lykn test test/surface/func.test.js

# Test Markdown docs; extracts `lykn` fences by default
lykn test --docs docs/guides/

# Opt into another Markdown fence tag for docs mode
lykn test --docs src --fence lisp
```

Wraps `deno test --config project.json --no-check -A`.

The native command compiles discovered `.lykn` and `.lyk` tests into
`target/lykn/test/`, preserving their nested paths; `--out-dir` selects a
different staging directory. Files outside the invocation directory are placed
under `__external__/<root-id>/` within that output tree. Distinct source paths
that would collide at one staged output are rejected before the output
directory is cleared. Compiled files stay out of the source tree.

`--compile-only` skips the corpus Deno runner; when docs are also selected, the
documentation tests still run. Add `--docs <path>` to test Lykn blocks in
Markdown or HTML; docs alone do not also run the corpus. Supplying test
patterns with `--docs` runs the corpus first, then the documentation tests.
Deno receives its existing `-A` permission flag, and arguments after `--` are
passed through to `deno test`.

---

## ID-04c: `lykn lint` — Lint lykn Source (anti-patterns)

**Strength**: SHOULD

**Summary**: Lint `.lykn` **source** for anti-patterns and non-idiomatic
style — it judges what you *wrote* (pre-expansion), not the compiled JS.
Findings map to the `09-anti-patterns.md` catalog: every entry there labelled
**Linted (`rule`)** is a rule here.

```sh
# Lint files or directories (recurses; .lykn only)
lykn lint packages/ examples/ test/

# JSON output, for editors / tooling
lykn lint --format=json src/app.lykn
```

`lykn lint` is a native shipped command on the shared CLI host. Source linting
does not require a Lykn project or a Deno installation.

**Rule set** (17 rules; see `09-anti-patterns.md` for each rule's fix):
`no-require`, `no-eval`, `no-new-wrappers`, `global-isnan`, `no-arguments`,
`no-iife`, `no-delete-on-array`, `no-json-deep-copy`,
`prefer-surface-operators`, `or-for-defaults`, `for-in-on-arrays`,
`parseint-radix`, `sort-without-comparator`, `shadowing` (accidental shadowing
of an enclosing binding), `no-method-on-expression`, plus two test-file conventions
(`no-relative-source-imports`, `no-dirname-fixtures`). The linter is
**resolution-aware**: a lexically-bound name that matches a rule's trigger (a
param named `parseInt`) is a call to your binding, not a finding.

**Exit codes**: `0` clean · `1` findings · `2` usage / I-O error (a path that
doesn't exist, or a `.lykn` file that fails to parse — run `lykn check` first).
`.lyk` kernel files are **exempt** (kernel style is its own idiom).

> Per-finding inline suppression (a `; disable` comment) is not yet available —
> it needs source comment retention. Scope with paths in the meantime.

> **Not** `deno lint`: that lints the *compiled JS* and is run separately
> (`make lint` invokes both). `lykn lint` is the lykn-source linter.

---

## ID-04d: `lykn dist` — Stage Packages for Publishing

**Strength**: SHOULD

**Summary**: Stage all workspace members into `target/lykn/dist/<pkg>/`
with generated `deno.json` and `package.json`, ready for both JSR and
npm. `lykn build` remains the local build step and writes intermediate
artifacts to `target/lykn/build/<pkg>/`.

```sh
lykn build
lykn dist
```

Each package is staged according to its kind (set via `lykn.kind` in
the package's `deno.json`):

| Kind | `lykn.kind` value | What gets staged |
|------|-------------------|------------------|
| **Runtime** | `"runtime"` | `.js` files with workspace imports rewritten to `@lykn/` scope |
| **Macro module** | `"macro-module"` | All files (`.lykn`/`.lyk` + `.js`), plus a generated `mod.js` stub |
| **Tooling** | `"tooling"` | Same as runtime |

**Staging scope**: `lykn dist` stages from each workspace member's
package root (the directory containing its `deno.json`). Place package
entry points and directly-staged source files at the package root, not
under a top-level `src/` wrapper. Runtime and tooling packages stage JavaScript
only for current member-owned `.lykn`, `.lyk`, and `.js` sources. Macro modules
also stage their source files and generated JavaScript for current sources.
Outputs from deleted sources can remain in `target/lykn/build/`. When an
authored `.js` file takes over a path previously compiled from Lykn, its
bytes supply the staged output.

Example package `deno.json` with lykn metadata:

```json
{
    "name": "@lykn/testing",
    "version": "0.5.2",
    "exports": "./mod.lykn",
    "lykn": {
        "kind": "macro-module",
        "macroEntry": "mod.lykn"
    }
}
```

`lykn build --dist` is a deprecated alias for `lykn dist`. It remains
accepted in 0.6.x for migration, but new docs and workflows should use
`lykn dist`.

For runtime and tooling packages, declared public paths map to current
member-owned JavaScript in both generated metadata files. A string declares
the root entry. An object declares exactly its keys, including `.` only when
specified. npm `main` names that root target when present. Omitted or null
exports retain the legacy npm `mod.js` entry only when the current output
exists. Otherwise npm exports is empty and `main` is absent. Deno retains
null. Macro modules keep their separate generated `VERSION` stub and source
copying behavior.

The npm `files` array lists eligible staged files as sorted literal relative
paths. It includes current JavaScript, present README and LICENSE files, and
declared plugin assets and descriptor. Macro source files are included when
staged. Private JavaScript can be present in `files` while absent from the
public export map. The metadata accompanies the payload automatically.
Inspect both fields and exercise a local consumer to check the boundary.
Local resolution alone does not establish npm packing or registry publication.
Each `files` entry must be a clean UTF-8 relative path. The characters
`* ? [ ] { } !` are rejected in literal payload paths.

For an ordinary workspace, runtime and tooling package metadata includes
root external npm defaults. A member's `deno.json` imports override
root entries with the same alias key before dependency normalization.
For example, aliases `generator` and `generator/`
pointing to `npm:astring@1.9.0` and `npm:astring@1.9.0/` produce one
`astring: "1.9.0"` dependency in the generated `package.json`.
The alias is the source import name. The registry identity and explicit
version come from the target, excluding any subpath. Scoped identities
such as `npm:@scope/pkg@^2.0.0/subpath` retain `@scope/pkg`.

Identical literal versions coalesce. Different versions for one identity
fail staging with the package and alias context. Version text, including
internal ASCII spaces in ranges, is preserved without resolving it.
Missing versions, malformed identities and unsupported target shapes
fail. JSR and web imports do not become npm dependencies. Legacy
`./packages/` prefix imports retain their `@lykn/` caret conversion.
The source configuration stays unchanged. A failed stage can leave
partial output, since staging proceeds package by package.

The generated root `project.json` carries raw runtime defaults once for
the ordinary workspace. Registered runtime and tooling local source or
build targets map to live owned outputs, with source suffixes normalized.
Each runtime or tooling member's raw imports are written at its own
generated `deno.json` base. External npm, JSR and HTTP(S) targets retain
their spelling, including custom aliases such as `generator` pointing
to `npm:astring@1.9.0`. Member-local targets must belong to that member.
Live `.lykn`, `.lyk` and owned `.js` output spellings map to staged
JavaScript, even before a fresh build. Directory prefixes retain their
layout. Use root mappings for cross-member edges.

Deno resolves member and root mappings at their respective bases.
Legacy rewritten root prefixes receive matching member compatibility
aliases for the emitted spelling, including exact keys beneath the
prefix and nested prefixes. Incompatible explicit and generated aliases
fail staging. Missing, escaping, symlinked, nested-owner or ambiguous local
targets fail before output is cleared. Existing mapped build targets and
ancestors must be free of symlinks, including dangling links. Arbitrary
development paths do not automatically ship. Keep the whole staged workspace
together. A package copied alone cannot inherit mappings from a missing root.
A registry subpath must also be exported by the actual dependency.

An explicit root `nodeModulesDir` travels with the ordinary workspace.
An absent or null value leaves Deno's default in effect. Legacy boolean
forms retain Deno's deprecated semantics. Deno may prepare cached
`node_modules` when configured. Tasks, development overlays, plugin-dev
settings, locks and permissions are not copied. Native loading still
requires scoped permissions as described in the native addon recipe.
Staging does not grant permissions or promise installation or lifecycle
execution.

Plugin workspaces retain their separate JSR import handling and preserve
compiled JavaScript bytes during staging. Macro modules retain their separate
metadata policy. The ordinary workspace inheritance rule does not apply
to every nonplugin member of a plugin workspace.

---

## ID-04e: `lykn publish` — Publish Packages

**Strength**: SHOULD

**Summary**: Publish to JSR, npm, or both. Automatically runs
`lykn dist` first unless `--no-build` is passed. Publishing refuses to
run with uncommitted changes unless `--allow-dirty` is passed
explicitly.

```sh
# Publish to JSR (default)
lykn publish --jsr

# Publish to npm
lykn publish --npm

# Dry run (verify without publishing)
lykn publish --jsr --dry-run
lykn publish --npm --dry-run

# Skip staging (assume target/lykn/dist/ is already staged)
lykn publish --jsr --no-build

# Override the dirty-tree safety gate when you intentionally need to publish
# with uncommitted changes
lykn publish --jsr --allow-dirty
```

### Note: `target/lykn/dist/` and the JSR publishing flow

JSR's `deno publish` operates on git-tracked files — gitignored files are excluded from the published package. This can create tension:
a developer may want compiled `.js` artifacts gitignored to keep
`git status` clean, but JSR needs them tracked.

The scaffold resolves this by treating `target/lykn/dist/` as generated
publish staging. `lykn publish --jsr` reads from `target/lykn/dist/`
directly via the filesystem, not via git, so gitignore exclusions do
not affect publishing. Source `.lykn` and source package `deno.json`
files remain tracked normally.

The dirty-tree gate is separate from generated staging: publish refuses
to run when tracked or untracked files are present so the shipped source
state is auditable. Use `--allow-dirty` only for an intentional,
reviewed exception.

---

## ID-05: `--strip-assertions` for Production Builds

**Strength**: SHOULD

**Summary**: Remove all type checks and `:pre`/`:post` contracts from
compiled output for zero-overhead production builds.

```lykn
;; Source
(func add
  :args (:number a :number b)
  :returns :number
  :pre (and (>= a 0) (>= b 0))
  :body (+ a b))
```

---

## ID-06: The Full Build Pipeline

**Strength**: MUST

```sh
# 1. Format lykn source
lykn fmt -w packages/myapp/main.lykn

# 2. Check syntax
lykn check packages/myapp/main.lykn

# 3. Build for distribution
lykn build
lykn dist

# 4. Run tests
lykn test

# 5. Run
lykn run packages/myapp/main.lykn
```

A typical `Makefile`:

```makefile
.PHONY: build test check fmt

build:
	lykn build

test: build
	lykn test

check: build
	lykn test

dist: build
	lykn dist

fmt:
	lykn fmt -w packages/myapp/*.lykn
```

---

## ID-07: `--kernel-json` for Debugging

**Strength**: CONSIDER

```sh
# See the kernel S-expressions as JSON (before JS codegen)
lykn compile packages/myapp/main.lykn --kernel-json
```

Useful for debugging macro expansions and surface-to-kernel
transformations. The output shows the intermediate representation
that the JS codegen consumes.

---

---

## Quick Reference

| Command | Description |
|---------|-------------|
| `lykn new NAME` | Create new project |
| `lykn add REGISTRY:NAME[@VERSION]` | Add an exact-pinned library |
| `lykn compile FILE` | Compile to JS (stdout) |
| `lykn compile FILE -o OUT` | Compile to file |
| `lykn compile FILE --strip-assertions` | Production build |
| `lykn compile FILE --kernel-json` | Debug kernel output |
| `lykn fmt FILE` | Preview formatted source |
| `lykn fmt -w FILE` | Format in place |
| `lykn fmt -c FILE` | Check formatting without writing |
| `lykn fmt --line-width N FILE` | Preview using a positive display-column width |
| `lykn check FILE` | Analyze source without output files |
| `lykn run FILE` | Run .lykn or .js file |
| `lykn test [PATTERNS]` | Run tests via Deno |
| `lykn test --docs GLOB [--fence TAG]` | Test Markdown docs; `--fence` is opt-in and repeatable |
| `lykn lint [PATHS]` | Lint lykn **source** for anti-patterns (see `09-anti-patterns.md`) |
| `lykn build` | Build workspace packages to `target/lykn/build/` |
| `lykn dist` | Stage publishable packages in `target/lykn/dist/` |
| `lykn publish --jsr` | Publish to JSR |
| `lykn publish --npm` | Stage + publish to npm |
| `lykn publish --dry-run` | Check without publishing |
| `lykn --version` | Show version |

---

## Related Guidelines

- **Project Structure**: See `10-project-structure.md` ID-26 for the
  compilation pipeline
- **Type Discipline**: See `05-type-discipline.md` ID-30 for
  `--strip-assertions`
- **Deno Runtime**: See `12-deno/12-01-runtime-basics.md` for
  `deno lint` on compiled output
- **Surface Forms Reference**: See `00-lykn-surface-forms.md` for the
  complete surface form catalog

---

## Native npm addons with `lykn add`

Lykn authors write ESM-oriented source and run it with Deno. A dependency can
still use Node-API compatibility and load a native library. This example uses
Turso 0.8.4 with a local database. It needs no hosted account or service.

Create a disposable project and enter it.

```sh
lykn new native-demo
cd native-demo
```

In the owning `project.json`, set the top-level `"nodeModulesDir": "auto"`
property alongside the existing fields. Keep the workspace and imports.
A native addon may need this local layout. Run the add from the project.

```sh
lykn add npm:@tursodatabase/database@0.8.4
mkdir -p packages/native-example
```

Inspect the bare and slash entries in `project.json` and the resulting
`deno.lock` and `node_modules`. Add prepares the raw owner configuration.
If preparation fails after the import is written, correct the cause and retry.
There is no need to create a symlink or run an npm executable.

A source-checkout scaffold can also create a nonempty `project.local.json`
for the local testing package. Inspect it before running. For this disposable
example, if the scaffold generated that testing overlay and you want to follow
the raw-config commands, save its bytes outside the project and remove only
that generated file. Ordinary projects may have no overlay. Keep any existing
development overrides you need and use the effective-config path described
below instead.

Save the following complete program as `mod.lykn` in the `native-example`
directory under `packages`.
The fixed row makes the result easy to check. The separate verify mode only
opens an existing database and queries it.

```lykn
;; Embedded Turso persistence smoke test. Run from the project root.
(import "@tursodatabase/database" (connect))

(func assert-person
  :args (:array rows)
  :returns :boolean
  :body
  (if (not (= rows:length 1))
    (throw (new Error
      (template "Expected exactly one saved person; got " rows:length))))
  (bind person (get rows 0))
  (if (not (and (= person:id 1)
                (= person:name "Sofie")
                (= person:answer 42)))
    (throw (new Error
      (template "Unexpected saved person: " (JSON:stringify person)))))
  true)

(async
  (func query-person
    :args (:object db)
    :returns :array
    :body (await (db:all "SELECT id, name, answer FROM lykn_smoke ORDER BY id"))))

(async (func create-and-query
  :args (:string path)
  :returns :boolean
  :body
  (bind db (await (connect path)))
  (try
    (await (db:exec
      "CREATE TABLE IF NOT EXISTS lykn_smoke (id INTEGER PRIMARY KEY, name TEXT NOT NULL, answer INTEGER NOT NULL)"))
    ;; Parameters carry values; the SQL contains no interpolated user data.
    (await (db:run
      "INSERT INTO lykn_smoke (id, name, answer) VALUES (?, ?, ?) ON CONFLICT (id) DO UPDATE SET name = excluded.name, answer = excluded.answer"
      1 "Sofie" 42))
    (bind rows (await (query-person db)))
    (assert-person rows)
    (console:log "PASS create, insert and query:" rows)
    true
    (finally (await (db:close))))))

(async (func reopen-and-query
  :args (:string path)
  :returns :boolean
  :body
  ;; A verifier must neither create a missing database nor write seed data.
  (bind db (await (connect path (obj :readonly true :fileMustExist true))))
  (try
    (bind rows (await (query-person db)))
    (assert-person rows)
    (console:log "PASS reopen existing database read-only:" rows)
    true
    (finally (await (db:close))))))

(bind mode (?? (get Deno:args 0) "smoke"))
(bind path (?? (get Deno:args 1) "target/turso-smoke.db"))
(if (not (or (= mode "smoke") (= mode "verify")))
  (throw (new Error "Usage: mod.lykn [smoke|verify] [database-path]")))

(console:log "Runtime:" Deno:version)
(console:log "Database:" path)
(if (= mode "smoke")
  (await (create-and-query path)))
(await (reopen-and-query path))
(console:log "PASS" mode)
```

On the measured macOS ARM64 setup, inspect the selected file from the project
root. On another platform, inspect the package's optional dependencies, loader
branch and actual installed file before choosing a grant.

```sh
file ./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node
```

For a raw configuration on that setup, run the example with the exact native
file. The three environment permissions let the loader read those names.
Leave the variables unset for the ordinary run.

```sh
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write \
  --allow-read=./node_modules \
  --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI \
  --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node \
  packages/native-example/mod.lykn -- smoke target/native01.db
```

The program prints the saved row and reopens it read-only. Verify in a fresh
process with the lock frozen. An absent database should fail without creating
one.

```sh
lykn run --no-prompt --cached-only --frozen --deny-net --deny-run --deny-write \
  --allow-read=./node_modules \
  --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI \
  --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node \
  packages/native-example/mod.lykn -- verify target/native01.db
```

### Local overlays and native trust

With no nonempty local imports overlay, `lykn run` passes the raw
`project.json` to Deno. With an overlay, Lykn writes
`target/lykn/project.effective.json`, rebases relative imports and drops the
workspace field. Deno can prepare a separate `target/lykn/node_modules` and
`target/lykn/deno.lock` beside that config. The add still edits and prepares
the raw owner. Inspect both configurations and locks. Use the actual selected
file in the effective tree and scope read access to its loader root. On the
measured setup the corresponding run is

```sh
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write \
  --allow-read=./target/lykn/node_modules \
  --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI \
  --allow-ffi=./target/lykn/node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node \
  packages/native-example/mod.lykn -- smoke target/overlay01.db
```

Use the same effective scopes with `--frozen` and `verify` for a fresh
read-only check. A grant for the raw file does not cover the effective file.

A missing import mapping fails during module resolution. A missing selected
binary can produce `MODULE_NOT_FOUND`; a denied environment read names the
variable, and a present file without FFI permission produces a permission
cause. Inspect the loader's cause chain when it reports a generic optional
dependency error. Avoid following its generic npm-install suggestion or
setting loader bypass variables.

Trusting a native library admits code with the process's operating-system
privileges. Deno's read/write scopes do not sandbox subsequent native system
calls. The example can create its local database with `--deny-write` because
the library performs that I/O. The verifier explicitly uses the library's
`readonly` and `fileMustExist` options. Keep database sidecars, including WAL
files, with the database while inspecting it. This example establishes the
measured local setup, with a warm cache, and makes no portability or production
backup guarantee.
