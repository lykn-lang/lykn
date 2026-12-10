# Bundled plugin-create reference

This directory is the ordinary Lykn provider used by the `lykn plugin create`
facade. It is also a small, inspectable reference for using the provider on
its own. The package is source-first: Lykn compiles its modules into the
ignored `target/` tree, while templates remain declared provider assets beside
the compiled CLI.

## Use the ordinary provider

From this project directory, build the package and create a source-only child
in an existing `examples/` directory:

```text
lykn build
lykn run --allow-read=target/lykn/build/plugin-create/templates --allow-write=./examples/test-plugin target/lykn/build/plugin-create/cli.js create test-plugin --path ./examples
```

The two grants have separate purposes: the CLI reads its module-relative
templates from the built package, and it writes only beneath the selected
new destination. The generator validates and renders the fixed
outputs before acquiring `examples/test-plugin`; it never overwrites an
existing path. If a later file operation fails, it reports and retains the
new partial directory. A failed initial directory acquisition leaves an
existing destination unchanged and creates no project.

The generated child contains Lykn source, its package/workspace metadata,
templates, tests, this starter's Apache-2.0 license text, and authorable
placeholders. It does not install Lykn, initialize Git, build the child, or
publish anything. The package identity `@your-scope/NAME` is a placeholder;
replace it with a namespace you control before any publication you choose.
No publication is required to use or study the source starter.

## Bundled facade permissions

`lykn plugin create NAME [--path DIR]` uses this same Lykn source and template
bytes, embedded by the native CLI. For that one operation, the facade compiles
the two modules into a fresh temporary runtime directory and gives Deno read
access to that directory, write access to the exact new destination, and
environment access only to `LYKN` and `LYKN_PLUGIN_CONTEXT`. It keeps those
resources alive through the foreground child wait. The facade does not grant
the ordinary provider's broader caller-selected paths, nor does it copy a CLI
binary into the generated project.

Literal commas in a Deno file-permission path need doubled commas. The facade
uses that documented encoding and exact path scopes. The installed Deno 2.9.6
in the original platform witness rejected a comma-containing scoped path at
startup with `Empty path is not allowed`; this is an observed runtime limit,
and the generator did not start for that case. The same permission-list parser applies to ordinary
caller-supplied read and write scopes. The upstream report is
[deno#37114](https://github.com/denoland/deno/issues/37114). Do not broaden
the grants to work around it; recheck this control after an upstream fix.
