# Lykn CLI plugins — initial research

Date: 2026-12-08. Author: Sofie / Codex, acting as research and design contributor.
Status: initial investigation, self-checked; recommendations are unapproved.
Saved at `project08-cli-plugins/artifacts/research/initial-assessment.md` on
Lykn's existing `planning` branch after Duncan's explicit layout approval.
See the [project entrypoint](../../project-plan.md) and [ledger](../../ledger.md).
This is not an implementation assignment.

## Request and stopping condition

Duncan wants user-provided commands integrated as `lykn <command>`, with no
conflicts with core commands. Bitwig controller-development tooling is the
immediate consumer; extensibility should remain useful to unrelated projects.
Rebar3 is the named inspiration. This investigation covers the current CLI,
existing planning coverage, relevant external models, a candidate direction,
and decisions needed before project definition/design/decomposition. It stops
at that assessment. No plugin implementation, registry, host deployment,
compiler change, or exhaustive ecosystem survey is authorized by this report.

## Evidence baseline

| Owning source | Inspected revision / scope |
|---|---|
| Lykn `release/0.6.x`, `.worktrees/0.6.x` | `82f1b65b92529979afd6c624183912ca31453927`; primary source and freshly built CLI |
| Lykn `release/0.7.x`, `.worktrees/0.7.x` | `e693bf98f13d859c9ec6a1ff941bdb8d830aa62c`; command declarations only, not runtime acceptance |
| Lykn `release/0.8.x`, `.worktrees/0.8.x` | `c733f7abe1a2d205aa18b10927dca9e32f340a45`; command declarations only, not runtime acceptance |
| Lykn `planning`, `.worktrees/planning` | `5b5d0400566f5e555bd540ae184b01c8c2a45c72`; index, project-plan and backlog search, selected research context |
| Bitwig `planning`, `bitwig/.worktrees/planning` | `c7481135ce40483f7cf2a4843d7349d58bfd1ecd`; `project01-foundations/project-plan.md` |

Source homes are relative to `/Users/oubiwann/lab/lykn/lang`, except Bitwig.
All inspected Lykn release/planning worktrees were clean before work; 0.6.x
and planning remained clean after the checks. Generated build files are ignored.
Planning is not a source tree and must never be merged into source.

## What exists today

1. The CLI parses a fixed `Commands` enum and dispatches through a fixed match.
   There is no external-command variant in that baseline. Declared commands are
   `fmt`, `check`, `compile`, `run`, `test`, `lint`, `new`, `build`, `dist`,
   `add`, `link`, `unlink`, `publish`; Clap supplies `help`.
   [Declaration and dispatch](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/crates/lykn-cli/src/main.rs#L150).
2. `project.json` already contains Deno-style `tasks`, and scaffolding emits
   tasks that invoke Lykn. There is no `lykn task` command or implicit named-task
   dispatch. The typed `ProjectConfig` contains workspace members and imports,
   not a command registry. Existing task keys such as `build` and `test` collide
   with core names, so silently promoting all tasks would be a poor migration.
   [Config](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/crates/lykn-cli/src/config.rs#L112),
   [scaffold](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/crates/lykn-cli/src/main.rs#L1379).
3. A `tooling` package kind exists, but its metadata has no command declarations.
   Its build treatment is the runtime-package treatment; that label does not
   establish plugin activation or an SDK.
   [Package metadata](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/crates/lykn-cli/src/config.rs#L43).
4. `lykn run` provides useful primitives: native argv capture, compilation under
   `target/`, configuration discovery, explicit runtime permissions, frozen/cache
   options, inherited process I/O and numeric child exit propagation. It builds
   all workspace members when selecting a workspace source file. A plugin runner
   needs deliberate provider/project config ownership and build selection; it
   cannot merely rename this function and assume isolated plugin behavior.
   [Runner](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/crates/lykn-cli/src/main.rs#L585),
   [workspace build](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/crates/lykn-cli/src/dist.rs#L600).
5. Existing `link`/effective-config handling is useful precedent for local
   development. It is not proof that registry runtime plugin overrides work;
   the command documentation explicitly retains a runtime-link limitation.
6. The inspected 0.7.x/0.8.x enums also have the same fixed command names.
   They do not establish a completed extension mechanism. Branches have drift:
   do not infer runtime parity or propagate 0.6 changes without integration authority.
7. Searches for `plugin`, `extensib`, `custom command`, `task runner`, and
   `external.subcommand` across current project plans and `backlog/` found no
   dedicated CLI extension project. Deeper selected searches returned unrelated
   bundler-plugin references. This is a scoped negative finding, not proof that
   the word never appears in historical artifacts.

Lykn's [philosophy](https://github.com/lykn-lang/lykn/blob/82f1b65b92529979afd6c624183912ca31453927/docs/philosophy.md)
already supplies the product rationale: normal work should remain behind the
Lykn CLI, with source-only authored trees and compiler-owned generated output.
An extensibility mechanism closes that gap for domains the core cannot anticipate.

## External models and what transfers

| Model | Relevant documented behavior | Lesson for Lykn |
|---|---|---|
| Rebar3 providers | Providers register task names, descriptions, options and dependencies; callbacks initialize and execute them. Namespaces group related tasks. | Borrow discoverability and optional command groups; avoid committing to shared compiler state before a concrete need. |
| Rebar3 plugin configuration | Project and global plugin scopes exist. `project_plugins` can replace built-ins. Plugin dependencies are documented as not locked by the ordinary lockfile. | Preserve explicit scope; reject core replacement and design reproducibility deliberately. |
| Cargo external tools | `cargo name` finds a `cargo-name` executable, forwards arguments, supports help, and offers a callback path to the owning Cargo binary. Cargo recommends its CLI over unstable library internals. | A process boundary permits independent tools without a Rust ABI promise. Resolve callbacks to the actual invoking Lykn binary. |
| Deno tasks | Named task strings execute in a portable shell, normally from the config directory; `INIT_CWD` retains the invocation directory. | A task bridge is possible, but shell strings alone do not define provider metadata, activation or API compatibility. Keep invocation cwd distinct from project/provider roots. |

Official sources, consulted 2026-12-08; these are live documentation snapshots,
not claims of a pinned Rebar3/Deno implementation test:

- [Rebar3 building plugins](https://rebar3.org/docs/tutorials/building_plugins/)
- [Rebar3 configuring plugins](https://rebar3.org/docs/configuration/plugins/)
- [Cargo external tools](https://doc.rust-lang.org/cargo/reference/external-tools.html#custom-subcommands)
- [Deno task reference](https://docs.deno.com/runtime/reference/cli/task/)

## Candidate architecture — recommendation, not decision

Use explicit, declarative command registration with child-process execution,
making Lykn-authored tooling a first-class provider type. Keep command discovery,
provider execution, packaging/installation and any compiler service API distinct.

| Candidate | Strength | Cost / limitation | Assessment |
|---|---|---|---|
| Promote Deno task strings | Existing config convention | Core-name collisions already exist; shell/quoting semantics; little reusable provider contract | Optional explicit adapter, not the whole plugin design |
| Discover `lykn-name` executables on PATH | Very open execution model | Ambient discovery, limited metadata, platform/install differences | Useful possible adapter; avoid accidental activation |
| Explicit manifest plus Lykn/executable process providers | Static help, predictable ownership, portable process contract | Requires manifest, source build and resolution design | Recommended architectural direction |
| In-process Rust libraries or shared embedded plugin state | Deep internal integration | ABI/runtime coupling, crash exposure and premature compiler API commitment | No demonstrated need in this investigation |

Allow both flat top-level names and optional groups. For example, one provider
could expose `lykn bitwig build`, `lykn bitwig deploy`, `lykn bitwig watch` and
`lykn bitwig doctor`; another could expose `lykn render-score`. These are
illustrative future commands, not existing functionality or promised Bitwig
capabilities. Under a plugin's own `bitwig` group, `build` is unambiguous.

A plugin should first be able to orchestrate public Lykn commands. A small,
versioned context may carry project root, invocation cwd, provider root,
selected provider identity and the actual Lykn executable. Do not expose Rust
compiler internals merely to implement command dispatch. Define any later
structured metadata/compiler API from observed plugin needs.

## Contracts that project design must settle

- **Core names:** derive reserved names and aliases from the actual parser,
  including generated `help` and any future core commands. Reject conflicting
  plugin registrations with an ownership diagnostic; never override core.
  Invalid core syntax must remain a core error, not trigger fallback execution.
- **Parser escape:** the locally resolved Clap builder 4.6.0 documents that
  `--` can make a built-in parse as external. Independent collision validation
  must cover this path too. Clap derive 4.6.1 supports an external
  `Vec<OsString>` variant, but that alone is not the extension mechanism.
- **Duplicates and upgrades:** reject ambiguous plugin names/aliases with both
  owners shown. Decide project/global/PATH participation explicitly; no hidden
  load-order winner. A newly added core name should disable the conflicting
  extension with an actionable diagnostic while retaining the core command.
- **Discovery and help:** static metadata should allow listing names, owners
  and help without evaluating provider code, downloading packages or compiling
  the workspace. Load only the selected provider for execution. Missing/broken
  plugin config should not make ordinary core help/build inaccessible.
- **Activation:** start with explicit registration; normal library imports and
  transitive dependencies must not silently become CLI commands. Decide how
  project and user-wide tooling opt in, rather than conflating their scopes.
- **Runtime and argv:** launch an argument vector, not a shell-concatenated
  string. Specify what the child receives, `--`/`--help` routing, byte/Unicode
  limits, I/O/TTY, exits, interrupts and cleanup. A JSON context must not silently
  normalize or replace native argv. Preserve unknown-command suggestions/errors.
- **Permissions:** preserve existing explicit grants/denials and grant no `-A`
  automatically. Separate requested access from user authorization. A child
  process is not itself a sandbox; executable providers have host privileges,
  and Deno runtime permissions do not constrain native compiler file access or
  macro evaluation. Do not advertise stronger isolation than is demonstrated.
- **Project/provider boundaries:** define config/import/lockfile ownership,
  workspace selection, invocation cwd, relative-path bases and output location.
  Avoid requiring a successful build of unrelated consumer packages merely to
  execute a selected development tool. New selective-build work is not assumed.
- **Sharing:** settle local development first, then reproducible dependency
  installation, pins/lock coverage, offline behavior and compatibility ranges.
  Existing `lykn add` or package kind support does not prove source-plugin
  installation is already solved. Keep room for independently authored tools.
- **Lifecycle integration:** hooks and provider dependency graphs are separate
  choices. A plugin command that invokes `lykn build` is enough for many early
  tools; automatic build hooks introduce ordering, recursion and failure policy.
  Defer commitment to those mechanisms until the desired behavior is concrete.

Clap evidence is from the actual resolved local crate sources, not the current
`latest` website: `clap_builder-4.6.0/src/builder/command.rs:3160–3245`,
and `clap_derive-4.6.1/src/derives/subcommand.rs:147–177,436–476` under Cargo's
registry cache. The repo lockfile pins Clap 4.6.1. Version-specific docs.rs
retrieval failed, so no claim of successful online inspection of those pages
is made. The resolved local package sources are the version-specific witness.

## Bitwig relationship

Bitwig's foundations project already proposes a later repeatable
compile/deploy/reload/diagnose loop, but does not deliver it yet. Treat it as
the first consumer and a design example, not a hard prerequisite for every
extension feature. Bitwig can begin with explicit `lykn run tools/...lykn`
entrypoints while this project is designed; its tooling can later register
those entrypoints. This avoids making the experiment wait for a full ecosystem.
Actual Bitwig host/lifecycle/bundling decisions remain owned by that repository.

The core-library project is related for future authoring facilities and selected
entrypoints, but this investigation establishes no whole-project dependency.
Do not require new standard libraries or imply their planned APIs exist.

## Verification performed

The PATH binary reports `lykn 0.5.2`, so it was not used as the current CLI witness.
From the clean 0.6.x worktree, `cargo run --locked --offline -p lykn-cli -- --help`
rebuilt the checked-out source successfully (exit 0, 7.46 seconds reported by
Cargo). The resulting help lists the thirteen declared commands plus `help`.

Using that freshly built `target/debug/lykn`:

| Invocation | Observed result |
|---|---|
| `bitwig --help` | Exit 2, `unrecognized subcommand 'bitwig'` |
| `test:unit` | Exit 2, `unrecognized subcommand 'test:unit'`, suggestion `test`; the task exists in the checkout's `project.json` |

Source inspection supports the registry/dispatch absence; these two executions
are representative observations, not an exhaustive parser test. No extension
prototype, process/permission tests, cross-platform witnesses or Bitwig host
tests were performed. No source behavior was changed, and the implementation
suite was not run for this documentation-only investigation. Evidence is
doer-attested; no independent review or project acceptance is claimed.

## Inputs for the planning conversation

Recommend the next discussion resolve: explicit-manifest discovery; whether
first delivery includes only local Lykn providers or executable adapters too;
project versus user scope; the minimum context/compatibility contract; and the
intended release/source branch. Release remains unassigned. Use the Bitwig
command group as a concrete design walkthrough and one unrelated command to
keep the API from becoming Bitwig-specific.

Candidate acceptance witnesses for eventual planning include: two independent
providers register without a core rebuild; flat and grouped commands work;
core/alias/escaped-name and duplicate collisions fail deterministically; help
does not execute providers; exact argv/I/O/exit/interrupt and scoped permissions
are preserved; provider roots work from nested directories; unrelated broken
workspace inputs do not block provider discovery; local edits and a locked
shared-provider installation work; and the Bitwig consumer can adopt the public
contract. These are planning inputs, not an approved arc/slice roadmap.

No arcs, slices, CC prompts, source branches, release assignments or independent
verification records have been opened by this investigation. Duncan approved
the project layout and requested the research, entrypoint and ledger be saved;
he directed that design precede opening arcs or slices. That setup approval
does not select the candidate architecture above.

## Pattern vocabulary — follow-up design discussion

Duncan asked whether dependency inversion names the underlying idea. Two
related concepts help separate the runtime and dependency questions:

- **Inversion of control:** the host selects and invokes extension behavior
  through agreed extension points. Fowler also calls this the Hollywood
  Principle. A provider need not control the outer CLI to participate.
  [Fowler's explanation](https://martinfowler.com/bliki/InversionOfControl.html).
- **Dependency inversion:** core policy depends on an owned abstraction rather
  than a concrete downstream implementation. Applied here, the core need not
  import or link a Bitwig implementation to invoke it through a public contract.
  [Martin's dependency-direction explanation](https://blog.cleancoder.com/uncle-bob/2016/01/04/ALittleArchitecture.html).

The overall shape can be described as a plugin architecture with explicit
extension points or a service-provider interface. A process protocol can be
that interface; neither a DI container nor dynamic Rust-library loading is
required. This is an application of those principles, not a claim that Cargo
or Rebar3 implements an object-level DI architecture.

A useful candidate is one registry/dispatch contract with different adapters:
an external executable supplied by a developer, or a Lykn source provider
compiled/launched by Lykn. Cargo-style naming/discovery and Rebar3-style
declarations/help/grouping are separable choices. A first-class Lykn authoring
experience can coexist with an open third-party execution protocol. Keep
registration, installation and invocation independently specified.

The guiding design test is whether someone outside Lykn can supply a new
provider using only a documented contract, without a provider-specific patch
or rebuild of Lykn. Bitwig should exercise that public boundary as an ordinary
consumer. Accepted details, including scope precedence and callback services,
remain to be worked through with Duncan.

## Record history

- **2026-12-08:** Initial investigation staged for layout review; CLI and
  external-model evidence captured before project setup.
- **2026-12-08:** Preserved the assessment in Duncan's approved Project 08
  research home, added the entrypoint/ledger, and appended the requested
  pattern vocabulary and its primary sources. Recommendations remain open.
