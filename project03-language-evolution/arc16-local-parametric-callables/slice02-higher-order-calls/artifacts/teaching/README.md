# Replaying the lessons

The private source example is `examples/surface/result-pipeline.lykn`.
The paired chapters are §10.8 and §14.4. Guide 06 shows the offline
case. [Extraction](extract.lykn) reads the actual files and produces
14 cases. [Boundary controls](edges.lykn) generate 28 more. Every
negative source edit must change its input. The regular expression in
the runner only checks the category. Inspect the raw diagnostic against
the companion admission. An error for unrelated syntax does not count.

Use the [C1 runner](../../../slice01-rank-one-definitions/artifacts/teaching/README.md)
with the promoted C1 author CLI. In fresh scratch compile `extract.lykn`
and `edges.lykn` from this directory instead of the previous extraction
and boundary tools. Run the former with Book and language roots in
that order in one directory. Run the latter in a separate directory
with write access there. Use the unchanged C1 entry, classic and verify
tools in each. The source `examples.json` is the manifest in both.

Use six build routes (check, checked, stripped, public, browser,
classic) and two dist routes (public, browser). The two populations
require 84 + 28 and 168 + 56 observations. Keep classic under Deno.
The normal command line for Chapter 10 and Chapter 14 uses
`test --docs` on each changed chapter with `--fence lisp`. For
guide 06 use the default fence. These are targeted chapters only.

The [coordinator packet](replay.tar.gz) retains all five candidates.
To compare the unchanged 42 sources, extract into empty scratch and compile
[compare.lykn](compare.lykn) with the C1 CLI to `compare.mjs`. Run
`deno run --no-config --allow-read=. compare.mjs gate3 gate4` there.
Repeat with `gate4 gate5` for the last pass. The comparison
requires identical ordering, exits, emitted output, runtime and success
status across all 336 observations. Only an already rejected program
may change its error text. Inspect those changes directly.
[diagnostics.lykn](diagnostics.lykn) prints the first native and Public
error for each rejected source in one observation file.
