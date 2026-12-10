# CLI plugin contract — planning candidate v1

Current Arc03 close2026-12-10 Chicago:18child/7arc independently done at08,
current Mac/Ubuntu48566784981 and unconditional fresh composition PASS.
Accepted Arc01+Arc02 product6884 remains locally integrated to release/0.6.x;
dedicated codex/cli-plugins-scaffolder08 is unmerged. The
[arc contract](../arc03-plugin-create-reference/arc-plan.md) resolves bundled
Lykn/bootstrap/templates, scoped creation and the ordinary staged-child witness.
Its current scope supersedes historical active-home statements below; existing
registration/package/context contracts remain binding. Exact671 validation push
was separately approved; no further external action or Arc04 follows.

Current Arc02 detail2026-12-09: Arc01 is independently accepted at dacb3a79.
Whole Arc02 is now authorized on dedicated codex/cli-plugins-packages at that
accepted input. Its [shared package contract](../arc02-packaged-plugin-dependencies/artifacts/package-contract.md)
owns the concrete publisher/consumer/lock/override choices; S01 implements only
its publisher section. Original Arc01 candidate/history below remains intact;
current implementation home follows the governing project/arc, not the older
Arc01-only home described historically here. No publication authority implied.

2026-12-08. CDC: Sofie/Codex. Status: assignment contract adopted by Duncan's
explicit whole-Arc01 Autonomous Mode implementation request; no implemented
behavior or independent acceptance is implied. The prior proposed status is
superseded. This file resolves choices for the first slice rather than leaving
CC a menu. Later adapters are detailed near assignment within this direction.

## Authority and source

Duncan selected `release/0.6.x` for the Bitwig-compatible first implementation.
Lineage source: release/0.6.x, initially clean at
`82f1b65b92529979afd6c624183912ca31453927`. Publication, release version and
propagation into other branches remain unassigned/unauthorized. Planning is on
`planning`, never merged into source. Do not inherit compiler task-branch
features that have not been integrated into the actual source baseline.

Current implementation home is the exclusively reassigned checkout
`lang/.worktrees/0.6.x` on dedicated branch `codex/cli-plugins-local`; the
release branch ref remains unchanged. See governing project/arc authority.

Existing `clap`, `serde`, `serde_json`, `thiserror`, standard process/path APIs
and native Lykn compilation supply the first increment. No new execution VM,
native plugin ABI, async runtime or dependency is required for Slice01.

## Product boundary and sequencing

Lykn is the user-facing language/tooling front door. Independent providers
own domain behavior and their dependencies; the CLI owns registration,
dispatch, context and lifecycle. A provider must not require a core patch for
each new command. Normal user instructions use `lykn`, including preparation,
tests and distribution; compiler/runtime dependencies still exist internally.

Arc01 makes local providers usable. Slice01 delivers explicit executable
providers, catalogue help, listing and a real separately compiled Lykn probe
consumed through that executable adapter. Slice02 adds first-class local Lykn
project providers; Slice03 completes local lifecycle/portability and composition.
The small first slice does not claim automatic source preparation, package
installation or fully managed watcher shutdown.

Arc02 makes declared package dependencies usable as providers, including
metadata/assets/export integrity, tool graph/lock preparation and local
overrides. Arc03 supplies the Lykn scaffolder/reference and generated-child
consumer. Arc04 adopts the public contract in Bitwig. Arc05 teaches it in the
book, coordinated with the existing book-edition owner.

## Slice01 binding schema

Read this namespace independently of `config::ProjectConfig`, so invalid plugin
metadata does not change unrelated core build/compile configuration parsing.
Missing `lykn.plugins` means no plugin registrations. The proposed syntax is:

```json
{
  "workspace": [],
  "imports": {},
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

An array preserves duplicate command registrations for validation. Version 1
uses one owner for an entire top-level command; its tail can contain provider
subcommands such as `test-command`. Do not merge subcommands from two providers.
Names match `[a-z][a-z0-9-]*`; summary is a single line without control characters.
Reject unknown fields within a versioned registration/provider, empty program
paths, malformed fields and unsupported versions/kinds with indexed diagnostics.
This does not promise duplicate textual JSON-object-key detection beyond the
repository's JSON parser; duplicate registrations are duplicate array names.

`program` is an explicit absolute path or a path relative to the consumer
project root. Resolve the latter against that root before spawning; even a
single filename denotes that root's file, not an ambient PATH search. Prefix
`args` are explicit UTF-8 configuration strings. The command tail is native
`OsString` argv and is not concatenated, shell-interpreted or lossily converted.
No automatic PATH plugin discovery or permission grants occur.

## Core ownership and failure isolation

Reserve every actual core name/alias from the built Clap definition, including
generated `help`, and the core `plugin` management namespace. Revalidate the
selected external name even when Clap captured it after an initial `--`.
Invalid arguments to a recognized core command remain core parsing errors.

Malformed individual entries are disabled with diagnostics. Duplicate names
disable all entries claiming that name, never last/first-wins. A core collision
disables that registration, not the core command. Valid unrelated registrations
remain usable. An invalid container/version makes the plugin catalogue empty
with its diagnostic. A syntactically invalid whole `project.json` is still an
invalid core config; this contract does not repair that independently.

Core operations do not fail merely because the plugin namespace is invalid.
Core `--version` stays quiet and available. Root `--help` exits 0, shows core
help plus sorted valid plugin summaries, and reports catalogue diagnostics.
`lykn plugin list` lists sorted valid names/summaries, reports diagnostics on
stderr and exits 2 if any exist, otherwise 0. Catalogue operations never run,
build, fetch or stat-check provider executables.

`lykn NAME --help` belongs to the selected provider and can execute it. Static
catalogue help is not a guarantee of static detailed help. In Slice01, existing
`lykn help <core>` remains unchanged; `lykn help <extension>` is not yet a new
interface. Document `lykn NAME --help` for provider help. A later implementation
may add an equivalent route without changing this ownership policy.

If NAME has a disabled registration, diagnose it and exit 2 without spawning.
If NAME is unknown, use Clap's core-only parser (external capture disabled)
over the original argv to preserve ordinary unknown-command diagnostics and
suggestions. Do not launch similarly named executables or retry an invalid
core invocation as a plugin.

## Invocation contract v1

The executable receives configured prefix args followed by the exact tail after
the plugin name, including any `--` within that tail. The top-level plugin name
is not redundantly inserted in argv. The child cwd is the consumer project
root. Preserve the original invocation cwd separately.

Inherit normal process I/O/environment, overriding only the two host-owned
variables below. Do not inspect or record unrelated environment secrets.

- `LYKN`: absolute path returned by the actual host's `current_exe`, not a
  lookup of the possibly stale PATH binary.
- `LYKN_PLUGIN_CONTEXT`: JSON with exactly the v1 fields `version: 1`,
  `command`, `projectRoot`, `invocationCwd`, and `lyknExecutable`.

Paths in this JSON are absolute UTF-8 strings. If a path cannot be represented
losslessly, return a named encoding error before spawning; do not silently
replace bytes. Native argv remains native argv. Slice01's live Lykn/Deno probe
tests UTF-8 arguments; a native-argv construction check covers non-UTF-8 Unix
args without claiming Deno/JS can represent arbitrary OS bytes.

Normal numeric child exits are propagated, including 17 in the negative
control. Failed spawn/wait and non-numeric termination return 1 with a command-
identified diagnostic; configuration/dispatch errors return 2. Library/module
helpers return typed errors/status values, not `process::exit` or panics.
The existing executable boundary may map the final result to process exit.
No automatic retry, shell fallback, timeout, `-A`, or safety-bypass flag.

Slice01 uses synchronous process execution and inherited foreground behavior.
It does not add a custom signal handler or claim whole-process-tree cleanup.
Arc01 Slice03 must define and witness the final supported interrupt/watch
behavior before local-provider arc acceptance. An ordinary child process is
not an OS sandbox; Deno flags do not constrain a native compiler callback.

## Local Lykn provider direction — Arc01 Slice02

Preparation update, 2026-12-08: the [S02 plan](../arc01-local-plugins/slice02-lykn-project-provider/slice-plan.md)
now resolves the full local schema, owning config/lock/overlay, explicit runtime
flags, export selection and failure/status oracles under the adopted direction.
It is issued against independently accepted S01 at3d3a9feb. The earlier “detail
when prepared” wording below is historical direction, not an unresolved choice
left to CC. Assignment is not implementation acceptance.

Use a distinct `lykn-project` adapter bound to an explicit provider project,
package identity and exported program entrypoint. Detail its full schema when
Slice02 is prepared; Slice01 rejects this kind rather than pretending support.
The adapter prepares source in the provider's owning project/config using the
actual Lykn executable, then runs generated JS with the provider runtime
configuration and explicit consumer context. It must not build the consumer
merely to run the provider. Existing whole-provider-workspace builds can be
used without claiming new selective compilation. A same-workspace convenience
route needs explicit source/build selection; do not assume a future compiler API.

Select provider runtime permissions only from explicit consumer configuration;
dependency-authored requests are not grants. Preserve existing run allow/deny,
no-prompt, frozen and cache-only semantics. No implicit `-A`. Provider source
compilation/macro expansion and runtime permissions are distinct trust boundaries.
Runtime configuration, lock path and relative path rebasing need concrete tests.

## Packaged providers and local overrides — Arc02

Bind a command to a consumer-declared pinned dependency and exported program,
not to a second drifting version string. Published runtime/tooling providers
ship compiled JS; their author's compiler/macro inputs are not recompiled by
the consumer. Prepare the selected CLI graph, which can differ from `.`.
JSR is the proposed first registry delivery route; preserve existing npm
behavior and record npm plugin-export support as a separate pending decision.
No existing npm plugin-install parity is claimed.

Preserve static plugin metadata and assets through staging. Fix generic package
identity assumptions only where needed for the selected delivery and preserve
existing `@lykn` packages. Verify actual consumer artifacts, graph integrity,
lock ownership, local override restoration and compatibility. One project's
tool dependencies must not automatically activate in downstream consumers.

A committed consumer-owned resolution contract covers tool execution; the
publisher's lock is not that contract. A git-ignored explicit local override
must select matching descriptor and code, never silently fall back remotely
when broken. Detail transactions, lock layout and runtime scopes before Arc02
assignments; no source fix is authorized merely by this design direction.

## Scaffold/reference and book

The core owns `plugin`; `create` will delegate to a supplied Lykn scaffolder
using the same execution/context boundary. Specify bundling and version pinning
in Arc03 without relying on the tool to install itself. Templates are shipped
assets. The generic reference can be this scaffolder; no extra project-report
tool is required. Its test creates one child, builds/tests/stages it, activates
it normally in a separate consumer, then runs `lykn test-plugin test-command`
with distinctive assertions. There is no unbounded recursive test chain.

Book coverage is a project delivery obligation. Explain the unified `lykn`
language/tooling command, contrast with separate Cargo/Rebar3 tooling commands,
credit inspirations, walk through the reference and teach third-party authoring.
Do not claim that most other languages cannot expose plugins, that Lykn has no
runtime/compiler dependencies, or that a REPL exists in the current CLI. This
does not add a REPL implementation requirement.

## Explicit later-scope decisions

User-global registries/ambient PATH discovery, plugin build hooks/provider DAGs,
native shared libraries, embedded VMs/Wasm and a rich compiler SDK are not
required for the proposed first delivery. Re-enter when a concrete consumer
needs them and design/version/permission obligations are agreed. This preserves
arbitrary explicit third-party command support rather than requiring each
provider to be added to the core. Public registry publication, releases, pushes
and source-branch propagation retain separate authority.
