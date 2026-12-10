# Staged generated plugin consumer

This directory is a separate consumer project for the source-only plugin
created by the canonical [`lykn plugin create` provider](../../../crates/lykn-cli/bundled/plugin-create/README.md).
The package name and JSR pin in `project.json` are placeholders. This example
does not claim ownership of that namespace or publish the package.

## Generate, build, test and stage one child

Copy this directory into a disposable workspace using the name
`create-consumer`. The commands assume it has room for a sibling generated
provider and a staged package. From the copied consumer root, create exactly
one child with the installed Lykn CLI:

```text
lykn plugin create test-plugin --path ..
cd ../test-plugin
lykn build
lykn test
lykn dist
cp -R target/lykn/dist ../create-consumer/staged-plugin
cd ../create-consumer
```

`lykn test` resolves the starter's real `@lykn/testing` graph and writes the
provider-owned `deno.lock`. Review and keep that actual lock with the generated
source. The normal `lykn dist` output is a workspace; preserve its root
`project.json` and package directory when moving it. It contains compiled
`.js`, the descriptor and declared greeting asset, not the original Lykn
sources. This relative, dependency-free child is the relocation case shown
here; it does not establish that every workspace is relocatable.

For this disposable staged-consumption verification only, remove the original
generated source project after copying `dist` and before linking. In normal
development, retain the source project and review/commit its real `deno.lock`.
The selected staged root remains present for link and invocation:

```text
rm -r ../test-plugin
lykn plugin link test-plugin ./staged-plugin \
  --runtime-arg=--allow-read=./staged-plugin/target/lykn/build/test-plugin/templates \
  --runtime-arg=--allow-env=LYKN,LYKN_PLUGIN_CONTEXT
lykn test-plugin test-command Ada
lykn test-plugin inspect "" "two words" λ --frozen=false
lykn plugin unlink test-plugin
```

The explicit read scope names only the staged provider's rebuilt greeting
asset directory under `target/lykn/build/test-plugin/templates`. The
repeatable `--runtime-arg` values replace the committed package registration's
runtime grants for the local selection. Relative grant paths are rooted at the
consumer project, even when the command is invoked from a nested directory.
Link records ignored local state; it
does not prepare, build or execute the provider. Invocation uses the staged
provider's own config and rebuilds there. The consumer's public package pin and
package lock remain unchanged. No generated `lykn.plugins.lock.json` is
included: run normal `lykn plugin prepare` only when the public JSR package is
actually available to this consumer.

`lykn plugin link` also works in an ordinary non-Git consumer root; in a
detected Git worktree, Lykn applies its normal tracked-state and ignore checks.
After `unlink`, the public package registration is selected again. This
placeholder package has not been prepared, so the command reports its
not-prepared diagnostic without an automatic fetch. The diagnostic is not
caused by disposable original-source removal, and there is no fallback to the
removed source project. No `lykn.plugins.lock.json` is invented.

Consumer-root `lykn --help` and `lykn plugin list` only read registration
metadata. `lykn test-plugin --help` invokes the selected provider and may build
it. For the ordinary
noncore `lykn-project` route that invokes the generator with consumer-owned
template-read and exact-child-write scopes, see the canonical provider README
linked above.
