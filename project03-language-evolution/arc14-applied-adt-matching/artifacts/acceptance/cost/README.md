# Application erasure and producer cost

At compiler `5b895dcd`, [one application](one.lykn) repeats
`Option<number>`. [Two applications](two.lykn) use `Option<number>`
and `Option<any>` on the same data. The generated scripts matched byte
for byte within each profile, both before and after bundling. These
are consumer bytes, separate from the compiler's DD-37 gzip measurement.

| Producer | One or two, raw / minified bytes | [Unused declaration](unused.lykn), raw / minified | [Control](control.lykn), raw / minified |
| --- | ---: | ---: | ---: |
| Ordinary | 2,580 / 1,276 | 24 / 24 | 24 / 24 |
| Selected frozen outer | 2,635 / 1,281 | 1,871 / 775 | 24 / 24 |

The selected but unused frozen owner costs **751 more minified bytes**
than the empty control. Keep this comparison as a separate consumer
case in size work. It does not measure a second type application's cost
or establish what a future builder can remove.

[Measure](measure.lykn) also compiles each used script once into a function
and runs four rounds of 10,000 independent declaration evaluations in Deno
2.9.6. Every round saw 20,000 distinct populated values and 10,000 distinct
empty cases, with a shared empty identity within each evaluation. The test
checks values and the first populated wrapper's freeze state. These counts
cover observable identities only. They cannot measure total heap allocations.

Discarding round zero, ordinary one/two ranged over 141.5–147.7k and
145.7–147.0k evaluations/s respectively. Frozen one/two measured
139.0–145.2k and 142.8–145.6k. Timings include initialization, checks
and Set insertion. The identical output and short runs give no basis for
claiming a throughput difference between type applications.

## Replay

Copy the five Lykn sources into a clean temporary directory, set `CLI`
to the release binary and `ES` to the native esbuild 0.27.4 executable,
and run there. Both paths must be absolute.

```sh
"$CLI" compile measure.lykn > measure.mjs
deno run --no-config --allow-run="$CLI,$ES,$(command -v deno)" --allow-read=. --allow-write=. measure.mjs "$CLI" "$ES"
cmp ordinary-one.mjs ordinary-two.mjs
cmp ordinary-one.min.mjs ordinary-two.min.mjs
cmp frozen-one.mjs frozen-two.mjs
cmp frozen-one.min.mjs frozen-two.min.mjs
cmp ordinary-unused.min.mjs ordinary-control.min.mjs
```

[Raw results](results.tar.gz) include generated scripts, hashes, measurements
and two rejected harness drafts. Direct construction inside a loop and calls
to applied-signature functions under that loop exceeded the local proof
envelope. The final driver evaluates the complete admitted scripts.
