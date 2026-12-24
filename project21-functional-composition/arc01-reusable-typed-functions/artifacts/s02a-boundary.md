# Which compiler work belongs on the default browser path?

[Rebase](s02a-rebase.md) · [Design](../slice02a-browser-compiler-size/artifacts/context-boundary-design.md)
· [Replay](s02a-boundary.tar.gz)

SHA-256 `3e5c423fa0f80bb1ef2ee97ec69109268998e5ab6d8900b83fe0680198c2a8ef`.

The context factory included private inspection methods even for callers
that only needed the compilation result. Separating the two routes keeps
the same prepared-unit inspection behavior and gives the bundler a way
to discard it. The second change moves serialization of owner records
to the same private route, where the producer actually consumes them.

| Checkpoint | Raw | Minified | Gzip | Over 114,688 |
| --- | ---: | ---: | ---: | ---: |
| Rebased input | 845,530 | 390,074 | 115,023 | 335 |
| Inspection separate | 844,152 | 389,567 | 114,917 | 229 |
| Producer serialization separate | 843,424 | 389,300 | 114,824 | 136 |

Pinned Deno 2.7.7, original make bundle-size-check. All three exited 2.
On independent diagnostic runs the lead observed the exact same three
lengths at each checkpoint. Comparing raw, minified and gzip outputs
of both experiments against CC's gave six byte-identical comparisons.
The first removed all three inspector methods. The second also removed
the producer record builder. Reading existing interface data still needs
ownerTokenExport. A remaining field read does not reconstruct that record.
One earlier sample while the serializer was being moved gave 114,938
gzip bytes. Source changed again immediately. Its serializer.* receipt
is preserved as an intermediate, excluded from the three checkpoints.

For the producer checkpoint I rebuilt the actual CLI offline from the
matching source and mirrored tree. The release-mode binary SHA-256 was
`1b091e2a0c6361909f506c2fbdc7146558aa8f49e250644b0d26f26cf767c1ca`.
I reapplied the patch to a clean 27b34b68 export, checked all nine
source identities, built the staged packages and ran 25 focused tests.
All passed. Comparing 380 records to the [initial functional input](s02-functional.md)
gave zero differences. This does not settle local function behavior.

## Reproduce

Use the example from the rebase archive. Apply only inspector.patch or
producer.patch at the root of a fresh 27b34b68 export using patch -p1.
Copy stored-functions.lykn to examples/surface/. Verify the matching
*-all.sha256 manifest and compare both compiler trees recursively.
Build the matching CLI and stage packages as in the rebase replay.
Use the producer/target inputs for a fresh replay. Diagnostic inspection
uses a scratch concatenation of unchanged scripts/bundle-size.js and
the generated inspect-bytes.js. Run with BASELINE_GZIPPED unset in
a separate process and compare all three lengths with the official
gate. The appended Lykn fragment only saves already computed buffers.
No product measurement or budget changed.
