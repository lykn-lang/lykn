# Browser IIFE witness

The Lykn driver reads the exact §14.4 extraction in `applied-reading.lykn`.
It derives string, NaN and write-inside-typeof inputs and records each input
as a separate file. It invokes the actual bundled `lykn.compile` with strict
mode, frozen-outer-v2 and owner Option. It executes each successful output
under Deno and checks exact stdout, stderr and exit status. The write case
must produce the specific known-local-case-write diagnostic. Baseline mode
expects the historical macro restriction for all four cases.

From a fresh temporary directory containing the driver and extraction, set
`cli` to a Lykn CLI and `bundle` to the absolute path of the actual minified
classic browser IIFE. Run the following direct invocations from that directory.

```sh
"$cli" compile driver.lykn > driver.mjs 2> driver-compile.log
cat "$bundle" driver.mjs > combined.js
deno run --no-config --no-lock --allow-read=. --allow-write=. \
  --allow-run="$(command -v deno)" combined.js candidate > candidate.log 2>&1
```

Use `baseline` in place of `candidate` to check the historical bundle.
The run exits nonzero on a mismatch. The driver requires Deno execution
permission for its own executable to run emitted output. Emitted programs
receive no permission grants. Use the actual browser bundle for each revision.
This exercises the bundled compiler in Deno. Browser UI, DOM integration,
native compilation and other producer profiles are outside this witness.
