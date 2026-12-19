# S05 S2 classic cutoff helper review

The helper source `/private/tmp/lykn-p09-s05-s2-run.3FMGSL2H/cutoff.lykn`
has SHA-256 `4f1a099573529387aeb3a39846e642119749d67fd53c1d0d8351db5f9b4d50bc`;
its normal emitted output has SHA-256
`462dfe854674489318a0aebe2dbd51fc4e58c5b1d3e07c27a9abc474a52b581a`.
The actual default positive invocation returned 0 and printed run
`fcc08a64-97c7-4a58-9935-d8e7cef09292`, 30 entries, 30 completions, 39
checked ACKs. Reusing the same actual files with expected global count 999
returned 1 at the `global count` assertion. The initial unused-cell compiler
warning is preserved; the later compile after adding checked ACK cardinality
has empty stderr.

The helper checks run echoes, integer and compact/global counts, entry and
completion counts, ACK cardinality and sequence, HTTP-match flags, empty
mismatch arrays, snapshot run echoes, observer and phase flags, and optional
strict prefixes for entries, completions and ACK arrays. It is a useful
cutoff/prefix check. It does not inspect detailed wire rows or browser DOM
claims and is not full receipt reconciliation.

The retained primary
`/private/tmp/lykn-p09-s05-s2-run.3FMGSL2H/s2-classic-iab-primary.md`
records one 41-action candidate-classic IAB run and three later one-action
startup profiles, with distinct run IDs and point-in-time server captures.
The default actual receipt is 30/30/39; prefix-meta is 31/31/41, no-inheritance
is 32/32/42, and append-order is 33/33/43. The primary reports the actual
prefix and profile wire details. Its claims remain bounded to this S2
regression on the classic candidate graph. `__findAllExt.js:234` is still
unrun; S05 trigger-family acceptance remains separate.
