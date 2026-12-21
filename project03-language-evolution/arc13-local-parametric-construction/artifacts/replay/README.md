# Replaying the local construction checks

Use absolute paths for the compiler checkout as `$SRC`, the paired
Book checkout as `$BOOK`, the verified L1 compiler root as `$L1`
and the real Deno binary as `$DENO`. Use the pinned compiler at
`$SRC/bin/lykn`. Create its build and distribution artifacts with
the ordinary repository recipes.

```sh
cd "$SRC"
make fresh-artifacts
bin/lykn dist
bin/lykn build --browser
make bundle-size-check
```

Copy the Lykn programs in this directory to an empty scratch
directory and run these commands there.

```sh
mkdir -p target
"$L1/bin/lykn" compile compile-public.lykn -o target/compile-public.js
"$L1/bin/lykn" compile replay.lykn -o target/replay.js
"$L1/bin/lykn" compile declarations.lykn -o target/declarations.js
"$L1/bin/lykn" compile classic.lykn -o target/classic.js
"$L1/bin/lykn" compile check-bundle.lykn -o target/check-bundle.js
CONF="$SRC/project.json"
"$DENO" run --cached-only --config "$CONF" --allow-read=target,"$BOOK/src" --allow-write=target --allow-run="$SRC/bin/lykn","$DENO" target/replay.js "$SRC" "$BOOK" "$CONF" C3
"$DENO" run --cached-only --no-config --allow-read=target --allow-run="$DENO" target/declarations.js
"$DENO" run --cached-only --no-config --allow-read=target --allow-run="$DENO" target/check-bundle.js "$SRC/dist/lykn-browser.js"
```

The checkpoint argument selects the population. `C3` includes
earlier rows and the exact positive and skipped source from Book
§10.8. Use `C1` or `C2` for narrower development checks. The
optional final argument `public-only` keeps just the Public and
browser routes. Each compilation and execution runs on the actual
toolchain. Each classic-script case starts a fresh Deno process.

Repeat the read and execution checks in a fresh scratch directory
with `CONF="$SRC/target/lykn/dist/project.json"`. Keep the original
workspace and staged `target/replay.json` files for comparison.
The final two files were identical. See the
[shared construction observations](construction-observations.json).
The [independent protocol](../preflight/verification-criteria.md)
separately exercises the full agreed 24-case matrix and additional
reachability and runtime identity controls.
