# Slice 11 migration preflight

2026-12-17. Exact live tips from read-only Git remote queries were compiler
`d91e3ba6443bb05c9a5d5d31a18b7a6510bc5b57`, Book
`a3da36ad895aeb5d51cbb3e336c77e483fc47b3f` and planning
`71c25e534fb59e56da24ec26efe659024fefb613`. Work began on private compiler
`ce45825269290288f3f117d3f568bdff4b4f7753` and Book
`ff5d438984111d050e67e5e2c6b513618538a6d6`. Local planning was
`7d078e0134f05737420fc013fd5c6422dbf1883b`. Other work was present on
planning and remained outside the Slice 11 pathspec.

The real Lykn source census consumed all 334 tracked source paths at the
live compiler revision, with zero direct or nested literal parse errors.
The Book census found 383 Markdown files and 483 CLI-selected Lisp headers
live, with 484 on the D06 private Book. They are headers across the tracked
Markdown population. The actual full private D06 Book doctest invocation
`lykn test --docs src --fence lisp` passed 465 tests with zero failures.

## Independent scope findings

**The browser compiler is over its size cap before migration.** The real
DD-37 gate with the documented Deno 2.7.7 and frozen dependencies measures
historical source at 27,906 gzip bytes, current upstream at 79,132, rebased
D05 at 82,770 and private D06 at 84,362. The cap is 81,920. D06 exceeds it
by 2,442 bytes. The independent review has exact commands and supported
limits. The same macOS arm64 runner recorded the same figures under Deno
2.9.6. This holds the browser budget condition of LQ-05. It does not
prevent private example and lesson authoring.

**A legacy local declaration can supply actual exports.** The exact
native, Public Source and in-browser compiler routes accepted a local type
that had a qualified use and later exported its cases using `exports`.
The emitted JavaScript dropped the flat declarations and kept the export
list. Real Deno rejected an undefined ESM export. The pristine flat
producer without a qualified use worked. An ordinary function sharing a
case spelling retained its valid export, including through macro emission.
The privacy decision for final activation needs resolved export provenance
plus S12 compatibility evidence. A name intersection would conflate
distinct bindings.

## Real composition proof

CDC exported the live compiler and Book revisions with `git archive` and
checked the exact D06 patches using `git apply --check`; both succeeded.
Applying the compiler delta in a temporary indexed repository produced
tree `20919d2bd1f633def42c598abe87698305632574`. The optimized initial
binary SHA-256 was
`bf44a8759e6509ba2a9b77634115528739782da3bc778c7c6c69072093590149`.
The actual native build and `lykn build` / `lykn dist` passed, including
real htmx package build and staged JS, DTS and manifests. No task branch was
rebased or integrated. The temporary index snapshot is confined to scratch.

The selected nested-pattern migration witness uses `:Choice` for the
payload of a declared `Reply` case. It uses both nested fielded and zero
cases and checks an `if-let` foreign-owner false branch, an ordinary nil
binding, and a qualified `when-let` success. Native checked, stripped,
Public and browser Source printed `41`, `missing`, `offline`,
`foreign`, `Alice`, `42` in that order. The composed native compiler
also printed those lines. A genuine annotation-only source with no
qualified case use still printed `accepted` for a plain tagged value.
That remains direct evidence of the temporary bridge.

The original geometry and guessing examples ran successfully on the
composed compiler. The original data types example failed with
`Some is not defined`. The original showcase printed its first two
labels and failed with `Point is not a function`. The original
threading example failed before the ADT section with `str is not defined`.
Keep the unrelated input defect distinct from the migrated ADT section.

No Python or promotion. The census prepared the private migration;
Slice 11's final activation, budget, Book edition acceptance and S12
composition remain open.
