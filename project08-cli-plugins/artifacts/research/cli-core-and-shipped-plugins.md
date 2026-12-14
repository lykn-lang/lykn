# A small language core and a plugin-based toolchain

2026-12-14. CDC design assessment for Duncan's explicit scope expansion during
book review. **Proposed architecture and roadmap, not an accepted implementation
contract.** Duncan subsequently allowed a compiler-bound subset to remain in the
binary without conversion. That qualification supersedes the earlier literal
“every command” target; the exact subset is still to be agreed.

This record serves the decision about command boundaries, provider mechanics,
migration order and the next implementation arc. The agreed work here is source
inspection, design and planning for that refactor; it stops at a reviewable
proposal. No prototype, benchmark, new dependency, source/book edit, remote
publication or implementation assignment is part of this assessment.

## Evidence baseline

- Language: `release/0.6.x`, `.worktrees/0.6.x`, clean local and fetched GitHub
  `1435a8065dedfec3105a372af7f638969e54e775`.
- Planning before this amendment: `01758e0fbea23112c55a125e7462172baf148d0d`.
  Preserve the two existing untracked S04 prestate records.
- Book: `main`, `/Users/oubiwann/lab/cnbb/lykn`, clean
  `c76ab7102edd63fbdada648d5b9f1687f030c7dd`.
- Source inspection and thought experiments below are attested design evidence.
  Prior accepted tests/CI remain evidence for their original revisions. No new
  runtime, performance or platform result is claimed here.

Primary pinned source:
[command declarations and dispatcher](https://github.com/lykn-lang/lykn/blob/1435a8065dedfec3105a372af7f638969e54e775/crates/lykn-cli/src/main.rs),
[discovery and launch](https://github.com/lykn-lang/lykn/blob/1435a8065dedfec3105a372af7f638969e54e775/crates/lykn-cli/src/plugins.rs),
[installer](https://github.com/lykn-lang/lykn/blob/1435a8065dedfec3105a372af7f638969e54e775/crates/lykn-cli/src/plugins/onboarding.rs),
[bundled generator](https://github.com/lykn-lang/lykn/blob/1435a8065dedfec3105a372af7f638969e54e775/crates/lykn-cli/src/plugins/scaffold.rs),
[workspace engine](https://github.com/lykn-lang/lykn/blob/1435a8065dedfec3105a372af7f638969e54e775/crates/lykn-cli/src/dist.rs),
and the branch's `skills/lykn/SKILL.md`, `docs/guides/15-lykn-cli.md` and
`docs/philosophy.md`. Book inputs include Chapter30's CLI/workflow/project
sections and Chapter36's mdify project, CLI and final workflow sections.

## What exists, and what the new request changes

`main.rs` is 2,538 lines at this pin. Its Clap enum declares fourteen top-level
commands and six `plugin` subcommands; Clap also supplies help commands. A large
match dispatches built-ins, while an external-command arm uses the separate
plugin catalogue. Root help appends that catalogue after native help. Native
commands consequently retain declaration ordering while registered names are
already sorted in a `BTreeMap`.

Existing provider implementations are executable, local Lykn project, and
prepared package. Their process protocol preserves native argv, consumer-root
cwd, original invocation cwd, the actual host executable, numeric exits and
explicit runtime grants. Discovery reads metadata without executing providers.
The bundled `plugin create` already exercises this launcher, but has a dedicated
Rust adapter that prepares its embedded Lykn sources and assets.

Two constraints matter especially:

1. Local auto-build launches the actual executable with `build`. Removing or
   project-dependently loading that command would break preparation. In contrast,
   core `run` calls `dist::build_project` directly for workspace sources. The
   reusable engine and its public command entrypoint are different layers.
2. Both installer and launcher reject provider-root == consumer-root. Chapter36
   cannot acquire `lykn mdify` in its own project simply by replacing prose or
   running today's `lykn plugin add .`.

The requested result is an intentionally small compiler/language core, ordinary
tool commands supplied by shipped plugins, alphabetical command discovery, an
ergonomic mdify command, and rewritten book coverage. Existing v1 invocation,
v1/v2 provider metadata and exact JSR workflows are compatibility inputs.

## Recommended command boundary — awaiting Duncan's decision

| Command | Proposed owner | Why / migration input |
|---|---|---|
| `add` | Shipped plugin, Arc09 | Public dependency workflow over existing add/config engine; coordinate maintenance dependency lifecycle |
| `build` | Shipped plugin, Arc09 | Workspace orchestration over reusable native engine; available before project-plugin loading |
| `check` | Retained core | Compiler semantic validation, including native strict checking |
| `compile` | Retained core | Direct compiler entrypoint, compiler-owned flags and cross-compiler harness |
| `dist` | Shipped plugin, Arc09 | Staging/exports/assets orchestration; preserve current source ownership and live-output rules |
| `fmt` | Shipped native plugin, Arc07 | First small conversion; reader/formatter remain native libraries, with no new Deno dependency |
| `help` | Host facility | Shared catalogue rendering/routing, alongside `--help`/`--version`; not a compiler implementation plugin |
| `link` | Shipped plugin, Arc09 | Ordinary dependency overlay; preserve distinction from `plugin link` |
| `lint` | Shipped plugin, Arc08 | Lykn-source tool; retain native analysis engine and output contract |
| `new` | Shipped plugin, Arc08 | Scaffolding plus installed binary/assets; preserve ordinary fresh-project runway |
| `plugin` | Shipped management plugin, Arc10 | Six existing operations below one owned namespace; supplied before optional/project plugins |
| `publish` | Shipped plugin, Arc09 | Staging and registry orchestration; preserve dirty-tree checks and explicit destinations |
| `run` | Retained core | Language execution, argv/permission boundary and workspace/standalone source routing |
| `test` | Shipped plugin, Arc08 | Native compilation/JS bridge, Lykn/Deno tests and docs gates; preserve all supported modes |
| `unlink` | Shipped plugin, Arc09 | Restore ordinary dependency pins without changing plugin override semantics |

This table is also the baseline lexical help order. Registered commands such as
`mdify` join that same sorted list. Shipped `plugin` children are ordered
`add`, `create`, `help`, `link`, `list`, `prepare`, `unlink`, with generated help
handled explicitly. Core aliases and any future retained core command must enter
the same ownership inventory. A future REPL is not being implemented by this work.

`fmt` is a reasonable alternative core member because it uses the reader. The
recommendation is to migrate its CLI adapter while retaining that reader and
formatter library, demonstrating that native speed does not require a core CLI
exception. If Duncan chooses otherwise, Arc07 must select another first shipped
plugin and amend the inventory before implementation.

## Architecture recommendation

Use a small command host: registration, ownership, selection, static metadata,
help and execution lifecycle surround the language core. This is a microkernel
or plugin-oriented architecture, applying inversion of control at the command
boundary. It does not require dynamic libraries or a compiler rewrite.

### Separate origin from execution

“Shipped” describes where a provider comes from. “Native”, “executable”,
“Lykn project” and “package” describe how it runs. Keep these independent:
a bundled Lykn generator and a bundled native formatter are both shipped
plugins; a separately installed Rust executable uses the process adapter.

Recommended first mechanism: statically linked native command providers using
the shared registration/context/outcome contract, alongside existing process
adapters. Native implementations remain Rust. They must actually register with
and execute through the plugin host, rather than remaining a hidden parallel
`Commands` switch with a new name. This adds a trusted, compiled-in adapter; it
does **not** give third-party metadata permission to load arbitrary native code.
External Rust tools continue to use the existing executable protocol.

An alternative is to route every shipped plugin through a child process,
possibly a private provider-runner mode of the same binary. That aligns the
process boundary more literally but introduces startup, re-entry, signal and
context handling. Separate shipped executables also require changing binary-copy
and installation behavior. Neither option is needed merely to reuse Rust code.
Confirm the native-provider versus process-only choice before Arc07 authoring;
do not claim their performance is measured or their trust properties identical.

### One catalogue; command-local parsers

One authoritative catalogue combines retained-core entries, shipped providers
and admitted project registrations. Each entry supplies ownership, name/aliases,
summary and execution binding. Use it for help, collision checks and dispatch.
Shipped names remain protected under the original non-conflict requirement;
“becomes a plugin” does not authorize overriding them from project metadata.

Keep Clap and command-local typed arguments. Native plugins supply their parser
definition and handler together. Existing process providers retain their opaque
argv tails; do not force their internal grammar into a new host-owned JSON DSL.
Root help remains metadata-only: no build, import, network access or provider
execution. Detailed external `NAME --help` remains provider-owned. Resolve the
new `help NAME` behavior explicitly; it must not silently consume provider flags.
Sort actual displayed names and nested shipped command lists, including help,
rather than relying on enum/file/registration order.

### Keep engines below the CLI

Retain compiler, formatter, workspace build/stage, registry and configuration
operations as ordinary reusable Rust code. A build plugin calls the workspace
engine; core run can call the same engine without invoking the build command.
Compile/check retain direct compiler access. Source-provider preparation can
select the always-available shipped build provider, with no project-provider
resolution recursion. It must not obtain bootstrap services by trusting a
project's conflicting `build` registration.

Native handlers should return typed outcomes/errors. Extract the existing
`process::exit`-heavy command helpers carefully so only executable boundaries
finish the process; preserve observed exit codes, diagnostics, stream routing
and cleanup until a separately agreed UX change says otherwise. Do not replace
all existing helpers merely to create an abstract SDK.

The shared context must retain both caller cwd and project root. Today's native
commands resolve caller-relative operands, while existing external providers run
at the consumer root. A common host must preserve those policies explicitly,
without changing global cwd/environment or quietly rebasing native filenames.
Metadata/parser factories used for root help must be free of provider execution
and preparation effects, even when the provider is bundled and native.

### Suggested source organization

Within the existing `lykn-cli` crate, start with:

```text
src/main.rs                    thin executable entrypoint
src/command_host/              catalogue, ownership, context, help, outcomes
src/core_commands/             check, compile, run adapters
src/shipped_plugins/           one command module/directory per shipped plugin
src/plugins/                   existing local/package/install/process adapters
```

Existing library modules (`config`, `dist`, reader/formatter, add) and compiler
services remain below those adapters. Avoid a Cargo crate per command initially:
module boundaries can enforce separation without eleven new package/version
relationships. Extract crates only for a demonstrated dependency or reuse need.
Names here are proposed source destinations; no directories have been created.
No unsafe Rust ABI, Wasm engine, runtime plugin scanner or new dependency is
needed for the recommended first increment.

## Thought experiments that the implementation must satisfy

1. **A fresh installed binary, no project:** help/version and compiler operations
   still work. Shipped plugin metadata is immediately available. `fmt` retains
   its native behavior; `new` can create the first project. No registry download
   or Deno startup is added just to discover commands or run native formatting.
2. **A malformed project plugin namespace:** core and shipped commands remain
   discoverable and usable to the extent their own inputs are valid. Invalid
   registrations produce attributed diagnostics; they cannot suppress `build`,
   `plugin` or core help. A malformed whole project file still affects commands
   which actually require it. Duplicate project names disable all claimants.
3. **An independent local source plugin:** discovery is static; invocation
   prepares its provider using the protected shipped build operation, then
   executes with the existing argv/context/grants contract. A broken consumer
   build continues not to block this independent tool. Do not widen its grants.
4. **An exact JSR tool:** the existing local/registry add, verified files/assets,
   locks, offline/frozen preparation and reversible local override all retain
   their public behavior. A normal library dependency never activates a command.
5. **A project's own mdify command:** generated provider data plus a public
   setup operation registers the project's entrypoint without nested JSON edits.
   A candidate is `lykn plugin add .`, but this is explicitly **not supported
   today**. Agree whether setup defaults to existing outputs or builds on invoke;
   an opted-in application build must not generalize away the separate-provider
   isolation rule or create a build/discovery loop. Execute the actual workflow
   from the project root and a nested caller directory, specifying relative-path
   behavior rather than silently changing the v1 consumer-root cwd contract.
6. **mdify input and output:** after the reviewed setup/grants,
   `lykn mdify input.md` prints HTML and
   `lykn mdify input.md -o output.html` writes the chosen file. Preserve argv and
   `-o` as application arguments. Generate registration from provider data;
   reader/writer access needs explicit scoped consent, not implicit `-A` or an
   unrestricted filesystem grant. Missing permissions and out-of-scope paths
   must fail clearly. Resolve convenient project-scoped grants versus exact
   file grants before documenting a supposedly effortless setup.
7. **Copying `lykn` into a generated project:** all promised shipped providers
   and embedded assets still accompany the copied executable. Tests run outside
   the source checkout to expose accidental adjacent-file dependencies.
8. **A plugin has children:** `plugin add/create/list/prepare/link/unlink` retain
   one owning namespace with modular child handlers. Third parties retain their
   own subcommand tails; this does not permit cross-provider namespace merging.
9. **Both compiler implementations:** the CLI host remains Rust. Providers
   authored in Lykn retain applicable native/JS compilation and packaged runtime
   witnesses. CLI modularization does not invent a separate JS lifecycle host,
   remove JS/browser compiler support, or authorize grammar/codegen changes.

## Proposed delivery order

| Arc | Useful result | Dependencies / boundaries |
|---|---|---|
| 07 command catalogue and first shipped plugin | One real `fmt` plugin through the common host; alphabetic merged help, protected ownership and ordinary core commands retained | Agree the core inventory and native adapter contract first; a temporary legacy adapter must be named and removed by final composition |
| 08 developer workflow plugins | `test`, `lint`, `new` run through that host with their existing modes and installed-project behavior | Arc07 contract; existing compiler/formatter/test engines stay reusable; no mandatory new runtime for native tools |
| 09 workspace and dependency plugins | `build`, `dist`, `add`, `link`, `unlink`, `publish` are shipped providers with stable public workflows | Arc07; coordinate maintenance dependency/staging owners; exact preparation, install assets and failure isolation included |
| 10 plugin-management plugins | The six `plugin` operations use the same host and shipped provider lifecycle | Arc09 build/preparation result and existing registry/scaffolder inputs; no privileged shadow dispatcher |
| 11 project-owned commands | Ordinary single-project mdify authoring/setup/invocation works with generated registration and scoped grants | Arc10 plus explicit own-project admission/build/cwd decision; retain independent provider behavior |
| 12 book rewrite and conversion composition | Tooling narrative and Chapter36 teach the final interface; complete command inventory/platform/package proof makes renewed UAT useful | All migrated commands, actual mdify workflow; coordinate book edition owner, then resume Arc06 only with Duncan |

Keep the public spellings, flags and behavior through migration unless an
explicitly accepted change is attributed to an intake item. Every increment
includes its tests and source guidance; book examples affected by an increment
must remain honest before Arc12's complete rewrite. Plan the next arc/slice
deeply after agreeing this design, not six speculative implementation packets now.

## Acceptance and decisions before execution

The next design conversation should settle (1) the retained core list, notably
fmt, (2) compiled-in native providers versus a compulsory process boundary,
and (3) project-owned command setup/build/cwd and permission UX. These choices
are proposals, not delegated product decisions for an implementer.

Migration proof must cover all fourteen explicit command roots and the host's
generated help, all six plugin children, existing flags/deprecated aliases and
ordinary negative controls. Verify static alphabetic help with sentinel providers
that would record execution, core/shipped collisions including parser escape
paths, child argv/stdin/stream/exit/signal behavior, no-project and malformed
metadata cases, bootstrap without an optional project provider, copied-binary
installation and actual public/local/JSR workflows. Use applicable existing
focused tests, then normal `make check`, supported macOS/Linux execution,
publishing dry-run/package gates and independent composition at the final pin.
No reduced parallelism, weakened assertions or obsolete CI claims.

Book delivery covers Chapter30 in full plus Chapter36 setup/CLI/conclusion,
relevant Chapter31 deployment wording, navigation and cross-references. It must
show `lykn mdify` as an ordinary user-authored command with its actual setup,
not merely change two invocation lines. Keep docs general; no Bitwig examples.
Execute examples, whole-book fences, the existing Rust preprocessor tests and
normal HTML/EPUB builds, and inspect the rendered chapter. No Python execution.

Arc06's existing forty technical rows remain accepted for the original scope;
they are not proof of this new architecture. Rolling UAT and human acceptance
are held, with explicit fresh applicability/composition checks before resumption.
Arc04's separate adoption remains planned; no current REPL, registry publication,
global discovery, native dynamic loading, new lock DSL or command-hook DAG is
silently added.

## Relevant precedents

[oclif's plugin model](https://oclif.io/docs/plugins/) explicitly supports
modularizing a CLI into plugins, including help and plugin-management plugins.
That supports the separation of CLI hosting from shipped command providers;
its Node packaging and hooks are not Lykn implementation recommendations.
[Clap's display-order API](https://docs.rs/clap/latest/clap/struct.Command.html#method.display_order)
supports sorting subcommands independently of registration order, including
using equal display orders; retain typed parsing rather than replacing Clap.
The existing [research](initial-assessment.md) and
[Rust mechanism assessment](rust-mechanisms.md) retain Cargo/Rebar3/GitHub CLI
comparisons and the rationale for explicit process providers. Their dates and
proposed-versus-delivered distinctions still apply.

## Planning checks

Self-checked the source/book pins and cited tracked paths, local cross-links,
command ownership table and ledger populations. The expanded project ledger has
33 rows:8 done/25 open; the new maintenance arc has5 open. `git diff --check`
passes. Source and book remain clean; no source build, test, rendering run,
independent design acceptance or new implementation verdict is claimed.
