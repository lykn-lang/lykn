# Data and collections layout review

Candidate `9be05b5fac0b6baf5cfa204ca99512560b3863cc` on
`codex/project10-surface-examples` in the managed
`lykn-project10-surface-examples/lang` worktree. The four source files are
hand-authored candidates for the Operator to review. The three starter
goldens are byte-identical to their existing pin.

| Source under examples/surface/ | Proposed layout | Runtime lesson |
| --- | --- | --- |
| `geometry-and-units.lykn` | One field-bearing constructor per line in a type declaration and one arm per line in a match. Keep typed function headings and short signature pairs together. | Tagged temperature conversion and shape perimeters, including circle circumference using `2πr`. |
| `collection-folds.lykn` | Break the reduction across its callback and seed. Keep projected output fields aligned. | Min/max reduction over ordinary arrays, the empty case, and date formatting from explicit values. |
| `guessing-game.lykn` | Keep the short fieldless type and its status clauses compact. Put the terminal break next to the transcript update. | High, low and correct states, stopping when the correct answer is recorded. |
| `in-memory-record-queries.lykn` | Keep conversion, filter and projection as distinct steps. Name the Map parameter normally and keep each short field/value pair together. | Native in-process Map queries for Paris, for Paris without painters, and for an absent city. |

The committed geometry declaration reads:

```lykn
(type Temperature
  (Celsius :number degrees)
  (Fahrenheit :number degrees))
```

The current formatter preview joins that declaration into one line. The
other multi-line declaration in the same file instead separates `type`
from its name. The working proposal uses the same head and constructor
alignment for both declarations so they scan as a pair. In functions, the
preview still splits heads and short keyword/value pairs. It also discards
the provenance and invocation comments. All four `fmt --check` checks
reported a difference. SHA-256 values were unchanged by the previews.

The teaching sources intentionally keep the ordinary `Temperature`,
`Shape`, and `GuessStatus` names and their type annotations. The current
compiler reports unused-binding warnings for these declaration names at
run time even though `lykn lint` is clean and the demos produce the
expected output. No infrastructure change is needed to run them.

The decision for this batch is the proposed source layout and comments.
Issue #10 retains width policy, formatter implementation and test wiring.

## Approved golden source

The Operator approved the four layouts on 2026-12-13 and asked to continue.
The examples are frozen as #10 reference sources on
`codex/project10-surface-examples` at
`9be05b5fac0b6baf5cfa204ca99512560b3863cc`. Acceptance used the already
reviewed source bytes.

| Source path | SHA-256 |
| --- | --- |
| `examples/surface/geometry-and-units.lykn` | `80d46c4641373ec58ebde4900dcbb2c7723807a481cf40263f7e5ec042a8f51c` |
| `examples/surface/collection-folds.lykn` | `be6f9376bf313ffc30da22d662b693cdac3013512085b5e09bd1e887af563480` |
| `examples/surface/guessing-game.lykn` | `810cbc15d43aeff23c2a518dbcc127c5473aa844a6f1aabcc2a89ae0a03ca799` |
| `examples/surface/in-memory-record-queries.lykn` | `5ba2f3d2a2206d881432bee19ea2461a116a7260a155fda9b2c945f054304717` |

All seven accepted examples are present at this revision. The three earlier
goldens retain their existing bytes and source pin.
