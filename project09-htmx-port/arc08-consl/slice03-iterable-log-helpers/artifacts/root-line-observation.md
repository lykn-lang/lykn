# Independent staged line-helper observations

The two consumers used a fresh package copy outside the source tree.
Both import maps resolve the bare `@lykn/consl` name through the copied
actual dist manifest's `exports["."]` target, `./mod.js`. Root observed
the candidate bytes before the source commit. Carry this result to the
final revision by independently reproducing those exact staged bytes.

| Input | SHA-256 |
| --- | --- |
| Assigned Slice03 CLI | `855452c2c3f8129e1c641ef18e7e79c6cb6b8fa919426a3ac95de330f971d77b` |
| Actual dist, copied and served module | `cabc519aaadb41d64d067c3b693023b433bf28971de6d0d51a90a3af48aa468f` |
| Copied dist Deno manifest | `e163ef61af2e8f79d2f82490376fdee9dc345c0f1b87b29025d82dc9ddbd143e` |
| Shared browser and Deno Lykn source | `416bce4fa6f3c18c5b193165e6216495880915b6fe48be357e3b853933f3cb9c` |
| Shared compiled consumer and served browser client | `118173742ae618dec2d4c78f138840f3e247e1d4cdf0f095168ae6ea2010a6e6` |
| Generated and served HTML | `09e10d20aaf643867e2c414407e31e53aa029e75bbf1788607159176d35c9b70` |
| Native log-error Lykn source | `f40b8edbd514e2fc816ccf861299f56e335b0f635258bb64028f70dc38b8e287` |
| Compiled native log-error consumer | `f63a9b98a5a9d8a95326a5c1edf9364216821c547698e216163292beeaf631e7` |

The consumer and transport fixtures were recompiled by the actual Slice03
CLI. All six compiled fixture outputs compared byte-identically to the
ones initially prepared with the accepted Slice02 CLI. Compilation retained
unused-binding advisories on some referenced fixture bindings.

## Fresh Deno 2.9.6 consumer

The external scratch home is
`/private/tmp/lykn-consl-a08-s03-root.mea601w3`. From there both
`deno run --config deno.json --no-remote --no-npm
target/consumer/browser-client.js` and the same command for
`target/consumer/native-log-error.js` exited 0. The two stdout comparisons
against the prepared exact expectations exited 0, with 27 lines and 3
lines respectively. The first includes literal `%s`, raw number and
boolean, native `{ probe: 7 }` rendering, and a preserved embedded newline.
The multi-clause `format-value` source is the exact definition from
`examples/surface/contracts.lykn` at accepted Slice02. The formatter
received one argument per item through a Set and produced `"hello"`,
`42` and `true`. Empty calls produced no log rows and returned void.
For both alpha and beta the emitted order was yield, format, log before the
next iterator step. Formatter and iterator failures preserved prior rows,
original sentinel identity and the generator's native cleanup.

The second fixture passes an argument with a real Deno
`Symbol.for("Deno.customInspect")` implementation throwing its sentinel.
Direct native reference execution established that Deno's real
`console.log` propagates that exact object. The staged run observed the
same identity through each helper, retained each prior successful row and
saw each generator's `finally` once. It used the real host console
throughout, with no replacement host member. Its exact output was:

```text
consl-a08-s03 native log-lines prior log
consl-a08-s03 native log-lines-with prior log
PASS: both helpers preserved exact native errors and closed their iterators once
```

As a negative control, the same consumer and manifest-derived route used
the accepted Slice02 actual module
`d5cb064354d01ee481c9bb2ea796f7e130afd19206ff5ec1c210a0f01ba34550`.
It exited 1 at `Expected both line helpers on the staged default facade`
before emitting any fixture rows.

## In-app browser

Fresh ChatGPT in-app tab 4 at `http://127.0.0.1:8130/` on December 14,
2026 at 09:24:04 CST. It displayed `Ready: no calls have run.` with no
native console entries before the click. The observer clicked Run checks
once. Exact visible result:

```text
PASS: both staged helpers; unary formatting; iterator order and cleanup; exact errors
```

The actual browser developer console reported 26 ordered log entries at
the served compiled client. Its raw group contained five entries
(`literal %s`, `42`, `true`, native `Object` preview, one entry with
the embedded newline). The formatted group was `"hello"`, `42`, `true`.
The empty group's start and end were adjacent. Each yield/format/log
triple was consecutive, followed by the iterator-done marker. The earlier
log and cleanup markers for each error appeared before the final PASS row.
There were no error or unexpected entries. The real Deno custom-inspection
failure is a separate Deno observation.

The Lykn-authored Deno server is bound only to `127.0.0.1:8130`.
Root compared GET output to the exact local HTML, compiled client and
copied stage module above, with each comparison exit 0. The health page
returned ready and an unknown path returned 404. The observer did not
inject a script or replace any host functions. The owned terminal session
`35335` remained available for independent GET replay.
