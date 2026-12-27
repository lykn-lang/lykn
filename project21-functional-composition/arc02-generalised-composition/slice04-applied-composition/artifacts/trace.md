# Which step owns the error?

[Comparison and identity trials](causes.tar.gz) · [Boundaries](typed-boundaries.md)

The local generic Result example puts the conversion *inside* check-count.
The first step has already chosen a ConfigError if it fails. Only the
second step can produce a RetryError. This is why applying map-error to
the whole pipeline would be wrong.

| Key | Stages | Expected observation |
| --- | --- | --- |
| zero | lookup, validate | Ok carrying 0 |
| negative | lookup, validate | InvalidRetries carrying NegativeRetries with −1 |
| high | lookup, validate | InvalidRetries carrying ExcessiveRetries with 12 and maximum 10 |
| missing | lookup only | MissingField carrying the path retries |

Under `data/cause5/inputs`, compare the explicit match in lifted, ordinary
`(>>> lookup lifted)`, immediate `(>>= (lookup key) check-count)` and stored
`(>=> lookup check-count)`. All four approaches matched all four rows on
each of native, stripped, Public and browser. Construction had no stage
effects. The identity trial separately tests Object.is between the input
domain failure and the nested reason and between the first failure and
the skipped output's error. Both are true on every route. This asserts
payload identity, not identity of a newly built outer Err.

The four earlier drafts remain under cause through cause4. They include
unproved captured errors, a callback with observed effects, untyped
function bodies and loop inputs without exact evidence. The isolated
untyped control has two unexpected native emission failures. The exact
annotation restores all four routes. See the [compiler intake](../../../../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/compiler-intake.md).
All failures are part of the evidence. No general-purpose iteration or
arbitrary callback support follows from this experiment.

Extract the archive and run
`deno run --no-config --allow-read=data,expected-counts.txt,expected-identity.txt proof.js`.
The 28 observations reproduce from the extracted archive. The score
includes both native emission failures. Source, compiler warnings, raw
captures and expected outputs are included. Archive SHA-256
`7c819e08a1b88a9ba2575a6333022c0712ccddede5f2db201581f65e85a73155`.
