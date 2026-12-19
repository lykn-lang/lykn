# Slice 13 on the refreshed release and Book

2026-12-19 · [Assignment](../cc-prompt-iteration06.md) · [CC execution](composition-execution.md) · [Independent replay](composition-review.md)

## What can be carried forward

The native optimization composes with the refreshed upstream changes. In
the default build the example keeps both owners. In the opted-in build,
esbuild removes the unused `Spare` owner and still runs the argument of a
discarded `Outcome.Accepted` call. An import that requests only `ready`
still runs both effects before the consumer prints its result.

This is a private verification checkpoint. The compiler and Book histories
were replayed in isolated clones. The original branches remain available.
Local refs retain the following heads in their respective repositories.

| Repository | Upstream | Original range | Local ref and verified commit |
| --- | --- | --- | --- |
| Lykn | `746202caef35ea18e27a3a20d7bff6b9fd4a3076` | `89b1ad72..c5528704` | `codex/s13-composed-746202ca` at `e9dc14d711111191fe2e5d20e28e1705fe602371` |
| Book | `33abd0697ae2aba797a30240b2accbb018ab1ee6` | `56ccd982..6f62fa6f` | `codex/s13-composed-33abd069` at `28589f257803bc565cb0347fcad43832b6a4e1ef` |

For each repository run `git range-diff OLD_BASE..OLD_HEAD UPSTREAM..COMPOSED`
and `git diff --check UPSTREAM..COMPOSED`. All six and four patches matched
respectively. Neither replay required conflict resolution. The verified
trees are `a65de156e38480951d8417bfbe82840cfe02541f` (language) and
`94ea4ad1b0feec6a77d7b280869100dfa9f635f0` (Book). No shared branch moved.

## Release checks run by the arbiter

- On the composed language tree, `make check` passed with Deno 2.9.6,
  including 1,818 JavaScript/Lykn tests (121 steps), 491 documentation
  tests, Rust tests, clippy, native isolation, provenance and the real
  cold embedded compiler test. The local plugin test used loopback.
  Both `packages/lang` and the embedded copy resolve to Git tree
  `a069dd294907d4473dfe4d5b4025c815db2622c0`.
- Run `make bundle-size-check` on the upstream and composed trees with
  official Deno 2.7.7 for Darwin arm64 (binary SHA-256
  `d0edffcb55e0298d2ff4c639d2c3b64475072634ed8bee2cbcbf8803e9f3a9d2`).
  Both reported 654,076 raw, 302,624 minified and 86,799 gzip bytes.
  Margin under 90 KiB is 5,361 bytes. The existing astring export-condition
  warnings remain. Use this pinned comparison for size, independently of
  the browser execution build.
- In a separate clean checkout, `lykn build` and `lykn dist` staged lang,
  browser, testing, htmx and consl. The htmx browser and runtime declarations
  matched their staged copies. `lykn build --browser` generated the actual
  IIFE. Compiling both Chapter 33 files with its exposed compile function
  and executing the resulting ESM in Deno preserved all three lines and
  added no initialization hints. This tests the distributed compiler API
  in a JS realm. DOM interaction and deployment are outside this check.

## Direct and installed consumers

Use the exact Chapter 16 §6 `outcome.lykn` and TypeScript consumer in a
fresh project. Run `lykn compile outcome.lykn -o outcome.js`, then
`deno check --no-config --cached-only consumer.ts` and
`deno run --no-config --cached-only consumer.ts`. The checked example
narrows the case and writes its numeric payload. It printed
`Accepted Rejected`. A second consumer compiled from Lykn and executed
as JS read the payload and zero case and printed `3 Rejected`.

Repeat in the Chapter 30 §4 outcomes workspace with the audit subpath.
Run `lykn build`, `lykn dist`, then compare the two JS and two declaration
files with their build counterparts using `cmp`. All four matched.
Install just the staged manifest and its four listed files in an isolated
`node_modules/@example/outcomes`. Check and run the exact installed Book
consumer with the same Deno flags plus `--node-modules-dir=manual`. It
printed `Accepted Recorded`. A compiled Lykn consumer reading both tags,
both payloads and the zero case printed `Accepted 3 Rejected Recorded saved`.
This uses the actual package export map, with no registry publication.

## Paired reading and execution

Run the following from the built language workspace beside the Book checkout.

```sh
lykn test --docs ../book/src/part3/chapter16/6-module-design.md \
  --docs ../book/src/part7/chapter33/4-three-phases.md --fence lisp
```

Seven of seven fences passed. Execute the Chapter 33 §4 producer and consumer
as separate modules too. The printed `lykn compile` and `lykn run` sequence
passed. Place the same sources in one package of a fresh workspace. Run
`lykn build` and `lykn build --with-stable-intrinsics`. Take the ordinary
consumer and the consumer under the new generation printed by the second
command separately. For each, bundle and run with the pinned tools in the
[review](composition-review.md).

```sh
esbuild "$entry" --bundle --format=esm --platform=neutral \
  --tree-shaking=true --metafile="$graph" --outfile="$bundle"
deno run --no-config "$bundle"
```

The direct and ordinary bundles retained `UniqueUnusedCase`. The opted-in
bundle removed it. All retained the application and printed, in order,
`module-effect`, `argument-effect`, `consumer-result`. The wider removal
matrix uses the [original workspaces](bundle-removal-fixtures/README.md)
and [shared shadow control](host-capture-fixtures/README.md).

In the Book checkout, `make test-build` passed 15 protocol tests. The
configured `mdbook build` produced HTML and EPUB with mdBook 0.5.4,
mdbook-epub 0.5.4 and mdbook-mermaid 0.17.1. `unzip -tq book/epub/Lykn.epub`
passed. Inspected the Chapter 16 link, Chapter 33 lesson and upstream macro
material in the rendered output. The preprocessor version warning remains.
Initial fence attempts lacked the Lykn project or its compiled modules.
Running from the built language workspace fixed both. An offline render
could not fetch the Creative Commons badge. The online render succeeded.

## Scope of the result

Arc04 can use the private native evidence for LC-06. Arc06 still owns
imported owner identity and cross-module typed evidence. The runtime
package examples alone cannot establish either. No Public optimizer or
full LC-07 acceptance follows. The default lesson is verified as written
at the pinned Book head. It must be revised before describing the private
opt-in as supported. The [top-level forward-alias decision](../../../../backlog/discoveries.md#d-2612-estz--esbuild-changes-the-top-level-forward-alias-tdz-error)
remains separate. Native ESM throws ReferenceError while both bundling
modes throw TypeError before evaluating any arguments. No workaround,
promotion, publication or deployment was attempted.
