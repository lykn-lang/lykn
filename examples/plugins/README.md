# Lykn plugin examples

## Create and consume the bundled reference

[`create-consumer/`](create-consumer/README.md) is a separate consumer
configuration for a generated `test-plugin`. It shows the public package
registration and the local staged override after the generated project has
been built, tested and staged, the complete `target/lykn/dist` workspace has
been moved, and the original source project has been removed. Its package
identity and JSR pin are placeholders: the local staged route needs no
publication, and unlinking intentionally returns to an unprepared public pin.
The README points to the one canonical generator inside the Lykn CLI crate.

## Publishable package provider

[`package-provider/`](package-provider/README.md) is a standalone author
project for a compiled JSR provider. It demonstrates a pure `.` export, a
separate `./cli` export, one named Lykn helper, and an explicitly declared
asset read relative to `import:meta:url`. Its `lykn.plugin` metadata selects
only `./cli`; `lykn dist` generates the static package descriptor. The
provider README contains the actual build, source-run, dist and JSR dry-run
commands. The dry-run is local preparation evidence, not registry publication.

## Package-backed command consumer

[`package-consumer/`](package-consumer/README.md) shows a separate workspace
that starts with the provider's exact root import and no active command. The
consumer uses `lykn plugin add jsr:@lykn/plugin-fixture@0.1.0` to select and
prepare the published CLI export, then invokes it with verified asset-file and
context-environment grants. The generated exact-file grant is consumer-relative
so copied manifests can be prepared and invoked under a different root. Its
committed `lykn.plugins.lock.json` records actual published metadata; a fresh
checkout still needs its own verified package and Deno cache. See the consumer
README for dry-run, offline, and local override commands.

## Local provider and consumer

### Generated local onboarding

For a new local provider, let the provider author create and build it, then let
the separate consumer add the explicit registration:

```sh
mkdir -p local-onboarding
lykn plugin create greeter --path local-onboarding
cd local-onboarding/greeter
lykn build
lykn test
lykn dist
cd ../..
lykn new greeter-consumer --path local-onboarding
cd local-onboarding/greeter-consumer
lykn plugin add ../greeter --dry-run
lykn plugin add ../greeter
lykn plugin list
lykn greeter test-command Ada
```

The generated starter carries v2 package metadata with one static `greeter`
command profile for its `./cli` export. The installer reads the declaration
and writes the selected command to the consumer's `project.json`. Use
`--command NAME` to select a profile when a provider offers more than one;
`--as NAME` changes the installed command name while preserving its declared
summary and requested scopes. Exports without a matching profile remain
available through the bare-export fallback. The installer never builds or runs
the provider. If it was not built, invocation explains that the author must
run `lykn build`; there is no implicit build. The generated registration uses
`buildPolicy: "existing"`, so an older/pre-onboarding host rejects that entry
as an unknown provider field while preserving unrelated valid entries. This is
distinct from the manual legacy adapter below, which omits the field and keeps
build-on-invocation behavior.

The installer grants only the two plugin context environment names and exact
declared built asset files by default. A v2 provider may also request narrow
consumer read, write, environment or network scopes. The consumer must
acknowledge each exact request with repeatable `--grant=CATEGORY=RESOURCE`;
the preview lists them separately from automatic context and asset grants.
`--runtime-arg=...` remains an advanced extra permission and does not satisfy
that declaration consent. Broad and wildcard grants are refused. If any manifest number is fractional, exponent-form, negative
zero, or outside signed/unsigned 64-bit range, add and dry-run refuse without
editing. This safe-editing limit also applies to unrelated settings; the manual
registration route remains available.

### Manual local provider and consumer

The separate-project `lykn-project` adapter example below remains useful when
you want to inspect or write the nested registration yourself. It covers local
build and invocation behavior without a package registry.

From this directory, build the CLI or use an installed `lykn` binary, then
start in the consumer project:

```sh
cd local-consumer
lykn plugin list
lykn local-tool --help
lykn local-tool "two words"
```

The provider lives beside the consumer in `local-provider/`. Its package entry
is authored in `.lykn`; `lykn-project` builds that provider with the actual
Lykn host and runs it with the provider's config while retaining the consumer
root as cwd. The consumer has an ordinary workspace package too, so
`lykn build` demonstrates consumer build behavior independently.

`runtimeArgs` in the consumer registration explicitly grants the host context
environment values used by the example. These flags control the runtime; they do
not constrain provider compilation. Reading a file is denied unless the consumer explicitly
adds a scoped `--allow-read=...` to `runtimeArgs`.

## Temporarily overriding the published package command

The package consumer can select the sibling source package for `fixture-tool`
without changing its JSR pin or committed tool lock. Run from
`package-consumer/`:

```sh
lykn plugin link fixture-tool ../package-provider \
  --runtime-arg=--allow-read=../package-provider/target/lykn/build/plugin-fixture/templates
lykn fixture-tool Ada
lykn plugin unlink fixture-tool
```

The runtime argument replaces the committed cache-read and environment grants
for the local source run and scopes access to the compiled provider asset. The
provider's pinned `@std/path` import remains governed by its own config and lock.
Omit the option on a later `link` to return to the committed registration policy; use
`unlink` to restore the public package command. Local state is ignored in the
consumer project, and a tracked state file or unverifiable Git context blocks
the operation.

Run the provider's cooperative long-running mode with `lykn local-tool watch`.
On a foreground terminal Ctrl-C reaches both the Lykn host and provider. The
provider can print cleanup and exit; the host's final status follows the
operating system. If the selected provider terminates without a numeric exit
status, Lykn reports a command-specific error 1. This example adds no timeout
or process-tree supervisor and makes no promise to clean arbitrary descendants.
