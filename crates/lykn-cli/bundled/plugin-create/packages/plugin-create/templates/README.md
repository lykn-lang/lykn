# __PLUGIN_NAME__

A source-only Lykn tooling package with a pure greeting library and a small
asset-backed command. The public package identity is an authoring placeholder:
replace `@your-scope/__PLUGIN_NAME__` with a scope you own before publishing.

## Use the source project

Install Lykn separately, then run the ordinary wrappers:

```text
lykn build
lykn test
lykn run target/lykn/build/__PLUGIN_NAME__/cli.js test-command Ada
lykn run target/lykn/build/__PLUGIN_NAME__/cli.js inspect
lykn dist
```

The source CLI reads `templates/greeting.txt` relative to its module. Grant that
asset read explicitly, and grant `LYKN` and `LYKN_PLUGIN_CONTEXT` only when
running `inspect`:

```text
lykn run --allow-read=target/lykn/build/__PLUGIN_NAME__/templates --allow-env=LYKN,LYKN_PLUGIN_CONTEXT target/lykn/build/__PLUGIN_NAME__/cli.js inspect
```

Running `test-command` prints `__PLUGIN_NAME__: Hello, Ada!`; an omitted name
uses `World`. The library itself has no filesystem, environment, or terminal
side effects. The generated DSL tests acquire their pinned `@lykn/testing`
dependency through the normal test workflow; project creation does not fetch
packages.

## Use this as an ordinary local provider

After building, the provider CLI can be used directly to create another source
project. Grant read access to its bundled templates and write access only to the
chosen existing parent:

```text
lykn run --allow-read=target/lykn/build/__PLUGIN_NAME__/templates --allow-write=./children target/lykn/build/__PLUGIN_NAME__/cli.js create another-tool --path ./children
```

Creation renders and validates the complete fixed file set before it creates
the destination directory. Existing destinations are left intact. If a later
file operation fails after the destination directory was created, the command
reports that partial files remain; it does not delete the new directory.

## Publishable output

`lykn dist` stages the public `.` and `./cli` exports as JavaScript, retains the
greeting asset, and writes the tooling descriptor. The source project remains
the authoring input; the staged package contains compiled exports. A bundled
`lykn plugin create` invocation only creates source files and does not publish
or build a package. Review the generated descriptor and placeholder scope before
publishing any package.
