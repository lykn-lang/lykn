# Real source and package replay

Use the private compiler checkout as `$SRC`, the paired Book checkout as
`$BOOK` and an absolute path to the real Deno executable as `$DENO`.
These are contributor checks. The Book itself uses the ordinary CLI.
Build compiler artifacts from the same checkout before replay.

```sh
cd "$SRC"
make fresh-artifacts
bin/lykn dist
bin/lykn build --browser
make bundle-size-check
```

Copy the four Lykn files here into an empty scratch directory. Use that
directory as the working directory. Compile the research programs with
the promoted L0 binary `$BASE/bin/lykn` so the candidate never has to
compile its own verifier. Use absolute paths throughout.

```sh
mkdir -p target
"$BASE/bin/lykn" compile compile-public.lykn -o target/compile-public.js
"$BASE/bin/lykn" compile lessons.lykn -o target/lessons.js
"$BASE/bin/lykn" compile inspect.lykn -o target/inspect.js
"$BASE/bin/lykn" compile bundle.lykn -o target/bundle.js
CONF="$SRC/project.json"
"$DENO" run --cached-only --config "$CONF" --allow-read=target,"$SRC/docs/guides","$BOOK/src" --allow-write=target --allow-run="$SRC/bin/lykn","$DENO" target/lessons.js "$SRC" "$BOOK" "$SRC" "$CONF"
"$DENO" run --cached-only --no-config --allow-read=target --allow-run="$DENO" target/inspect.js
"$DENO" run --cached-only --no-config --allow-read=target,"$SRC/dist" target/bundle.js "$SRC/dist/lykn-browser.js"
```

Repeat with `CONF="$SRC/target/lykn/dist/project.json"` in a fresh
scratch directory. Use the real package map to resolve the staged Public
and browser APIs. Preserve `target/lessons.json` separately for each run.

* [lessons.lykn](lessons.lykn) extracts both new Book lessons and guide
  examples by heading. It also tests malformed and unsafe source in isolation.
  For each file it runs native formatting twice, reads the result, checks
  original source and rechecks changed formatting. Native check and both
  native compile modes join [fresh Public and browser processes](compile-public.lykn).
  Execute each successful emission and compare the actual output.
* [inspect.lykn](inspect.lykn) checks the population, both arity errors,
  generic erasure and concrete declaration retention. Deno checks the
  remaining declaration files. Inspect the printed reasons as well as
  the exit code. A syntax rejection alone cannot establish lexical scope.
* [bundle.lykn](bundle.lykn) evaluates the unmodified built classic
  script in Deno, then compares its compiler API with the browser
  module. This exercises the packaged entry point, without claiming
  DOM loading or a particular web browser.

The release ablation uses the same paired guides and Book, but the
promoted compiler and its own configuration. Expect failures on the
new declaration examples. The independent census and route replay have
[their own controls](../preflight/preflight.md).
