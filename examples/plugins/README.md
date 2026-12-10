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
registering the provider's pinned public CLI export. It prepares a verified
package cache and runs the command with explicit consumer-owned Deno grants.
The example does not contain a fabricated `lykn.plugins.lock.json`; that file
is generated only from actual published metadata after the registry witness is
authorized and completed. See its README for the availability condition and
commands.

## Local provider and consumer

The separate-project `lykn-project` adapter example follows below. It covers
local build and invocation behavior without a package registry.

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
