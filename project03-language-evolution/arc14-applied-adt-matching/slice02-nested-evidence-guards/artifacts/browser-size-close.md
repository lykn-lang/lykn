# L3 Slice 02 pinned browser size gate

On 2026-12-21 the Operator approved a temporary 108 KiB cap for the
private Slice 02 close. The [iteration 04 assignment](../cc-prompt-iteration04.md)
records the decision. The compiler candidate is `36da0b1496e1ffd2024b519e9530421993cda201` and
the paired Book candidate is `92919b4d2c787f04a386672023a0e01c5f8f4486`.

| Pinned result | Bytes |
| --- | ---: |
| DD-37 baseline gzip | 27,906 |
| Slice 02 raw | 754,643 |
| Slice 02 minified | 348,512 |
| Slice 02 gzip | 100,530 |
| Temporary cap at 108 KiB | 110,592 |
| Headroom | 10,062 |

The Luna 6/high CC and Sol 6.1/high independent CDC each ran
`make bundle-size-check` with Deno 2.7.7 and the frozen lock resolving
esbuild 0.27.4. Both runs exited 0. The recipe compared the current
source with DD-37 source `4b9546cdba6bdcd4e5dd82d7cdf6cf58da9edde0`.
See the [CC log](cc-size.log) and [independent CDC log](cdc-size.log).

The original 98 KiB run remains a recorded failure. It measured the same
100,530 gzip bytes against 100,352 and exited 2. The approved change
affects the threshold and its documentation. The browser inputs and
Book candidate are identical to the technical verification pins.
The [packaged-size audit](../../../artifacts/browser-packaged-size-backlog.md)
remains queued for a longer-term cap decision.
