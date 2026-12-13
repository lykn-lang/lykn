# CDC retrospective

2026-12-13. Issue #11 began with a failed two-file source import on
`64161801` and finished with the locally verified candidate `4e9cefec`.
This records what the three contributor contexts observed in the
[reproduction record](artifacts/reproduction-and-verification.md) and
[independent review](cdc-verification.md).

- The original `.lykn` specimen and the same code with `./b.js` exposed
  the gap before implementation. A pre-existing warm
  build from the baseline then distinguished cache recovery from a fresh
  build alone.
- Coordinator review found valid object-property and switch-case examples
  whose structural forms resemble imports. The implementer moved the
  resolver to the compiler's actual module operand sites and kept the
  public writer's thread-safety traits. These controls are useful when
  reviewing future transformations over intermediate forms.
- The independent reviewer found a nested declared member bypass after
  the first candidate, then a macro staging route that could copy obsolete
  build output without compiling first. The initial design used directory
  containment as a proxy for workspace ownership.
  The corrective assignments made that distinction executable for runtime
  and macro staging. Checking each real stage producer earlier would
  expose this class sooner. The cost is a small number of extra
  end-to-end witnesses when the routes genuinely differ.
- The full gate caught an established fixture that intentionally supplied
  two dialect entrypoints. Their output stems were incidental to the test.
  narrowed test repair preserved both entrypoints. The scaffold path issue
  was environmental and reproduced independently of the implementation.
  The space-free reproduction gave the required full-gate result without
  modifying project configuration.

For future package-routing slices, the coordinator should map the
production build, runtime and staging paths first, including stages that
reuse existing output. Prefer a real route-specific control when a
canonical source path and a relative artifact path carry different
ownership information. Evidence from this slice supports that prompting
change. Later slices can measure preparation and review costs.
The general legacy orphan output finding remains owned by Project 08.
