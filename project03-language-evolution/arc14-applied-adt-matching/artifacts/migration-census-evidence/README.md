# Initial L3 census reproduction

Use the pins in the [census](../migration-census.md). All authored
drivers are Lykn. Compile the drivers to scratch with the promoted
`lykn compile`. This used Deno 2.9.6 and the real staged
`project.json` from the F1 package build.

## Focused replay

Compile `fixtures.lykn`, `replay.lykn`, `summarize.lykn`, and
`compile-public.lykn` into a scratch `target/` as ordinary JS files.
Run `target/fixtures.js` from the scratch directory, supplying the
F1.3 replay's exact `reading.lykn` Book fixture path. It writes
`target/fixtures/`. Give the helper read access to the Book fixture
and write access to scratch.

Run `target/replay.js ABSOLUTE_LYKN ABSOLUTE_STAGED_PROJECT_JSON`
with read/write access under `target/` and permission to invoke
the supplied native CLI and actual Deno. Add `ordinary-only` in a
fresh scratch copy to repeat the old L2 comparison with the published
`c11e41bf` binary and stage. Run `target/summarize.js` against
each resulting `target/replay/observations.json`. The ordinary
summaries compare line-for-line by witness and route. The compressed
JSON receipts preserve the original first and secondary streams.

## Tracked reader census

Under `reader/`, `census.lykn` starts from the previous L2
tracked-file extractor and counts AST head spellings in addition to
construction forms. Compile it and `summarize.lykn` in scratch.
Use the promoted workspace or staged config and give the driver read
access only to the pinned compiler and Book roots, write access to
`target/`, and permission to run actual `git ls-files`. Pass the
compiler root and Book root in that order. The summary driver takes
the output JSON path and these same root prefixes with trailing slashes.
The archived JSON preserves per-source offsets for the fences that matched
the same extractor used in L2.

Counts are parsed, unquoted source candidates. They do not represent
fully expanded or compiler-admitted match positions. The focused replay
separately observed the actual macro expansion and emitted runtime.
