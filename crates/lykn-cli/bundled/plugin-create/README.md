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
mkdir -p ./examples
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
Its v2 plugin metadata suggests one `NAME` command for the `./cli` export when
the name is at most 128 bytes. Longer valid names keep an empty command list
and remain available through the ordinary package-basename fallback.

The child keeps the `testing` and `testing/` imports pinned to
`jsr:@lykn/testing@0.5.2`. Its four starter checks cover Ada, World, Unicode
and an empty name. Build the child before testing its package import. The
testing macros emit Deno tests and an assert import, so a dependency failure
before test names appear is a loading failure. Review the child's real
`deno.lock` after resolution and commit it with the child. The compiler uses
its own configuration and frozen lock. A warm
`lykn test -- --cached-only --frozen` checks the runtime lock and cache;
it does not prove every macro acquisition or compilation step is offline.

## Register the provider from a separate consumer

The direct `lykn run` recipe above invokes the provider yourself. To see the
public `lykn-project` adapter, place a copy of this provider project at
`../plugin-create` beside a separate consumer directory. In the consumer's
`project.json`, register the provider's public `./cli` export:

```json
{
  "lykn": {
    "plugins": {
      "version": 1,
      "commands": [
        {
          "name": "scaffold-tool",
          "summary": "Create one ordinary source project",
          "provider": {
            "kind": "lykn-project",
            "project": "../plugin-create",
            "package": "@lykn/plugin-create",
            "entrypoint": "./cli",
            "runtimeArgs": [
              "--no-prompt",
              "--allow-read=../plugin-create/target/lykn/build/plugin-create/templates",
              "--allow-write=./children/ordinary-child"
            ]
          }
        }
      ]
    }
  }
}
```

From the consumer root, create the parent directory before the single
invocation:

```text
mkdir -p ./children
lykn --help
lykn plugin list
lykn scaffold-tool create ordinary-child --path ./children
```

Root help and `plugin list` read registration metadata only; neither builds the
provider or creates the child. Invoking `scaffold-tool` builds the selected
provider with the actual Lykn host, then runs its public CLI with the consumer's
explicit template-read and exact new-child write grants. Provider tail help is
an invocation and may build the provider. This registration is separate from
the core `lykn plugin create` facade, which uses the same source and template
bytes with its own fixed, exact temporary-runtime grants. A non-Git consumer
root works for this ordinary registration.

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
