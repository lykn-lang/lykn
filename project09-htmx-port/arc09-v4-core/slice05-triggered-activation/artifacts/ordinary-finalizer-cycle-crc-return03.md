# S05 ordinary finalizer CRC return 03

## Exact frozen input

- Source commit/tree: `01b69815a4f0d65630758f0408fbfefb7785fbe9` / `2ac6191c1d55ab15ef6234fb8971355c1b56dc88`.
- `examples/htmx-v4-host/fixture/trigger-host.lykn` SHA-256 `243fd7d1e64a7999da3be98720f4b994a64d24ad5d622c1db7199168834b866a`.
- Normal emitted `target/lykn/build/htmx-v4-host/trigger-host.js` SHA-256 `d55fd4f42a23c0ae2cbff2f60a4d647c1b2a4f5b53a6eaaa61690de3c7a7248d`.

## Confirmed PASS blocker

At source `trigger-host.lykn:114–121`, `record` creates `item`, appends it to the shared `records` array, then serializes `item` with `JSON.stringify`. The sole call passing the shared array is the finalizer at `trigger-host.lykn:1220`: `(record "case-passed" (obj :view view :records records))`. Appending the new item makes `item.value.records` contain that same item, so serialization traverses a cycle and throws. The emitted equivalent is `trigger-host.js:120–127` and `:1284`. A focused search for `:records` / `records: records` found no other record call with this back-reference.

The finalizer also sets terminal status to PASS immediately before the failing `record` call (`trigger-host.lykn:1219–1220`; emitted `:1283–1284`). The surrounding promise catch calls `fail`, so this is only a transient display; no case reaches a successful finalizer completion. This blocks all native rows from producing a valid PASS with this host.

## Minimum correction and scope

Replace the shared records-array payload with a detached summary (for example the correlated view and scalar record count; the per-event trace already retains the records). Call `record` before setting PASS, then set PASS only after recording succeeds. This preserves the case predicates and prevents a serialization failure from displaying PASS. This review ran no source edit, build, test, browser or server action. The upstream ESM startup-only observation is not an application/native case result.
