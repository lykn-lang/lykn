# Local Lykn plugin example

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

Run the provider's cooperative long-running mode with `lykn local-tool watch`.
On a foreground terminal Ctrl-C reaches both the Lykn host and provider. The
provider can print cleanup and exit; the host's final status follows the
operating system. If the selected provider terminates without a numeric exit
status, Lykn reports a command-specific error 1. This example adds no timeout
or process-tree supervisor and makes no promise to clean arbitrary descendants.
