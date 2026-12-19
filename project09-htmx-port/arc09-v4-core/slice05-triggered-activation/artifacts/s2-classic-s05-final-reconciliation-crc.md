# S05 S2 candidate-classic receipt reconciliation

## Inputs and offline reader

The current product input was frozen at source commit
`c7c7064e8c9e46f604854c210be465c3cc801176`; the served classic bundle was
SHA-256 `1fe717fb31a862946855f5f55af7e3f338d87b5cb311f3f5947467f4078f7296`.
The primary records that the S2 fixture and upstream assets were byte-identical
to the accepted S04 regression inputs. The served copy had 42 manifest entries
and was stopped before this offline reconciliation. This result applies to
that frozen candidate-classic graph.

The retained IAB primary is
`/private/tmp/lykn-p09-s05-s2-run.3FMGSL2H/s2-classic-iab-primary.md`,
SHA-256 `42d7cd56ef93f2b2213577b0e9cab18925efc0514dd878cd6daca8f16c85c16f`.
The captured default full receipt is 154950 bytes, SHA-256
`f51d020fb28a11a12e5565d69185b43dd9669502da86606154ff9c1d8762830d`;
the compact receipt is 75 bytes, SHA-256
`09cdb485cedec4d2e77dee00cdd1cbf3ef2acf1a8893a87cf05a5ad21b90d7cf`.
The primary records 41 actual IAB actions in default run
`fcc08a64-97c7-4a58-9935-d8e7cef09292` and the three distinct one-action
profile runs.

For semantic receipt checks I copied the existing Surface Lykn reader
`/private/tmp/v4-a09-s04-classic-reconcile/reader/inspect-classic.lykn` into
`/private/tmp/s05-s2-classic-reconcile/inspect-s2.lykn`, then changed only its
input root, final filenames and four actual run IDs. The current reader hash is
`5db8c03ea7a19b05f823dcf2a6f532d0250b1a2a0bb97f57ecb5a14c4d48ef7c`; emitted
JavaScript hash is
`c6107ca1c606951811b4c68aeb6166d932c2af87b111639a8d63bcec5847525c`.
The reader parses copies of the retained original JSON files. It does not
generate receipt data or contact a service.

Actual commands, cwd `/private/tmp/s05-s2-classic-reconcile`:

```text
./lykn check /private/tmp/s05-s2-classic-reconcile/inspect-s2.lykn
./lykn compile inspect-s2.lykn -o target/inspect-s2.js
./deno run --config deno.json --lock=inspection.lock --allow-read=/private/tmp/s05-s2-classic-reconcile target/inspect-s2.js
```

Check and Deno run exited 0. Compile exited 0 with two unused-function
warnings for `count-by-delta` and `validate-mode`; these are retained in the
command output. The Deno run emitted 67 lines / 6314 bytes with empty stderr;
stdout SHA-256 is
`adaaf0a89d301b4294b5cd6b1906cba4716c966442851550df4859dfb57df89e`.
The absolute copied Deno is the pinned 2.9.6 executable with SHA-256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.

## Reconciled receipts

The structured reader validated contiguous ACK/entry/completion sequences,
run IDs and group order, per-ACK HTTP match, empty mismatch arrays, observer
checks, phase-contract checks, 0/1 global deltas and their totals, empty held
receipt maps, count/full echoes, and exact default prefixes of final
entries/completions/ACKs. Results match the separate cutoff helper:

| Capture | Run ID | Entries / completions / ACKs | Delta 0 / 1 |
| --- | --- | --- | --- |
| Default cutoff | `fcc08a64-97c7-4a58-9935-d8e7cef09292` | 30 / 30 / 39 | 9 / 30 |
| Prefix/meta | `44835b89-e2bf-4185-8e58-463d55c913f4` | 31 / 31 / 41 | included in cumulative final |
| No inheritance | `1e486c1a-a332-4f12-bbf0-da21494928c9` | 32 / 32 / 42 | included in cumulative final |
| Append order | `9f6696d5-4f35-4518-a011-acccc9b56010` | 33 / 33 / 43 | final total 10 / 33 |

The two prefix-profile ACKs are sequence 39 (`prefix-meta-button`) and 40
(`programmatic-detached-source-click`); the latter has delta 0 and entry
counts 31/31. The no-inheritance wire row has query `?runId=<id>&child=second`,
`X-Append: child`, and no `X-Parent`. Append order has
`?runId=<id>&parent=first&child=second`, `X-Append: child`, and
`X-Parent: present`. The reader also checked both multipart responses (binary
bytes `[0,195,169,255]` and text bytes `[111,107]`) and the 418/204 status
records, distinguishing empty recorded request bodies from rendered 418
response text.

### Label correction

The phrase “both multipart responses” above is imprecise. The reader asserts
on the captured **multipart request bodies** under each completion's
`multipart.files`: the binary and text upload parts and their byte arrays.
The associated HTTP responses were status 200. The observed part metadata and
bytes remain unchanged; this correction only distinguishes request upload
fields from response bodies.

The profile cutoff files are independently identifiable by their retained
full/count SHA-256 pairs:

| Cutoff | Full JSON SHA-256 | Count JSON SHA-256 |
| --- | --- | --- |
| Prefix/meta | `edc54cb3470dd690e3e36728ff1a9b2d2e42069817a3dc54225544301eac6b78` | `0b773e01f3b87347ba21373f4fb022f82a29b8e8a6bc479d0c28d223bed5b7fb` |
| No inheritance | `8a6515810deedacb77841e88cbf97eee0bcc0453d45b39e7ef8e19eb811e9015` | `b3007d8dae1e1ee88aa4c785f94a1bc2368399b3bca7ba0108a4ea587ab852d2` |
| Append order | `327fdd988077d2279f92bd8005f5949d4eb32eb9653730442826d0a6ddba9bb0` | `f1051b82ea4be94e46edd0281b5d6dc7eb1a9f59b63ecf681e9cc05034fa8ed5` |

This is independent offline server-receipt reconciliation joined to the
retained IAB primary. It does not independently replay the 41 browser actions
or establish broader S05 behavior. The primary keeps `__findAllExt.js:234`
UNRUN under its existing S02/S10 ownership. This S2 regression does not close
S05 acceptance rows.
