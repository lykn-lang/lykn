# Reproducing the L3 census completion

Use the pins in the [completed census](../../migration-census-close.md).
All authored drivers are Lykn. Compile the drivers with the pinned
native CLI in scratch. The replay used Deno 2.9.6 and actual staged
imports from the F1 package build.

## Bounded expansion census

Compile `collect-expansion.lykn`, `inspect-expansion.lykn`,
`run-expansion.lykn`, `summarize-expansion.lykn` and
`classify-expansion-rejections.lykn` into scratch `target/`.

Run `target/collect-expansion.js` with the actual staged config.
Its arguments are the compiler root, Book root, pinned HTMX worktree
root and Canopy archive root. Give it read access to those roots,
write access to scratch `target/` and permission to run actual Git.
It records the full source-scope and selected-input manifests.
The Canopy archive contains the three pinned files named by the
[initial scope](../../migration-census.md).

Run `target/run-expansion.js ABSOLUTE_STAGE_PROJECT_JSON CHILD_READ_FLAG`
from the same scratch directory. Give the parent read and write access
to `target/`, and permission to run actual Deno. Pass one read flag with
the scratch input directory, pinned source roots and actual stage to the
child. The child runs with `--no-prompt --cached-only --no-lock`
and read access to that list. It expands each selected source in a
fresh process with a four-second timeout.

Run the compiled summarizer and rejection classifier against
`target/expansion-receipts.json`. The former checks the receipt
denominator and emits the per-root counts. The latter assigns
a disposition to each rejection and retains the exact diagnostic.
The compressed JSON files preserve those results.

Compile `calibration.lykn` and run it with the absolute directory
of generated fixtures from the [initial replay](../README.md).
Run each calibration input through `target/inspect-expansion.js`
with the actual staged config and scoped read access.
The output demonstrates the calibrated roles for a real macro
invocation, an uninvoked template, shadowing, structural matching
and conditional patterns.

## Embedded sources and return-context controls

The [embedded review](embedded/review.md) describes the 378-file
screen and remaining dynamic-source limits. Its manifest is the
original `reader-cc/compiler-embedded-candidates.txt` beside the
[initial replay](../README.md). The raw screen preserves exact
line candidates. The review records actual source-literal
boundaries and real declaration and producer test results.

For the supplemental return-context replay, use
`return-context/fixtures.lykn` in place of the initial fixture
generator in a fresh copy of the [initial replay](../README.md).
It takes no argument. The same five-route driver executes the two
additional samples in both profiles. See the exact [summary](return-context/summary.txt).

The [independent review](independent-review.md) describes the
observations reperformed on the actual toolchain and separates
those from retained census evidence.
