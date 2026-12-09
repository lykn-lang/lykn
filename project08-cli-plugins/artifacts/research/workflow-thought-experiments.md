# Plugin author and consumer workflows — thought experiments

Date: 2026-12-08. Author: Sofie / Codex.
Status: candidate workflow analysis, not an implemented or accepted contract.

Duncan requested a careful walkthrough of another project's dependencies,
compilation and invocation. This analysis follows one external tool author and
one consumer through published use, local development and failure cases. It
uses bounded source inspection and primary documentation, stopping at design
consequences. No packages were fetched/published, probes authored, dependencies
installed or Bitwig host actions performed. Scenarios are reasoning exercises,
not runtime tests. No arcs or slices are opened.

## Inputs and roles

Lykn source: `release/0.6.x`, `.worktrees/0.6.x`,
`82f1b65b92529979afd6c624183912ca31453927`, rechecked clean. Planning baseline:
`784ba28d`. See [initial assessment](initial-assessment.md) and
[Rust mechanisms](rust-mechanisms.md).

Use fictitious projects/packages throughout:

- **Tool author:** a separate `bitwig-tools` repository publishes
  `@example/bitwig-tools@1.2.0`, written in Lykn.
- **Consumer:** a `desk-controller` Lykn project wants `lykn bitwig build`,
  `lykn bitwig deploy` and `lykn bitwig doctor`.
- **Host:** the actual invoked `lykn` executable, which owns core dispatch,
  registration validation and the provider execution adapter.

Three dependency relationships must remain distinct: the host executable;
any ordinary libraries/optional SDK used by the tool author; and the consumer's
explicit tooling dependency and command binding. An SDK is optional design
work, not an existing package. No Rust crate has to link each external tool
into the CLI for the recommended process-provider architecture.

## What source establishes today

| Area | Current evidence | Consequence for the proposed workflow |
|---|---|---|
| Dependencies | `lykn add` writes exact-pinned bare/prefix import pairs and calls `deno info` for the bare package; failures can leave the pin written and exit 1. | Reuse dependency identity, but do not claim command activation is transactional or that every executable export is prepared. |
| Compilation | Package `.lykn`/`.lyk` sources compile under `target/lykn/build/<short-name>/`; workspace builds iterate all members. | The provider preparation step needs an explicit owner. Current whole-workspace build is not selective consumer-independent preparation. |
| Tooling staging | `stage_tooling` delegates to runtime staging. | Published tools currently stage JS rather than raw Lykn source. Consumer-side recompilation is not the natural published route. |
| Package metadata | Runtime staging calls `write_deno_json(..., None)`; that writer emits name/version/exports/lint and optional supplied Lykn metadata. | Tooling kind and future plugin declarations are not preserved by this path today; an in-source metadata block alone would disappear. |
| Data files | Runtime/tooling staging copies `.js`, generates declarations and copies root LICENSE/README; arbitrary package JSON/assets are not copied by that path. | A static command descriptor, templates or schema assets require deliberate staging support. |
| JSR exports | The source exports field passes into staged deno metadata. | A `./cli` subpath is a plausible distribution entrypoint when declared; it still needs graph/metadata validation. |
| npm exports | Generated package metadata hardcodes only `.` to `./mod.js`. | Do not infer npm parity for a `./cli` export from JSR behavior. |
| Internal workspace imports | The current rewrite maps recognized workspace prefixes to `@lykn/<prefix>/`. | Generic non-`@lykn` multi-package tool repositories need an explicit compatibility check or repair; this function is not a general publisher-name resolver. |
| Local development | `link` has built-output and macro-staging paths, with a documented literal-registry runtime limitation. | Reuse the concept, but a plugin-local override is not already proven for versioned executable exports. |
| Invocation | `run` uses current-directory config discovery and builds all consumer workspace members for a workspace source entry. | Calling that function unchanged could give the plugin the wrong graph/config or make doctor depend on a successful consumer build. |

Source anchors at the pinned revision:
[add/import pairs/cache](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/crates/lykn-cli/src/add.rs#L97),
[add command ordering](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/crates/lykn-cli/src/main.rs#L1701),
[staging](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/crates/lykn-cli/src/dist.rs#L104),
[workspace import rewrite](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/crates/lykn-cli/src/dist.rs#L79),
[metadata writers](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/crates/lykn-cli/src/dist.rs#L487),
[run](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/crates/lykn-cli/src/main.rs#L585),
[link](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/crates/lykn-cli/src/main.rs#L1776).

These are source-attested constraints. They do not establish a failed real
third-party package publication, or independent acceptance of an implementation.

## Scenario A — an independent author builds a reusable tool

The author works in a normal Lykn repository, outside Lykn's own source tree:

```text
bitwig-tools/
  project.json
  deno.lock
  packages/bitwig-tools/
    deno.json
    mod.lykn
    cli.lykn
    build.lykn
    deploy.lykn
```

`mod.lykn` can expose reusable library functions. `cli.lykn` is a separate
command program entrypoint; importing the library should not start the CLI.
Keeping the reusable library and command program separate also lets a consumer
use only one of them. This scenario chooses a program entrypoint to reason
about; a callable exported `run(context)` would need a host launcher and is a
different contract, not an interchangeable spelling.

The ordinary package exports can describe `.` and `./cli`, pointing at their
staged `.js` modules. The author edits Lykn source and uses Lykn commands:

1. Build/test the tool in the **author** project, using its imports, macros and
   compiler configuration. Authoring/compiler compatibility is checked here.
2. Stage the tool with `lykn dist`. The package's generated JS is a distribution
   artifact, not an authored source-tree requirement.
3. Validate that the command entry, static descriptor, data assets and the full
   runtime dependency closure survive staging. Metadata preservation and asset
   handling are new plugin-system obligations, not existing guarantees.
4. When separately authorized, publish the staged package through Lykn. This
   thought experiment does not authorize any actual publication.

The public descriptor needs a schema/protocol version, program entrypoint,
command metadata and runtime/host compatibility information. Its physical
location is undecided: preserved package metadata or a dedicated static file
are possibilities. It must be readable without evaluating the tool module.
If the package root intentionally offers only a CLI, dependency validation
must not wrongly require a library `.` export; choosing both in this example
must not become an accidental restriction on tool authors.

Every runtime dependency must resolve from the published graph. A provider
cannot rely on the author's private import map, workspace paths or developer
lockfile being present on the consumer's machine. Relative package modules or
properly resolved registry references are required. Tool-only dependencies must
not be pulled into the consumer application's runtime graph merely because the
consumer enables the command.

## Scenario B — a consumer declares the tool

The consumer adds the package as a dependency and explicitly binds a command to
its public executable export. The following configuration is **illustrative
future syntax**, not implemented or selected syntax. The package is fictitious:

```json
{
  "imports": {
    "@example/bitwig-tools": "jsr:@example/bitwig-tools@1.2.0",
    "@example/bitwig-tools/": "jsr:@example/bitwig-tools@1.2.0/"
  },
  "lykn": {
    "commands": {
      "bitwig": {
        "dependency": "@example/bitwig-tools",
        "entrypoint": "./cli"
      }
    }
  }
}
```

The normal exact-pinning shape is inspired by today's `lykn add`. The proposed
command block makes activation separate from importability. A future UX could
write it through a dedicated Lykn operation; no activation command spelling is
selected here. The host should use the dependency identity already pinned by
the project rather than maintaining another independently drifting version.

Registration validates names/aliases, protocol compatibility and export
existence. It must not evaluate provider code. A library import, transitive
dependency or nested dependency's own tool metadata does not implicitly
register top-level consumer commands. Explicit top-level opt-in keeps A's own
development tools from becoming B's commands when B depends on A.

Package acquisition/descriptor preparation may need network access once.
After preparation, `lykn --help` should be able to list the enabled command
from local validated metadata without downloading, compiling or evaluating it.
The location, integrity and invalidation of any generated metadata index need
specification. Missing/invalid provider records should not disable core help.
Merely declaring a dependency is not evidence its complete CLI graph is cached:
the `./cli` graph can differ from the default export's graph.

## Scenario C — the consumer invokes `lykn bitwig build`

This is the proposed dispatch trace, not a current runtime transcript:

1. **Select the consumer project.** Record both the original invocation cwd and
   the discovered project root. Match the exact command against core names,
   then the validated extension registry. Invalid core arguments stay errors.
2. **Resolve the selected identity.** Bind `bitwig` to the consumer's exact pin
   plus exported `./cli`. Do not guess a file inside Deno's cache or resolve
   an unpinned latest version. Apply an explicitly selected local override if
   present; report a broken override rather than silently falling back remotely.
3. **Prepare the provider.** For a published runtime/tooling package, its Lykn
   source was compiled by the publisher. The host resolves/caches the exported
   JS graph and checks compatibility; it does not normally run the Lykn compiler
   over that package again. Deno still loads/executes the JS.
4. **Construct provider execution.** Select the appropriate runtime config,
   lockfile, grants and entrypoint. Resolve a bare dependency alias to an actual
   executable module using the supported resolver/launcher contract; do not
   assume an import-map key can be passed unchanged as a script filename.
5. **Pass explicit context and argv.** For this program-style scenario the
   provider receives `build` and subsequent arguments unchanged. Specify the
   mechanism for context separately; it need not consume or rewrite user argv.
6. **Execute the tool's operation.** If building the controller needs core
   compilation, the tool invokes the actual host Lykn executable with core
   `build` and the consumer root as cwd. This reads the consumer's own project
   config. It does not recursively invoke `bitwig build`.
7. **Return output and lifecycle results.** Stream normal output, preserve
   diagnostics, propagate success/failure and enforce the specified interrupt/
   cleanup policy. Keep provider preparation failure separate from consumer
   compile failure and from deployment/host failures.

The host can initially use ordinary CLI callbacks for build services. A richer
structured project/build API is another design choice, not a prerequisite
inferred from this trace. The tool owns any Bitwig bundle/deploy behavior; core
`lykn build` is not proof of a host-loadable controller artifact.

The two compilation events are distinct: **compile the tool** in its author
project; **compile the consumer product** when a selected tool operation needs
that. `doctor`, `--help` or a metadata query should not acquire a hidden
dependency on compiling a broken consumer project.

## Context and graph ownership

| Item | Proposed owner / rule |
|---|---|
| Tool source compilation, including its macros | Provider project/config; never accidentally inherit whichever consumer subdirectory is cwd. |
| Consumer source compilation | Consumer project/config, invoked deliberately by the selected operation. |
| Provider runtime graph | The selected provider's resolved graph; no undeclared reliance on the consumer's unrelated aliases. |
| Reproducibility of the project executing the tool | A committed consumer-owned resolution/lock contract must include the tool and its dependency closure; the publisher's lockfile alone is insufficient. |
| Invocation cwd | Preserve exactly as context so path-valued user arguments have an explicit documented base. |
| Consumer project root | Pass explicitly; recommended working directory for project operations. |
| Provider location/assets | Resolve relative to provider modules/location, which may be a registry URL rather than a filesystem project root. Do not expose cache-directory layout as the public API. |
| Generated code/output | Ignored `target/` homes with clear ownership; provider preparation must not wipe consumer products or another provider's files. |
| Native host callback | The actual invoking Lykn binary, not a potentially older PATH binary. |
| Permissions | Explicit user-authorized grants with a documented path base; no automatic `-A`. Separate tool preparation, tool execution and any native child compiler privileges. |

Provider dependency configuration and consumer lock ownership are different
questions: a provider-specific runtime config can still participate in a
consumer-owned pinned resolution. The exact supported layout must be proved
against Deno, especially if a generated config lives under `target/`. Existing
effective configs rebase imports and remove `workspace`; do not assume lock
discovery and other relative fields follow automatically.

JSR supports named exports, and Deno provides import maps, lockfile/frozen
controls and cached-only operation. These are useful primitives, not proof of
the proposed combined workflow:
[JSR configuration](https://jsr.io/docs/package-configuration),
[Deno modules/import maps](https://docs.deno.com/runtime/fundamentals/modules/),
[Deno dependency management](https://docs.deno.com/runtime/packages/).

## Scenario D — develop against a local tool checkout

The consumer keeps its committed registry pin. A git-ignored local override
selects the tool author's checkout/build for development. It must preserve the
same command identity, executable export and public invocation contract.

Trace: edit tool Lykn source → prepare it using the tool's config → run the
consumer's usual `lykn bitwig ...` → observe the edit → remove the override →
use the original pin. No publication should be needed for the edit loop.

Choose preparation policy explicitly. A require-built local adapter can reuse
an author's completed `lykn build` without claiming new selective compilation.
A seamless source adapter could prepare the owning tool project automatically,
but must avoid building unrelated consumer members. If provider and consumer
share one workspace, that may require new build selection or a distinct tool
project configuration. Today's whole-workspace runner does not establish it.

Do not infer a correct invalidation scheme from source mtimes alone. Source,
macros/dependencies, compiler version/options and metadata changes can affect
prepared output. Use an explicit identity/invalidation policy, and give
concurrent preparations separate ownership or locking. Exact strategy awaits
design and witnesses.

Existing `lykn link` is precedent, not a proven solution for this trace. Its
bare built `mod.js` mapping and literal-registry macro override must be checked
against versioned command subpaths and provider metadata. A local descriptor
and code must come from the same selected override. A broken local checkout
must not quietly run an older published tool.

## Scenario E — upgrade, remove or share the consumer project

Upgrading the committed tool pin must select the matching descriptor and code
together, revalidate names/protocol/runtime requirements and prepare the new
executable graph. A stale descriptor from 1.2.0 must not describe code from
1.3.0. Decide transactional behavior explicitly: a failed update may preserve
the previous consistent selection or leave a clearly diagnosed unresolved
selection, but must not silently mix versions. Today's `add` writes config
before validation, so it is not evidence that this transaction is solved.

Removing the dependency must make a remaining command binding invalid; cached
old bytes must not keep it implicitly installed. Removing only the command
binding can leave the package available as a library. An explicit local
override must not accidentally be serialized into a published consumer package.

A colleague cloning the consumer repository should get the same pinned tool
through its committed dependency/activation/lock records. It should not require
the original developer's PATH or private checkout. User-wide executable tools
can be another source, but participation and collision rules must be explicit;
they must not silently replace a project's declared provider. Shipping the
consumer application should not carry its tool-only dependency graph unless
the application actually imports a shared library export.

## Adversarial thought experiments

All outcomes below are candidate design requirements, not test results.

| Case | Desired observation | Design consequence |
|---|---|---|
| Fresh clone, empty cache | First deliberate preparation resolves the exact enabled CLI export and its graph; failures identify what is missing. | Lock/cache the actual command graph, not only the default library export. |
| Warm cache, offline/frozen | The prepared pinned tool runs; a missing graph entry fails clearly without resolving latest or mutating the lock. | Separate cache availability, integrity and version pinning. |
| Consumer contains a syntax error | `doctor` and command discovery still work; an operation that compiles the product reports its compile failure. | Avoid unconditional consumer builds during provider preparation. |
| Consumer depends on a library that itself uses tools | Only explicitly enabled commands appear. | No transitive activation or dependency scanning that executes registration code. |
| Library and CLI share a package | A library import does not start command parsing; CLI-only packages also remain possible. | Distinct public entrypoints; no mandatory default export imposed accidentally. |
| Two versions or two providers claim `bitwig` | Ownership is explicit or registration fails with both identities; no load-order winner. | Bind command to a selected dependency identity; design aliasing deliberately. |
| Core reserves a formerly free name, including escaped input | Core remains callable; conflicting extension is diagnosed. | Revalidate against actual parser names/aliases, including `help` and `--` paths. |
| Invoke from a nested path or pass a path with spaces | Provider sees correct project/cwd and unchanged arguments. | Root discovery and argv/path-base contracts are separate. |
| Provider uses a different version of a consumer dependency | Its declared graph resolves according to the agreed policy, or incompatibility is explicit. | Do not merge import maps blindly; prove graph/scoping behavior. |
| Consumer/tool have different compiler/runtime/protocol needs | Incompatibility is detected before the affected operation with an actionable version identity. | Source compiler, published artifact runtime and host protocol are distinct compatibility axes. |
| Selected local tool build is missing/stale | Rebuild according to policy or explain how to prepare it; do not fetch/run a hidden fallback. | Local metadata/code selection and invalidation must agree. |
| Full provider help is requested | Behavior follows an explicit help contract. | Static command catalogue is easy; fully static detailed help needs a sufficiently rich descriptor. Delegating selected-provider help executes it and must be an explicit design choice. |
| Watch is interrupted or a build is concurrent | No unowned children or partial product advertised as complete. | Specify process-tree cleanup and output concurrency, not just spawn/wait. |
| Project tooling is absent on another machine | Consumer product runtime does not unexpectedly require the tool merely because it was used in development. | Keep tooling activation out of application imports and distribution closure unless explicitly imported. |

## Design conclusions to discuss

1. Treat a tool dependency, its explicit command binding and its preparation
   record as related but distinct things.
2. Prefer published compiled artifacts for registry tools; preserve a separate
   local source/build override experience.
3. Give tool preparation and consumer compilation separate roots/configuration
   and trigger points. This is the most important workflow boundary.
4. Preserve static descriptors and required assets in shipped packages; verify
   JSR and npm separately if both are in scope.
5. Start from a process-program contract for the walkthrough; choose callable
   exports, detailed static help, SDKs and host services deliberately.
6. Validate the selected CLI dependency graph, lock ownership and local
   overrides before calling the experience seamless. None follows just from
   the existence of `lykn add`, `lykn link` or a `tooling` package kind.

These refine the endorsed direction. They do not select syntax, scope ordering,
distribution targets, grants, compiler changes or implementation arcs. The
general third-party staging assumptions are recorded as a cross-project
candidate in the discovery register; no source fix or wider publishing audit
has been commissioned.
