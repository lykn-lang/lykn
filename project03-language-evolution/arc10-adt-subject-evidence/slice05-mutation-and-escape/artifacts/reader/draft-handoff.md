# S05 Book draft handoff (paused)

Book branch remains at `c084a66e3c4a25b2a27d759dbfb23b66497efc80` with uncommitted edits only in:

- `src/part2/chapter10/2-type.md`
- `src/part2/chapter10/7-exhaustiveness.md`
- `src/part3/chapter14/4-interop-spectrum.md`

No Book commit has been made. The draft adds a construction-time validation note, refines the closed-family mutation/escape boundary, shows a cell read with a fallback and a new constructed value after checking an observed payload, and adds the checked/stripped payload-write example in Chapter 14.4. It also changes the Chapter 14 to Chapter 10 link to `../../part2/chapter10/7-exhaustiveness.html`.

Before the pause, S05 `draft1` native CLI checks passed for `payload-book.lykn`, `cell-book.lykn`, `fresh-book.lykn`, and `recovery-book.lykn`. Checked and stripped payload runs printed respectively:

```text
display: arg 'amount' expected number, got string
invalid amount
```

```text
value changed
invalid amount
```

Cell and fresh/recovery runs printed `empty`, `41`, and `41` in both recovery modes. A copy of the recovery program with the `Reading:Missing` arm removed failed native `check` with `non-exhaustive match: missing 'Missing'`. These are doer-side preliminary observations only; no final candidate review, chapter fence gate, render, independent replay, or commit was completed.

The current blocking question is the invalid native `reset!` RHS on a legitimate named cell reported by the arbiter. Hold all prose decisions that depend on its resolution. Resume only after the root/arbiter reopens Book work and supplies the accepted contract/candidate.
