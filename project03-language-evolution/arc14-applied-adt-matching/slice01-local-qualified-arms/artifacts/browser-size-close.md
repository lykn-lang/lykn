# Pinned browser size gate

On 2026-12-21 the Operator approved a temporary 98 KiB cap for the
0.6.x browser compiler. Compiler `b6f4a512d730f91c4ab7049bf8dfa5bf4c29aca9`
updates the threshold and the bundle-size documentation.

Luna 6/high implemented the change and ran the gate. Sol 6.1/high
independently ran `make bundle-size-check` on the committed candidate.
Both runs used Deno 2.7.7 and the frozen lockfile, which resolves esbuild
0.27.4. The historical source is fixed at
`4b9546cdba6bdcd4e5dd82d7cdf6cf58da9edde0`.

| Measure | Gzip bytes |
| --- | ---: |
| DD-37 historical source | 27,906 |
| Slice 01 candidate | 99,803 |
| Approved 98 KiB cap | 100,352 |
| Headroom | 549 |

Both runs exited zero. The candidate measurement matches the
[previous 96 KiB run](verification-receipt.md). The change affects the
threshold comparison and its documentation. The bundled source, dependency
lock, measurement recipe and Book revision are identical to the previous
candidate. The documentation citation check also passed.

See the [implementer run](cc-size.log), [independent run](cdc-size.log),
and [packaged-size audit backlog](../../../artifacts/browser-packaged-size-backlog.md).
