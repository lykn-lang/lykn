# Package-backed command consumer

This ordinary consumer project registers the published
`@lykn/plugin-fixture@0.1.0` CLI from the paired
[`package-provider`](../package-provider/README.md) example. The provider's
`./cli` public export is selected as a command; its pure `.` library export is
not implicitly prepared or invoked.

The example pin is useful after that exact package version has been published
and is available to the consumer. Until the separately authorized registry
witness succeeds, the package is not assumed to exist. The tool lock is
generated from the actual registry metadata by `lykn plugin prepare`; this
example deliberately contains no fabricated lock. The ignored `target/` holds
generated, consumer-owned cache state. Commit the actual
`lykn.plugins.lock.json` produced from public metadata with the consumer
project; this example contains no placeholder lock.

After the exact package is available, run from this directory:

```sh
lykn plugin list
lykn plugin prepare fixture-tool
lykn fixture-tool Ada
lykn plugin prepare --frozen --offline fixture-tool
lykn build
```

Preparation validates and materializes the pinned package without building the
consumer workspace or running provider code. Frozen offline preparation uses
the existing tool lock and verified cache. `lykn build` is a separate operation
for the consumer's own package.

If preparation fails before atomic lock replacement, the previous tool lock
remains selected. If parent-directory sync fails after replacement, the command
returns a `COMMITTED` durability-unconfirmed error: the new lock and prepared
state are active, though their crash durability could not be confirmed. That
error does not mean the previous state was restored.

The provider receives only the grants in `runtimeArgs`: read access scoped to
this package's prepared cache under
`target/lykn/plugins/packages/lykn/plugin-fixture` and environment access for
`LYKN` and `LYKN_PLUGIN_CONTEXT`. The provider's explicit asset is read from
its verified package generation. The consumer's Deno config and `package.json`
do not grant permissions or alter the prepared package's import map. The provider CLI
preserves native arguments, current consumer working directory, inherited
stdin/stdout/stderr and numeric exit status.

To try the local source authoring and dry-run workflow first, use the provider
README. A local dry-run does not create the public package or produce this
consumer's real tool lock.
