# Runtime selection and portable host API

**Design proposal for review — 2026-12-16. No implementation.**

## Purpose and recommendation

Let an application choose Deno or Node while its portable Lykn source calls a
small, explicitly imported host API. Keep two interfaces separate: a native
CLI backend prepares and launches the selected executable; a source library
adapter supplies portable operations inside the application. The application
selects a backend once during its build. Ordinary emitted ESM imports connect
calls to that adapter; individual operations do not repeatedly detect the host.

Deno remains the default. Portable code is opt-in, and host-specific code stays
explicit. This adds a supported Lykn workflow around a technically possible
manual compile-and-run path; it does not introduce a new language backend or
promise that arbitrary Deno programs can run in Node unchanged.

All new names, configuration and commands below are proposed. They require
design review, source-baseline refresh and explicit implementation authority.

## Current baseline and owning sources

Inspected source home: `.worktrees/0.6.x`, branch `release/0.6.x`, commit
`d7ab04f41c6e3b52706956a65ff3a0fb457fa457`. This is a local source snapshot,
not a claim that GitHub's current release tip has the same revision.

- [Philosophy](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/docs/philosophy.md): source-only authoring, Lykn-only project operations and compiler-owned output quality.
- [CLI](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-cli/src/main.rs): `cmd_run` builds/compiles an entry, assembles Deno arguments and calls `exec_deno`. Runtime permission flags are Deno flags; they are not a backend selector.
- [Compilation](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-cli/src/compile.rs) and [macro expansion](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-lang/src/expander/mod.rs): native JavaScript emission and a Deno subprocess for user macro definitions/imports are separate responsibilities.
- [Configuration](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-cli/src/config.rs) and [build/staging](https://github.com/lykn-lang/lykn/blob/d7ab04f41c6e3b52706956a65ff3a0fb457fa457/crates/lykn-cli/src/dist.rs): project/package metadata and generated artifacts are CLI-owned integration points.
- [Project07 library direction](../../project07-core-library-research/project-plan.md): `lib/`, independently opt-in packages and selective entrypoints; no import means no standard-library payload. Runtime packaging here is proposed, not an already delivered standard library.
- [Project12](../../project12-language-workflow-hardening/project-plan.md): current import-map, dependency-identity, exports and relocated-staging responsibilities. Generating npm metadata does not by itself establish a portable Node application.

During the preceding conversation a small Lykn program importing `node:os`
and `node:console` was compiled with installed 0.5.2 and local development
0.6.0 binaries and run with Node 26.9.0 on macOS. The development compilation
also succeeded with Deno absent from PATH. This is a planner-attested exploratory
observation, not retained conformance evidence or a supported-version matrix.
It establishes neither arbitrary program portability nor current release support.

## 1. Runtime selection

Proposed root `project.json` setting, merged with existing `lykn` metadata:

```json
{
  "lykn": {
    "runtime": "deno"
  }
}
```

Proposed commands:

```sh
lykn run --runtime node packages/app/mod.lykn -- --label example
lykn run --runtime deno --allow-read=./notes.txt packages/app/mod.lykn
lykn build --runtime node
lykn dist --runtime node
lykn compile --runtime node main.lykn -o target/lykn/example/main.mjs
```

Precedence is explicit command flag, then effective root project setting, then
`deno`. A standalone invocation with no project uses the same default and can
use the flag. No environment variable, installed-executable autodetection or
per-package target override is introduced in v1. If a local project overlay
changes the setting, development commands may use it; dist/publish use committed
configuration unless explicitly overridden, matching existing overlay ownership.
Unknown or unavailable targets are errors; never fall back to another executable.

Selection and host options occur before FILE in `run`; everything after FILE
is a program argument under the existing contract. Remove only the CLI's optional
argument separator, preserving actual argument values/order thereafter. Resolve
the target once per invocation and pass an immutable target context through the
workspace graph. Imported libraries do not independently choose a runtime.

`run`, `build`, `dist` and target-aware `compile` share resolution. `check`,
format and source lint retain language semantics; they do not launch a selected
application host. Publishing consumes declared target artifacts and must not
silently restage them using the default. A standalone compile without the portable
module remains ordinary ECMAScript emission and gains no adapter payload.

`lykn test` currently has Deno-specific providers/macros. Node selection must
produce a clear unsupported-test-backend error before launching tests until a
separate portable testing contract is delivered; do not run Deno tests under Node
or silently use Deno for a requested Node test. Other Lykn CLI plugins keep their
own registered provider execution contract. An application's runtime setting
cannot retarget arbitrary tool providers or the compiler's macro evaluator.

## 2. CLI backend contract

Proposed implementation home: `crates/lykn-cli/src/runtime/`, with a common
interface and built-in Deno/Node implementations. This is a suggested ownership
boundary, not a selected Rust trait signature or public plugin ABI.

| Responsibility | Required contract |
| --- | --- |
| Identity and compatibility | Stable ID (`deno` or `node`), portable API version support, declared executable requirements and a checked supported-version range |
| Resolve executable | Locate the configured/default executable deterministically; diagnose missing/unsupported versions without installing or silently substituting anything |
| Validate invocation | Validate the target, command and backend-specific options before application execution or dependency acquisition |
| Prepare graph | Provide selected adapter entrypoints, ESM loading/dependency requirements and target identity to compiler-owned graph/build/staging |
| Plan launch | Produce executable plus an argument vector, cwd and intentional environment changes; use direct process spawning, never shell command strings |
| Execute/lifecycle | Inherit intended stdio, forward program arguments, preserve normal exit status, and handle signals/cancellation/child cleanup with explicit platform-specific results |
| Unsupported operation | Return an actionable diagnostic; no fallback to another runtime or stale build |

Configuration resolution, dependency locks, graph integrity and output ownership
remain shared CLI responsibilities. Backends provide host facts rather than
independently reimplementing the workspace builder. The extension point is
internal and versioned first. External backend discovery, executable plugins
and arbitrary backend installation need a later trust/distribution design;
Project08's CLI command plugins do not automatically constitute a runtime ABI.

There is no Deno-free compiler promise: user macros continue using their current
Deno evaluator. Explain a missing macro host separately from a missing application
runtime. A macro-free Node application may have a Deno-free deployment even if
its build environment uses Deno for tooling or other source units.

## 3. Portable library and static binding

Proposed source home: `lib/runtime/`, with common contract/helpers and separate
Deno/Node entrypoints. Recommended source spelling:

```lykn
(import "@lykn/runtime" runtime)

(bind text (await (runtime:read-text-file "./notes.txt")))
(await (runtime:write-stdout text))
```

`runtime` is an ordinary imported namespace, not a new global or special
language form. Colon member syntax and identifier conversion already fit this
call style. Exported operations are ordinary functions and constants. The module
is an opt-in library dependency; no automatic prelude is added. The exact package
version/distribution mechanism must be approved before implementation.

The build resolves the canonical source import to the selected adapter using
its parsed module graph and declared package interface. Emitted ESM must reference
real staged modules or declared installable dependencies; a consumer must not
need Lykn-specific loader hooks or the source checkout. Do not use global text
replacement or silently override unrelated user import aliases. Conflicting
canonical-runtime mappings or incompatible API versions are diagnostics.

Use one target/API version across transitive libraries, aliases and re-exports.
A library declaring Deno-only imports cannot gain Node support merely because
its consumer selects Node. Diagnose known incompatible imports where possible;
do not claim static proof of dynamic imports or host-global use. Explicit host
imports remain an escape for application authors and carry host-specific support.

The inactive adapter must not load, probe permissions, read environment values
or acquire other host effects. Importing the active adapter itself must also be
free of application I/O. Capabilities and fixed metadata are inert. Preserve
selective entrypoints and effect-aware tree shaking; do not collapse the whole
standard library into one barrel. Existing `@lykn/consl` remains the logging
owner; this module's raw stdio does not define object formatting or a new console.

Runtime/API version, effective dependency/config inputs and compiler version
must participate in incremental-build identity. Switching targets invalidates
incompatible output and cannot execute a previously successful target after a
failed rebuild. Proposed Node artifacts live under
`target/lykn/runtimes/node/{build,dist}/`; existing Deno output paths remain
compatible initially. Cache identity still includes Deno explicitly. A future
symmetric directory migration requires its own compatibility decision.

Target-aware `compile -o` that imports the facade must materialize its necessary
adapter modules within the generated output tree and emit resolvable imports.
Stdout-only compilation that cannot deliver those assets must diagnose the
missing delivery context and point to `-o` or `build`; never emit a dangling
facade import and claim the standalone result is runnable. Dependency-free
stdout compilation keeps its present behavior. Output-path ownership and
relocation are part of acceptance, not left for the user to repair.

## 4. Initial portable API v1

The following is semantic API notation, not proposed generic/type syntax.
Names are Lykn spellings; emission uses Lykn's normal identifier mapping. All file
and stream operations are asynchronous. File paths are strings in v1, relative
to process cwd or absolute in the host OS syntax; URL paths, cross-OS path
translation and global cwd mutation are outside this API.

| Operation | Result and portable contract | Deno implementation basis | Node implementation basis |
| --- | --- | --- | --- |
| `id`, `api-version` | Immutable target ID and contract version metadata | Adapter constants | Adapter constants |
| `supports?(feature)` | Boolean feature support, false for unknown names; no I/O or permission query | Adapter's versioned capability set | Adapter's versioned capability set |
| `read-file(path)` | Promise of fresh plain Uint8Array containing all bytes; directories are invalid inputs | Deno.readFile plus normalization | node:fs/promises readFile plus normalization; do not expose Buffer as the contract |
| `read-text-file(path)` | Promise of UTF-8 text; shared decoding rules below | File read plus common decoder as necessary | File read plus common decoder as necessary |
| `write-file(path, bytes)` | Promise of undefined after complete byte write; create or truncate a regular file, require existing parent directory | Deno.writeFile | node:fs/promises writeFile |
| `write-text-file(path, text)` | Promise of undefined; same file policy, common UTF-8 encoding | Common encoder and byte write | Common encoder and byte write |
| `args()` | Fresh array of application argument strings only; excludes runtime/bootstrap/entrypoint fields | Deno.args copied | Normalized application argv copied |
| `env-get(name)` | String or undefined if absent; empty string remains present; permission denial throws | Deno.env.get | node:process environment lookup |
| `cwd()` | Current absolute host working-directory string; no path-separator normalization | Deno.cwd | node:process cwd |
| `read-stdin()` | Promise of all stdin bytes to EOF; exclusive read, no implicit decoding or closing inherited stdin | Deno stdin reader | Node stdin stream |
| `write-stdout(text)`, `write-stderr(text)` | Promise of undefined after full UTF-8 write; no added newline, formatting or inherited-stream close | Complete-write loop over selected stream | Node stream write/completion and backpressure handling |
| `set-exit-code!(code)` | Set status for natural process termination; integer 0–255, does not terminate or cancel pending work | Deno.exitCode | node:process exitCode |

Canonical capability names are `fs.read`, `fs.write`, `process.args`,
`process.env`, `process.cwd`, `stdio.read`, `stdio.write`, `process.exit-code`.
Both initial full CLI-host adapters must implement all of them. Future hosts may
report a subset; unsupported operations reject/throw the specified unsupported
error. A capability does not assert access to a particular file or environment
variable and does not anticipate permission denial or resource failure.

UTF-8 decoding consumes one leading UTF-8 BOM, replaces malformed sequences
using the standard TextDecoder replacement behavior, and preserves remaining
characters/newlines. Encoding adds no BOM and does no newline conversion. Use
shared conversion when host convenience APIs differ. Binary results do not
alias internal reusable buffers. Writes are neither atomic nor durable-storage
guarantees; permissions, symlinks and filesystem races retain host behavior,
which must be documented rather than disguised as a portable sandbox.

Validate function arguments consistently: invalid path/value types, embedded
NUL in paths, invalid environment names (empty, NUL or `=`) and invalid exit
codes produce TypeError. Wrong-type misuse is distinct from a valid operation's
host failure. Environment lookup retains OS case rules. Parallel stdin reads
are rejected as invalid usage. Serialize writes per output stream in call order;
stdout and stderr have no shared ordering guarantee. Completion means the host
write has completed, not that another process consumed the bytes. Pipe errors
reject; callers must await writes. Status changes do not flush I/O by themselves.

### Failures

Promise-returning operations reject on operational failure; synchronous queries
throw. Proposed `RuntimeError` fields are `kind`, `operation`, optional `path`,
a readable `message`, and the original exception as `cause`. Stable kinds:
`not-found`, `permission-denied`, `already-exists`, `unsupported`, `io`.
Normalize only recognized host conditions. Preserve the cause and classify
unrecognized host errors as `io`; do not guess from English message text.
Error messages/native numeric codes are not cross-host equality contracts.
The error shape uses ordinary JavaScript-compatible errors; it does not depend
on proposed Option/Result packages, generic ADTs or trusted imported patterns.

### Primary host references

These documentation pages establish possible implementation bases, not adapter
parity or an approved support matrix. Consult version-specific documentation
again when implementation selects exact runtime versions.

- [Deno filesystem API](https://docs.deno.com/api/deno/file-system/): file operations and text decoding.
- [Node filesystem API](https://nodejs.org/api/fs.html): promise-based byte/text reads and writes.
- [Deno runtime API](https://docs.deno.com/api/deno/runtime/) and [Node process API](https://nodejs.org/api/process.html): process context and exit status. Node documents that forced exit can truncate pending output; v1 therefore exposes graceful status setting.
- [Node ESM](https://nodejs.org/api/esm.html): module loading and explicit extensions for relocated output.
- [Deno permissions](https://docs.deno.com/runtime/fundamentals/security/) and [Node permissions](https://nodejs.org/api/permissions.html): distinct host access models; no equivalence is inferred.

## 5. Permissions, dependencies and host boundaries

Keep existing Deno grants explicit and scoped. The Node backend rejects Deno-only
permission/config options before launching or acquiring dependencies; it must
not drop them, turn them into broader access, or imply equivalent sandboxing.
Selecting Node in config/CLI selects its documented native access model.
A future Node permission mode needs version-pinned threat/behavior requirements
and independent design; modern Node permissions are not assumed absent or
interchangeable with Deno's. The portable library never calls permission-request
APIs on behalf of callers or suppresses host denials. Host-controlled prompts
retain the caller's selected invocation policy.

The application's operation may legitimately need filesystem access even though
its adapter import must be inert. Distinguish compiler/dependency acquisition,
macro evaluation, tool-provider execution and application permissions. A graph
containing registry aliases or native dependencies must resolve, lock and stage
under the selected-target contract. Do not promise that Deno `npm:`/`jsr:`
specifiers or import maps are automatically valid Node ESM. Reuse applicable
accepted Project12 fixes; leave its unresolved scope and ownership visible.

Prefer existing Web APIs directly when their required behavior is portable
across the supported versions; do not wrap every host value under `runtime`.
HTTP servers, subprocesses, streaming protocols, signals as a source API,
workers, filesystem watching and native modules need separate contracts.
Do not return raw Deno/Node handles from v1's portable operations.

## 6. Future conformance and acceptance

Pin actual supported Deno/Node versions and OS coverage before implementation
claims. The same Lykn source and fixture expectations must exercise both adapters;
compare public values, effects, diagnostics and lifecycle, not only emitted text.

1. Run a small args-to-file-to-stdout application through `lykn` on both hosts;
   cover config default, override, spaces/Unicode, literal `--`, cwd and status.
2. Check exact binary/UTF-8 bytes, empty files, BOM, malformed input, truncation,
   nonexistent paths, wrong argument types and recognized/unrecognized errors.
3. Check absent/empty env, scoped Deno denial, all capabilities, stdin EOF,
   concurrent-read rejection, ordered/partial output, broken pipe and graceful
   nonzero termination after awaited output. Assert no import-time I/O.
4. Exercise target switching, changed config/lock/adapter version, transitive
   portable imports, re-exports, linked dependencies, failed rebuild and version
   conflict. Verify inactive backends never enter the executed graph.
5. Stage both target artifacts and execute them outside source ancestry. Verify
   real ESM imports, package exports/dependencies/assets and no hidden compiler
   executable/checkout requirement. Include a program without a portable import
   to demonstrate zero added library payload.
6. Preserve existing Deno/macros/providers/test contracts. Verify unsupported
   Node test requests and mismatched host flags fail before application effects.
7. Pair every source delivery with runnable Book examples and rendered prose;
   record native/public/browser compiler applicability explicitly. A new CLI
   target does not by itself extend browser compiler support or test coverage.

These are proposed acceptance obligations, all open in the [ledger](../ledger.md).
No executable prototype, new conformance suite, source edit, Book edit or runtime
compatibility certification is delivered by this document.

## 7. Alternatives and decisions before implementation

| Question | Recommendation and outstanding decision |
| --- | --- |
| Static binding or one auto-detecting artifact? | Static binding first: one selected host per graph, explicit dependencies/effects. A universal launch-time dispatcher is a later opt-in design. |
| Rewrite host calls directly in codegen or use a source adapter? | Ordinary imported adapter functions. Avoid teaching compiler special semantics for each filesystem/process operation. |
| Implicit runtime global or explicit import? | Explicit `@lykn/runtime` namespace import. Accept the canonical mapping/reservation and conflict rules before implementation. |
| Adapter delivery/version ownership? | Source in `lib/runtime/`, API v1 compatibility checked. Decide toolchain-bundled sources versus pinned package delivery, exact exports and licensing before opening Arc01; no new registry publication is authorized. |
| Executable overrides and supported versions? | Built-in deno/node IDs and checked executable versions. Set exact minimums and any explicit executable-path setting without adding arbitrary shell commands. |
| Scope of Node dependency support? | Support actual declared Node-compatible ESM dependencies and relocated execution. Set the first accepted registry/native-dependency population using Project12's owned contracts; no arbitrary Deno-graph conversion promise. |
| Portable tests? | Existing Deno tests remain Deno-specific. Define a separate future test API/backend before claiming `lykn test --runtime node` support. |
| Public compiler/browser routes? | Preserve current routes; explicitly choose adapter resolution/delivery requirements for each affected route. Browser/Bun backends are outside v1. |
| Release and sequencing? | Planned release unassigned. Approve this design, select the source release/task home and resolve overlapping config/staging work before opening executable assignments. |

Changing existing Deno-first guidance requires source-owned guide and Book edits
when the capability lands. This proposal does not silently revise current
language/toolchain policy or authorize implementation in another project.
