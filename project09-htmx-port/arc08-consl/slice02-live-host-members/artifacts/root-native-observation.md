# Slice02 independent staged consumer observations

The two consumers in this receipt loaded the same copied package from the
actual Slice02 `lykn dist` output. The observer compared module bytes to
the working candidate dist and served outputs, before the final source
commit. Reconcile this receipt to the final source through independently
regenerated matching package bytes. The external consumer root was
`/private/tmp/lykn-consl-a08-s02-root.UxjndOgW`.

| Input | SHA-256 |
| --- | --- |
| Source Slice02 worktree `bin/lykn` | `855452c2c3f8129e1c641ef18e7e79c6cb6b8fa919426a3ac95de330f971d77b` |
| Actual dist, copied and served `mod.js` | `d5cb064354d01ee481c9bb2ea796f7e130afd19206ff5ec1c210a0f01ba34550` |
| Copied dist `deno.json` | `e163ef61af2e8f79d2f82490376fdee9dc345c0f1b87b29025d82dc9ddbd143e` |
| Browser consumer Lykn source | `400b50f0bab1d2c586247b10d517d1a35d15f4427950f4393c03a4d5733ff24c` |
| Compiled and served browser client | `9837190ace2377d89b1339efd6b5f8c4ee73333d8c2da52ae45c9e488d8eefba` |
| Generated and served HTML | `5e02f9b890b1cefb17951f7799d0f22f7848e56c6ab1b9fb1c56ea7a09360220` |
| Isolated live Deno probe Lykn source | `a0aa9b23bb7518a4dda6ab806d945cfa7d5585b7de4e90744aa9b77f5b6b9184` |
| Compiled live Deno probe | `4d3b076880e62409ac3d788cadc47d6694f9cfe1961d21ddb5baebc8a16ba4ab` |

The compiler rebuilt five fixture outputs with the assigned Slice02 CLI.
Each compared byte-identically to its prepared version. The first scratch
browser compile failed on a multi-expression `cond` result. Grouping the
case bodies and using a bound after-key array corrected the fixture. The
successful compilation retained real unused-binding advisories.

The consumer setup derived both Deno and browser import maps from the
copied staged manifest's actual `exports["."]` value of `./mod.js`, and
confirmed the target exists. All successes below use bare package-name
resolution through those maps.

## Live Deno

Deno 2.9.6, `deno run --config deno.json --no-remote --no-npm
target/consumer/live-deno.js`, exit 0. Exact stdout:

```text
{"runtime":"2.9.6","liveIndentLevels":[0,7,0],"exactHostDescriptorsRestored":true,"inheritedAccessorMatches":true,"inheritedMethodNativeReceiver":true,"taskResult":42,"symbolTag":"console"}
```

The direct native reference had `indentLevel` reads `0,0,0` around
grouping and an existing writable, enumerable and configurable data slot.
The isolated replay changed this real data slot to 7, verified both
ordinary facade access and the previously captured descriptor getter,
restored the descriptor in `finally`, and compared the native keys and
descriptors. The source package and browser tests did not change native
console properties. The inherited `__proto__` read matches the direct
host result, which is undefined here. The inherited `valueOf` is extracted
from the facade and independently returns the exact native console
receiver. The extracted `createTask` returned a task whose real `run`
forwarded 42.

Negative control used the real accepted Slice01 dist root
`507051bd207f379debf80a25142429a216785b52bb19ef41f515b03e40987312`.
The same Deno fixture and generated-export route exited 1 at
`Expected the real indentLevel as a projected live getter`, before any
write to the isolated process's host property.

## In-app browser

Fresh ChatGPT in-app tab 3, `http://127.0.0.1:8129/`, December 14,
2026 at 08:32:14 CST. The initial page said `Ready: no calls have run.`
and its filtered native logs were empty. The observed Run checks button
was clicked once. The visible result was:

```text
PASS: 19 standard; 7 host extras; createTask returned task.run → 42; live properties memory, Symbol(Symbol.toStringTag); missing key absent; console descriptors intact
```

Native developer logs at the emitted client URL showed the shared counter
in order as 1, 2, 1, followed by the complete PASS line. No fixture failure
was present. The browser probe compares all observed own native keys and
symbols for availability and kind, verifies the real extra enumerability
and descriptor presence, checks the native stable data values by identity,
and compares the value kind of accessors such as memory where two native
reads may return different objects. It checks a genuinely absent name and
unchanged native descriptors. It invokes the extra native `createTask`
through the staged facade and observes the return from `task.run`.

The Lykn-authored loopback server served only the HTML, compiled client,
copied package root, and health response. GET comparisons for all three
served artifacts exited zero and an unknown path returned 404. The
browser page made its actual import and calls through the button flow,
without browser script injection or host-member substitution.
