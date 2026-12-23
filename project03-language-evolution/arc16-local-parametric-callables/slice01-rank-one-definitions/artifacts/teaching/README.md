# C1 teaching and scope verification

Read the compiler and Book pins from the slice's acceptance record.
Use Deno 2.9.6 for execution and the pinned Deno 2.7.7 build for the
classic bundle. Start in empty scratch with `root` set to the compiler
checkout, `book` to the Book checkout, `tools` to this directory and
`author` to the accepted Arc04 CLI. Generated JS is compiler output.

## Replay

```sh
cli="$root/bin/lykn"
mkdir -p examples edges
cd examples
"$author" compile "$tools/extract.lykn" -o extract.mjs
deno run --no-config --allow-read="$book/src,$root/docs/guides" --allow-write=. extract.mjs "$book" "$root"
"$author" compile "$tools/entry.lykn" -o entry.mjs
"$author" compile "$tools/classic.lykn" -o runner.mjs
"$author" compile "$tools/verify.lykn" -o verify.mjs
cat "$root/dist/lykn-browser.js" runner.mjs >classic.mjs
cp entry.mjs classic.mjs verify.mjs ../edges/
cd ../edges
"$author" compile "$tools/boundaries.lykn" -o boundaries.mjs
deno run --no-config --allow-write=. boundaries.mjs
```

Run these two commands in each of `examples` and `edges`.

```sh
deno run --no-config --allow-read=. --allow-write=. --allow-run="$cli,$(command -v deno)" verify.mjs "$cli" "$root/project.json" build check checked stripped public browser classic
deno run --no-config --allow-read=. --allow-write=. --allow-run="$cli,$(command -v deno)" verify.mjs "$cli" "$root/target/lykn/dist/project.json" dist public browser
```

Expect **12 sources** from [actual lessons](extract.lykn), including
the standalone bad definition, a numeric caller, the old double head,
a mistyped stored call and missing context. The [second population](boundaries.lykn)
has **23 sources**. Require 72 and 138 observations respectively
for build plus classic, then 24 and 46 on dist. Review the exact
diagnostic and location in the JSON for each negative. A loose category
match is only a first pass. Classic executes the compiler bundle in Deno,
with no DOM claim. Public has no exposed stripping switch. Non-strict
Public rejects the generic head and is a separate compatibility control.

## Historical attempts

The Arc04 baseline produced 51 misses against 72 **new** expectations.
Several rejections incidentally satisfied broad patterns. That is no
evidence of pre-existing support. The first Public draft lost primitive
evidence for a typed initializer. Native drafts revealed wrong stored
calls surviving a console effect and a result-only parameter whose
empty case failed at the definition. One concurrent preview build
caught a reference before its method was written. Later draft checks
use separate CLI builds.

The first scope probe mistakenly expected a legacy unknown named
annotation to fail. Its original compiler emits the ordinary nominal
guard. Replaced it with a runnable tagged-value control and a separate
unbound sibling generic parameter negative. The first local slot shadow
used an invalid nested binding list. The final fixture uses Lykn's
flat sequential `let`. Rejected malformed syntax cannot demonstrate
correct scope. The invalid sources and draft misses remain in the packet.
The final always-42 oracle recognises the native diagnostic naming
`A` and `always-42` and the Public rigid-body diagnostic. The old
numeric slot index was opaque to the reader.

## Book and guides

The first mdBook build could not resolve the existing Creative Commons
badge host from the sandbox. The network-enabled retry succeeded.
The EPUB renderer emitted headings without the HTML fragment identifiers.
The final links use chapter paths in both directions. The revised
render succeeded locally, both target pages and links were inspected
in HTML and EPUB, and ZIP integrity passed. The Book tool suite passed
15 tests. Read §7.1 and §10.2 together. The input chooses the two
identity instances, a function binding fixes one instance, and the
result supplies an empty Option's otherwise unknown type. The negative
programs explain what to change and remain executable via this replay.
