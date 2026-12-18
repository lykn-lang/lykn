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
reads `LYKN_PLUGIN_CONTEXT` only when you grant that environment name. `help`
needs neither grant. The library itself has no file, environment,
or terminal side effects. The starter test fetches its pinned `@lykn/testing`
dependency when `lykn test` runs; project creation itself does not fetch
dependencies.

The starter deliberately pins `testing` and `testing/` to
`jsr:@lykn/testing@0.5.2` and its subpath prefix. The host and testing package
have independent versions. After building, `lykn test` runs four checks in
`test/mod_test.lykn`: greeting (Ada), default-name greeting (World), Unicode
greeting (雪), and empty-name greeting. A successful run reports four passed
and zero failed. If dependency loading fails before those names execute,
investigate dependency access and resolution first.

The testing macros compile into `Deno.test` calls and an import of
`jsr:@std/assert`. The consumer's `deno.lock` records resolved runtime
dependencies such as assert and internal; the testing pin can appear as a
workspace declaration. The test compiler's evaluator uses its own
configuration and frozen lock. Macro acquisition separately resolves and
caches source and may need registry access. After a successful run, try
`lykn test -- --cached-only --frozen` to replay the runtime against its
cached dependencies and lock. This does not establish that every compilation
or macro-acquisition step can run offline.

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
