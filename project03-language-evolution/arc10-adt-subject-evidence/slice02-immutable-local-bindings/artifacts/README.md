# Reproduce the local binding checks

Use the [repaired pair](../../slice01a-statement-let-dispatch/closing-report.md).
Set A to this artifact directory, S to a clean built language workspace,
T to an empty scratch directory, L to the native compiler under test and D
to Deno 2.9.6. Use absolute paths. Keep each receipt directory fresh.

## Same input across compiler routes

The [probe](tooling/route-probe.lykn) checks actual compilation and selected
values, including the misleading case where the chosen arm succeeds and a
sibling is absent. Phase 1 is the repaired baseline, 2 through 5 use native
coverage, and 6 requires it on both JS entry points too.

```sh
cd "$S"
"$L" build
"$L" dist
"$L" compile "$A/tooling/route-probe.lykn" -o "$T/routes.js"
"$D" run --config "$S/project.json" --cached-only --allow-run="$L,$D" --allow-write="$T" "$T/routes.js" "$L" "$D" "$T/built" 1
"$D" run --config "$S/target/lykn/dist/project.json" --cached-only --allow-run="$L,$D" --allow-write="$T" "$T/routes.js" "$L" "$D" "$T/staged" 1
cmp "$T/built/routes.tsv" "$T/staged/routes.tsv"
```

At 4c39dd12 the [90 observations](routes-before.tsv) match byte for byte
across the two configurations. The browser entry here runs in Deno.
The actual browser control below checks separately packaged code.

## Build, clean staging and a separate consumer

[Two versions of describe](package/) differ by a single Fault arm.
Use the real runtime package layout, a separate consumer with an import
map pointing at the staged module and the normal Lykn commands.

```sh
"$L" compile "$A/package/package-gate.lykn" -o "$T/package-gate.js"
"$D" run --no-config --allow-read="$A/package" --allow-write="$T" --allow-run="$L" "$T/package-gate.js" "$A/package" "$L" "$T/packages" before "$A/package/partial.lykn" "$A/package/complete.lykn" Fault
```

The [baseline](package/before.tsv) accepts both builds, stages the incomplete
module even in an empty workspace and prints value 23 for both consumers.
Use phase `after` and a fresh directory to require rejection in both
negative workspaces and successful execution of the complete consumer.
The first draft used a relative import from the run output, then tried
a distribution path in the producer's root map. Those setup errors led
to the separate consumer. The final driver uses no stale build artifacts.

## Real browser

```sh
cd "$S"
"$L" build --browser
make bundle-size-check
mkdir -p "$T/web"
cp dist/lykn-browser.js "$A/browser/index.html" "$T/web/"
"$L" compile "$A/browser/browser-check.lykn" -o "$T/web/browser-check.js"
"$L" compile "$A/browser/serve.lykn" -o "$T/serve.js"
cd "$T/web"
"$D" run --no-config --allow-read=. --allow-net=127.0.0.1:18342 ../serve.js
```

Open the loopback root on port 18342 in the in-app browser. Check the
selected answer written by the compiled program. The return of the
statement itself was undefined and was an insufficient observation.
At 4c39dd12 the page reported “Complete family accepted and selected ok”
and “Omitted Fault accepted and selected 23”. The minified bundle had
SHA-256 c1e25725af004452bac37452d46bcf26f41a529c9f810678b339f8fbed750f8b.
The repository's real size check with esbuild 0.27.4 measured 86,799
bytes compressed against a 92,160-byte cap. Recheck in S06.

## Census

Use the [S01a comparison](../../slice01a-statement-let-dispatch/artifacts/README.md)
on the frozen paired inputs, first on an unchanged compiler and then on
the proposed implementation. For paired lesson edits re-extract and
compile using the real CLI. The [paired delta driver](tooling/paired-delta.lykn)
takes the two target directories, language root and Book root. Each target
contains the extraction report and compiled example results. It reports
added and removed inputs within each file, preserving duplicates and
checking exit decisions even when earlier inserted fences shift numbers.
It reproduced the known single Delivery addition and the unchanged 976
inputs on the repeat. Inspect every addition and deletion separately.

## Expansion and native-only lessons

Use the compiler and paired Book at this slice's commits, with B set to
the Book root. Run the following in a fresh scratch directory T. The
[reader baseline](reader/baseline-receipt.md) preserves the original
workspace log. The retained driver uses the project import map so it
does not require the contributor's original worktree layout.

```sh
cd "$A"
"$L" compile check-expansion.lykn -o "$T/expand.js"
"$D" run --no-config --allow-run="$L,$D" --allow-write="$T" "$T/expand.js" "$L" "$D" "$T/macro" 2
"$L" compile book-negative.lykn -o "$T/diagnostic.js"
"$D" run --no-config --allow-run="$L" --allow-read="$B,reader" --allow-write="$T" "$T/diagnostic.js" "$L" "$T/lessons" "$B"
"$L" compile reader/public-driver.lykn -o "$T/reader.js"
"$D" run --config "$S/project.json" --cached-only --allow-read=reader --allow-write="$T" "$T/reader.js" reader/fixtures/alias-missing-collected.lykn "$T/partial.js"
"$D" run --config "$S/project.json" --cached-only "$T/partial.js"
```

The last command should reach the unmatched-pattern throw in S02.
Use phase 1 on the repaired compiler for the expansion baseline. In
phase 2 the same macro expands in two scopes, producing exactly one
missing-Fault error. A shadowed receiver alone must still reach its
catch block at runtime. The two same-spelled parameter controls require
the check to survive in the unrelated scope. The reader gate extracts
the exact native-only specimens from the paired Book. In S06 convert
the two negative lessons to executable fences and retire this snapshot
extractor for later editions.
