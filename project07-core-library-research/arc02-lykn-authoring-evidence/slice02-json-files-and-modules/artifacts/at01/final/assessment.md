# AT-01 completion assessment

The frozen replacement specimen is [increment-json.lykn](increment-json.lykn).
SHA-256 af504459e9265bf1466833c174b3f64937cb690698d3867ad7da002943a58e17.
[formatted.lykn](formatted.lykn) and the second formatting pass are byte
identical. [replacement.diff](replacement.diff) records the single change.

| Condition | Original nine | Added two | All |
| --- | ---: | ---: | ---: |
| Initial, each of six route/form combinations | 7/9 | 2/2 | 9/11 |
| Initial, six combinations | 42/54 | 12/12 | 54/66 |
| Replacement, each of six combinations | 9/9 | 2/2 | 11/11 |
| Replacement, six combinations | 54/54 | 12/12 | 66/66 |

The routes are native default, native stripped and public strict. Each uses
unformatted and formatted source. Check, lint, both native compiles, public
compile and both formatting passes exited 0. Both format passes were
byte-identical for each specimen. All runtime processes exited 0; their
application observations distinguish success from the wrapped errors.
The supplemental 132 snapshot evaluations repeat the same matrix and are
retained separately from the primary counts.

The initial interface deliberately creates a new destination. It succeeded
on both absent-output positives, and retained the sentinel on all seven
failure inputs. The two existing-output positive cases reported
AlreadyExists. The replacement specimen permits overwriting a distinct
destination only after reading, parsing, validating and serializing.
Its passing results establish this bounded matrix, not atomic replacement,
crash durability, same-file protection or general filesystem fault safety.
JSON number precision and formatting follow the host parser and serializer.
Arbitrary numeric fidelity was not tested.

The [raw packet](../evidence/packet.tar.gz) contains command receipts,
per-case observations and snapshots, generated output and Lykn harnesses.
The original source and response remain in the immutable initial capture.
Operator source-shape judgment remains pending.
