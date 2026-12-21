# L3 migration census

The 2026-12-21 census uses promoted compiler
`51bc61c1399a39a6bac515b865c99489242cccda`, Book
`cbe9970732d2a6f570c2abfdf5af66794b8f5370` and the published
[F1 receipt](../../arc15-frozen-outer-adt-producers/artifacts/promotion-receipt.md).
The retained writable release comparison is `c11e41bf`.
Run the ordinary profile and selected `frozen-outer-v2` on the
promoted compiler. CDC is Sol 6.1/high and CC is Luna 6/high.

## Receiving scope

- Inventory tracked Lykn and raw kernel source, shipped libraries,
  test/consumer fixtures and applicable language-guide fences in the
  promoted compiler tree, plus fences in the promoted Book.
- Pin separate actual consumer sources by committed tree and report
  external, untracked or unresolved inputs as explicit gaps. Keep
  existing intentionally invalid and skipped examples separate from
  accepted migration candidates.
- Use the real reader and compiler. Keep source positions and
  distinguish genuine cases from quoted syntax, shadowed heads, raw
  kernel, ordinary structural rows and conditional patterns. Examine
  actual macro expansion or emitted output where available, recording
  which facts survive lowering and which remain unobserved.
- Replay representative native check/checked/stripped, strict Public
  and staged browser cases. Observe constructor and match diagnostics,
  supported legacy controls, an open tagged host value, and writable
  versus frozen outer and nested behavior. Record the current result
  separately from any projected new L3 diagnostic.
- Record source-by-source risk areas, follow-ups and priority before
  accepting migration changes. The census precedes Slice 01 and
  leaves compiler and Book source at the promoted F1 pair.
