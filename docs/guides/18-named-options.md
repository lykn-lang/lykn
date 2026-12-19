# Named options in macro libraries

An opt-in macro can parse its raw arguments with `@lykn/named-options`.
This helper has no effect on ordinary calls. It runs while the macro expands
and does not evaluate the caller's expressions.

The file probe in `test/fixtures/named-options/lib/file-probe/macros.lykn`
declares its schema with the following ordinary functions.

```text
(import "../named-options/mod.js" (required choice parse-options))
(func file-schema :returns :array :body
  #a((required "path") (required "data")
     (choice "format" #a("text" "bytes") "text")
     (choice "mode" #a("sync" "async") "async")
     (choice "if-exists" #a("replace" "error") "replace")))
(bind parsed (parse-options raw (file-schema) "file-shape"))
```

`required` declares a caller expression. `choice` declares a nonempty
set of distinct literal keyword spellings and a default from that set.
Names and choices are nonempty reader keyword spellings. Case and
underscores are preserved, so `foo_bar` and `foo-bar` remain distinct.
The names and choices belong to the macro author.
The palette probe uses different choices and the same parser.

`parse-options` returns an object with a `values` Map and an `order`
array. Required values are the original AST nodes, and choices are spelling
strings, including defaults. `order` contains only supplied names in caller
order. Use it when generating code that evaluates more than one expression.
Keep the original nodes in the generated expression so evaluation happens
at runtime. The parser rejects malformed schemas and pairs with an error
labelled by the supplied operation name. A bare keyword cannot serve as a
required expression because it could be the start of a shifted pair.

For example, the staged file probe accepts
`(file-shape :data payload :path destination :mode :sync)` and preserves
the data-before-path order. Its consumer imports the staged macro with
`(import-macros "./current/file-probe/mod.lykn" ((alias file-shape inspect-file)))`.
Neither the helper nor the companion is imported by the emitted program.
Diagnostic source positions depend on the compiler's macro callback
location support.

The opt-in test assembles a disposable source root with the actual helper
and two independent fixture companions, then uses the standalone producer
described in [project structure](10-project-structure.md). Build the ordinary
workspace first and supply the approved local tool paths and digests.
An opt-in workspace manifest selects the helper and the macro library
together. A filesystem macro library can select its own package alongside
the helper under the manifest's `workspace` key and declare
`"license": "Apache-2.0"`. The ordinary project workspace remains unchanged.

```sh
lykn build
lykn run --no-prompt --cached-only --allow-read --allow-write --allow-run \
  tools/named-options-test.lykn -- \
  "$COMPILER" "$COMPILER_SHA256" "$COMPILER_SOURCE" "$ESBUILD" "$ESBUILD_SHA256"
```

The test compiles and runs relocated consumers with both the native and
public compilers and checks rejected inputs. It stages local packages
only and does not publish them.
