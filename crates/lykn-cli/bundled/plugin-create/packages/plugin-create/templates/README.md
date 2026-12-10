# __PLUGIN_NAME__

A source-only Lykn package with a pure greeting library and a small
asset-backed command. The package identity `@your-scope/__PLUGIN_NAME__` is a
placeholder for authoring; replace it with a scope you control before
publishing. This starter does not require publication.

## Build, test, and run

Use an installed Lykn CLI from this project directory:

```text
lykn build
lykn test
lykn run --allow-read=target/lykn/build/__PLUGIN_NAME__/templates target/lykn/build/__PLUGIN_NAME__/cli.js test-command Ada
lykn run --allow-env=LYKN,LYKN_PLUGIN_CONTEXT target/lykn/build/__PLUGIN_NAME__/cli.js inspect
lykn run target/lykn/build/__PLUGIN_NAME__/cli.js help
lykn dist
```

`test-command` reads the declared greeting asset and prints
`__PLUGIN_NAME__: Hello, Ada!`; without a name it greets `World`. The
asset read is scoped to the built package's `templates` directory. `inspect`
reads `LYKN` and `LYKN_PLUGIN_CONTEXT` only when you grant those environment
names. `help` needs neither grant. The library itself has no file, environment,
or terminal side effects. The starter test fetches its pinned `@lykn/testing`
dependency when `lykn test` runs; project creation itself does not fetch
dependencies.

The generated `deno.lock` is consumer-owned: after resolving dependencies,
review and commit the real lock. If you later add a registry plugin command,
resolve and commit its actual `lykn.plugins.lock.json` too. These lock files are
not ignored. `target/` is generated output, and `project.local.json` is a
machine-local override; both are ignored.

## Stage when useful

`lykn dist` stages compiled JavaScript exports, the greeting asset, and the
tooling descriptor. Review the descriptor and replace the placeholder package
identity before any publication you choose to make. The generated files are a
source starter, not a claim that you own a public namespace.
