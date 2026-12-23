# Producer entry experiment · December 23, 2026

These checks use private reader candidate `f78b5a21` and unchanged
native producer paths. They illustrate why the adapter has to identify
the actual products. They do not exercise a v2 consumer or establish
a trusted build receipt.

[Inputs and results](artifacts/entry.tar.gz), SHA-256
`cef377873abe0599bf6a15ac8e4957bec7f6926fbdab9fcf4ebb7a0e40dfa2a5`.
In a fresh scratch directory, compile the archived `reading.lykn`
to `checked/mod.js` and `stripped/mod.js`, using `--strip-assertions`
only for the second. Repeat into fresh package directories `frozen`
and `frozen-stripped` with `--adt-producer-profile frozen-outer-v2`,
`--adt-producer-owner Reading` and `--adt-producer-out-dir`. Compile
`probe.lykn` to `probe.js` and use `deno run --no-config --cached-only`
for the separate, explicit runtime probe.

| Observation | Checked and stripped |
| --- | --- |
| Mutable Reading | Outer field writable and replacement succeeds |
| Frozen Reading | Frozen outer case, replacement refused |
| Both profiles | Payload is the same object and changes through an alias are visible. Missing and Partner.Made are frozen |
| Output comparison | Four distinct JS hashes. The declarations match across modes within each profile |

The declarations alone cannot establish the assertion mode. Selecting
Reading for v2 does not relabel Partner. Inspect the real exported tokens
and case names in the four JS products. The probe uses named imports with
explicit aliases. Its first draft requested default exports that do not
exist. A second tried the Book’s explicitly unsupported namespace spelling
and generated repeated named imports. Both attempts and results are
preserved. Only the named alias run executed the assertions.
