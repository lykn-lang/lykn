# Replaying the two compiler regressions

The [driver](probe.lykn) reads each [source](probes) with the actual
Public reader. It runs native check, native checked compilation, native
stripped compilation and the Public compiler. Each successful emission
executes in a new Deno process. The driver records error text as well as
exit codes. A successful driver exit alone is insufficient.

Use a clean temporary directory per revision. Copy the driver,
[verifier](verify.lykn) and probes into it, create an empty `target`,
and set `SRC` to a built compiler repository with matching generated
packages. Set `BOOK` to Book `c711761` and `DENO` to the absolute Deno
executable on PATH. Both runs used Deno 2.9.6. The verifier is for the
corrected candidate. On the first composition it failed at the
nested head, as intended.

```sh
"$SRC/bin/lykn" compile probe.lykn -o target/probe.js
deno run --cached-only --config "$SRC/project.json" --allow-read=probes \
  --allow-write=target --allow-run="$SRC/bin/lykn,$DENO" \
  target/probe.js "$SRC/bin/lykn"
"$SRC/bin/lykn" compile verify.lykn -o target/verify.js
deno run --cached-only --no-config --allow-read="$PWD,$BOOK/src" \
  target/verify.js "$BOOK/src/part2/chapter7/1-func.md" \
  "$BOOK/src/part2/chapter10/2-type.md"
```

The [release baseline](baseline.json) covers 45 sources. The verifier
distinguishes 12 invalid name cases, 15 invalid return lists, a missing
generator name and 16 source controls. It checks diagnostic category,
compiler status and execution status, including expected runtime failures
in named-owner controls and the two corrected Book outputs. It checks
the text of all four new Book examples against the witness sources.
Layered compiler tests check exact locations, public browser behavior
and constructor execution. Public strictness does not stand in for
assertion stripping.

The [first nested correction](class-regression.json) at `d80e2426`
passed the original 40 checks and `make check`. With four additional
inputs, the verifier correctly stopped at `class-method check`. Compare
the method name with the two invalid declarations inside method bodies.
The method name and parameter controls both need to execute and print 42.

`macro-list` is one additional input explicitly excluded from the
44-case pass count. Compare it separately to the [macro observation](migration.md#additional-controls).
The separate [invalid atom](probes/invalid-atom.lykn) is outside the driver.
The driver and verifier can warn about bindings used via JS interop.

## Final composition

The [candidate](candidate.json) is `ee48ef22` with Book `c711761`.
The verifier passed 44 sources across all four routes and checked the
four Book blocks. Each of the 28 negative sources now exits with a
diagnostic in each route. For 16 controls, the three emitting routes
produced 48 runtime observations. Four intentionally failed their named
guard. The other 44 ran successfully. The final class-method and
class-parameter controls print 42. The bad head in a method is located
at 1:27 and the bad generator return at 1:50 in native diagnostics.

The initial changes from the two parallel worktrees are preserved
separately as `f370a233` and `dda0a654`. Those are historical snapshots.
Only the integrated line from `c2fdff16` through `d80e2426` to `ee48ef22`
is a promotion candidate. Both isolated worktrees are clean.

Independent reviewers should keep the actual compiler and module
configuration together. Supply a writable `XDG_CACHE_HOME` for embedded
macro materialization and the actual Deno executable on PATH. In the
independent replay, default-cache access failed in the sandbox. Those
failures do not count as diagnostics. Repeating with the writable
cache reproduced the pass-through macro cases.
