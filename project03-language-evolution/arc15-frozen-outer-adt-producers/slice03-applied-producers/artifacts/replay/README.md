# Reproducing F1.3

Use the exact [compiler and Book pins](../gates.md). Build real products
with `make fresh-artifacts`, `bin/lykn dist` and
`bin/lykn build --browser`. Use cached Deno 2.9.6 for execution and
CI Deno 2.7.7 for `make bundle-size-check`.

## Matrix

Copy [matrix](matrix/) to fresh scratch. Set `BASELINE` and
`CANDIDATE` to absolute CLI paths, `CONF` to workspace or staged
`project.json` and `LABEL` to a fresh run label. Put Deno on PATH
and set `DENO_DIR` to a populated compiler dependency cache.

```sh
mkdir -p target
"$BASELINE" compile replay.lykn -o target/replay.js
"$BASELINE" compile compile-public.lykn -o target/compile-public.js
"$BASELINE" compile compare.lykn -o target/compare.js
deno run --cached-only --no-config --no-lock --allow-read --allow-write=target \
  --allow-run="$CANDIDATE,$(command -v deno)" target/replay.js \
  "$CANDIDATE" "$CONF" "$LABEL" candidate originals.json
deno run --cached-only --no-config --no-lock --allow-read --allow-write=target \
  --allow-run="$CANDIDATE,$(command -v deno)" target/replay.js \
  "$CANDIDATE" "$CONF" "$LABEL-extras" candidate extras.json
```

Run the same two cases with the F1.2 CLI, config and `baseline`
phase. Pass the baseline and candidate observation paths to
`target/compare.js` along with a scratch output JSON path. Limit
the comparison's Deno read/write permissions to `target`.
See the [independent protocol](matrix/protocol.md).

## Classic and Book

Compile [classic.lykn](classic.lykn) and
[compare-classic.lykn](compare-classic.lykn) using the pinned CLI.
Invoke the compiled comparison with absolute bundle and matrix run
paths, the compiled classic launcher and a scratch JSON destination.
Allow reads of the matrix, writes to scratch and execution of Deno.
Each case runs in a fresh process and checks exact stdout or error
against the packaged browser route.

For the in-app run, compile [browser-reading.lykn](browser-reading.lykn)
and serve it beside [the HTML](browser-reading.html),
`reading.lykn` and the real `lykn-browser.js`. The page compiles
and imports both versions of the Book source. Its console shows the results.

[extract-reading.lykn](extract-reading.lykn) extracts the exact source
from §10.8. Compile it and invoke it with the pinned chapter and a
scratch output path. Follow the chapter's two CLI recipes in a Lykn
project directory. The [Book receipt](receipts/book.txt) includes
checked and stripped v2 runs, the blocked direct field write, and
generic package rejection.

The [broader L2 driver](broader/) replays 71 default C3 inputs,
including the paired chapter. It takes an optional sixth argument
for the immutable CLI path. Use the archived L2 recipe for the other
arguments. The [F1.2 package receipt](receipts/monomorphic-package.txt)
runs that slice's existing harness on the final compiler. The
[compressed raw receipts](receipts/) preserve exact outputs,
fingerprints and comparisons.
