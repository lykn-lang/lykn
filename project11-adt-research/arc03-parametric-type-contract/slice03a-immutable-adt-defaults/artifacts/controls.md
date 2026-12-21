# What freezing an actual case changes

2026-12-20. Release `c2fdff160fb5e300373de03630dc3b5181bb5b9a`,
integrated binary SHA-256 `7464d75baa588913dc1ee91949fbf0566750aa2f45ee7e61b974b782e72585ab`,
Deno 2.9.6, built Public compiler resolved by the release project.json.
[Inputs](probes) · [Lykn driver](probe.lykn) · [raw results](observations.json)
· [independent replay](independent/replay.md).

Each of 20 files passed native check, native checked and stripped
compilation, and strict Public compilation. All 60 resulting ESM executions
completed. Some programs intentionally caught exceptions. The first
eleven files compare production objects, including application calls to
`Object:freeze`. No proposed emitter was built. The last nine are
[Book examples](book-receipt.md).

| Input | Result in all three executions unless qualified | Interpretation |
| --- | --- | --- |
| [qualified](probes/qualified.lykn) | Frozen namespace and singleton. Writable, configurable payload. A field assignment, adding a property and deleting the payload succeed. Tag replacement fails. | Existing owner protection covers only part of the value. |
| [legacy](probes/legacy.lykn) | Both kinds of case are unfrozen. Both payload and tag writes succeed. | Legacy behavior requires a distinct compatibility decision. |
| [surface](probes/surface.lykn) | Freezing returns the same object with unchanged JSON. Reflective write, delete, redefine and extension all return false. Direct assignment throws TypeError. A qualified match still yields 17. | Same outer identity, same owner, different write behavior. |
| [shallow-fields](probes/shallow-fields.lykn) | Locking just the declared field prevents assignment and deletion but adding a note succeeds. | A field-only alternative is observably different from freezing. |
| [escape](probes/escape.lykn) | Pair of reads around a callback gives [17,23], then [17,17] with the same object reset and frozen. | An alias can replace even a valid numeric payload unless protected. |
| [nested](probes/nested.lykn) | Child and reference snapshot show 2, then original shows 3 while the separately reconstructed child remains at 2. | Explicitly copying the relevant data breaks that alias. |
| [map](probes/map.lykn) | Even a frozen Map inside a frozen case accepts a new entry. | Traversing and freezing every object would still miss internal state. |
| [clone](probes/clone.lykn) | Equal JSON from assoc and a constructor. Qualified match yields `sample-17 other sample-18`. | Ordinary copying loses the non-enumerable owner. Reconstruct through the original constructor. |
| [retained](probes/retained.lykn) | Freeze after a bad write. Native checked and Public report TypeError on re-entry. Native stripped reads `bad`. | Freezing preserves an error too. |
| [accessor](probes/accessor.lykn) | A real qualified case with a getter installed before freezing reports frozen twice and reads 17 then 23. | A frozen foreign value need not have stable data fields. Establish constructor provenance. |
| [exported](probes/exported.lykn) | The public case accepts 7→9 before freezing and refuses 9→12 after. Its singleton stays identical and frozen. | Consistent with the current exported ABI. This file is a producer, not an installed client. |

The [independent pass](independent/replay.md) also includes a real imported
writer, array and Date controls. Its initial fixture corrections are retained.
Do not add these overlapping populations together as unique scenarios.

## Generated declaration control

The native CLI also wrote `target/exported-checked.d.ts` and
`target/exported-stripped.d.ts` for [the public producer](probes/exported.lykn).
Inspected both, including the second pair from the independent replay.
All four have SHA-256
`ba7deeb2ed46f1ade8c20848c13af435c15a63bfd5ae28f195eb0996716554cb`.
The Accepted variant has a readonly tag and owner brand, and a writable
numeric `count` member. A change of runtime default requires reviewing
the generated declaration as well. This supplements the earlier source
inspection. It is not an installed TypeScript consumer test.

## Reproduction

From a fresh scratch copy of the driver and `probes`, set LYKN to the
absolute executable and PROJECT to the corresponding built checkout's
project.json. Put its Deno on PATH and use its populated cache.

```sh
mkdir -p target
"$LYKN" compile probe.lykn -o target/probe.js
deno run --cached-only --config "$PROJECT" --allow-read=probes --allow-write=target \
  --allow-run="$LYKN,$(command -v deno)" target/probe.js "$LYKN"
```

Compare the routes, exits and outputs in `target/observations.json`.
The driver emits unused-binding warnings for names referenced inside
loops. The logged calls verify that the loop ran.

From the release checkout run the existing suites with the same Deno.

```sh
deno test --allow-read --allow-write --allow-run="$(command -v deno)" --cached-only \
  --config project.json test/forms/{public-adt-exports,public-adt-subject-evidence,qualified-adt-guards,qualified-adt-pattern}.test.js
```

First attempts without temporary-file permission and then without Deno
subprocess permission stopped with NotCapable. With those capabilities
the [29 tests passed](public-verified.log), including actual strict
Public and browser export tests. No browser UI, installed package,
sloppy-mode execution, benchmark or new ABI was tested.
