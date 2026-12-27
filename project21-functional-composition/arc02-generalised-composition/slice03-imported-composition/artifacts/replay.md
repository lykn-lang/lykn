# Replaying imported composition

[Trial](module-trial.md) · [Plan](../slice-plan.md)

The packet holds the authored Lykn, generated cases and observations.
Use a fresh directory and an unchanged extraction. Keep its baseline
and final records intact. Set SOURCE to the absolute path to the
compiler checkout identified in the closing report after running
`make fresh-artifacts` there. Use the compiler's locked, cached inputs.

From the extracted modules directory, regenerate the inputs and run
a fresh observation in a new child directory.

```sh
mkdir fresh
cp baseline/project.json baseline/deno.lock fresh/
cp "$SOURCE/target/release/lykn" fresh/candidate-lykn
cp -R "$SOURCE/target/lykn/build" fresh/
fresh/candidate-lykn compile prepare.lykn -o prepare.js
deno run --no-config --allow-read=seeds,programs --allow-write=programs prepare.js
cd fresh
./candidate-lykn compile ../probe.lykn -o probe.js
deno run --config project.json --cached-only --allow-read=../programs,data \
  --allow-write=data --allow-run=./candidate-lykn,deno probe.js
cd ..
fresh/candidate-lykn compile audit.lykn -o audit.js
fresh/candidate-lykn compile declarations.lykn -o declarations.js
deno run --no-config --allow-read=fresh/data,baseline/control/data \
  audit.js fresh/data baseline/control/data/rows.json
deno run --no-config --allow-read=fresh/data --allow-run=deno \
  declarations.js fresh/data
```

For captured scoring substitute final/probe/data for fresh/data in
both scoring commands. The first scorer requires all 276 distinct
observations. It checks phase, diagnostics, matching native check and
compile status, exact execution output and empty stderr. It also
compares the two opt-in entries, unused imports and exported signatures.
The declaration check compares native checked and stripped outputs,
reads generic slots and value exports, and runs Deno check on the
generated declarations offline. The browser check exercises the
synchronous browser module entry in Deno. It does not simulate a DOM.

## Additional import cases

The supplement uses an independent directory because a few controls
appear in both sets. Preserve the earlier failed run in supplement01.
The final 32 observations include the same concrete second stage with
the saved-function annotation removed. The two JavaScript entries must
agree with native on the exact two-line result. Keep this denominator
separate from the main comparison.

```sh
mkdir extra
cp -R fresh/build extra/
cp fresh/candidate-lykn fresh/project.json fresh/deno.lock extra/
cd extra
./candidate-lykn compile ../supplement.lykn -o supplement.js
./candidate-lykn compile ../extra-audit.lykn -o extra-audit.js
deno run --config project.json --cached-only --allow-read=../programs,data \
  --allow-write=data --allow-run=./candidate-lykn,deno supplement.js
deno run --no-config --allow-read=data extra-audit.js data
cd ..
```

The old control runs the same inputs with the 9bfb6d09 release.
Its 268 producer refusals expose the original admission boundary.
Four receipt controls execute and four raw consumers refuse without a
checked graph. Ignore pilot pass labels for negative cases. Only the
final audit checks failure phase **and** the relevant reason.

## Reading the development evidence

The earliest native harness called an undefined concat helper. The
replacement uses the array method. Explicit lykn.adt.v1 options on
nondefining helper units respect the verified helper contract. The
defining units use default frozen owners unless the row explicitly
selects the v1 profile. A comparison as an immediate constructor
payload lacked a field fact. The second-slot example uses a checked
number-to-string conversion instead. A standalone helper with a
higher-order signature was rejected by its producer. The two-function
substitution case uses a legal defining module and reaches the consumer.

The local generic pair in programs/local-joint.lykn distinguishes the
released Public behaviour from a draft that tried to infer the second
stage prematurely. Retain the initial native refusal and Public results
for comparison. The imported counterpart is joint.lykn.

The native compiler at 9bfb6d09 already refused the typed initializer
through let in programs/local-let.lykn and the match following an
export in programs/local-post.lykn. The imported examples preserve
these observations in native01. Their independent controls test the
same lexical shadow inside let and read the resulting field. The
exported-value control matches first and exports last. Neither control
establishes broader proof propagation across lexical scopes or exports.
Keep the original cases for owner review in the language project.
The extra collision probes test the earlier intrinsic and later
ordinary binding in source order. Do not infer a general rule for
arbitrary conflicting imports from their execution.
