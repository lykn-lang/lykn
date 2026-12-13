# Implement the data and collections batch

Read this assignment, the sibling slice plan and ledger, and source
`AGENTS.md` in full. Read the data/collections rows and no-infrastructure rule
in the Project 10 plan and source inventory. Read the four complete LFE
originals `examples/simple-erl-exercises.lfe`, `guessing-game.lfe`,
`guessing-game2.lfe` and `ets-demo.lfe` at
`0aa820e93bb592a821fe0a50b1db7e8926e56b30` in `~/lab/lfe/lfe`. Preserve
copyright, applicable notice, origin path and pin, with a concise note
about each adaptation. Read source `skills/lykn/SKILL.md` recommendations
and the applicable sections of `docs/guides/09-anti-patterns.md` on idioms,
types and state, `00-lykn-surface-forms.md` on functions, types and matching,
and `08-performance.md` on native Map. Inspect the accepted starter sources
for layout.

Own only four new files under `examples/surface/` in the existing managed
`lykn-project10-surface-examples/lang` worktree, branch
`codex/project10-surface-examples`, at
`256a11fa993d11cf66654225fadef647913f4241`. Check actual branch and clean
scope first. Preserve prior goldens, all other source and planning files.
Use hand-authored Lykn, existing surface forms and built-in JavaScript
APIs. Include a one-line invocation in each file's comments so a reader
can run it from the repo root. No new dependencies, runtime, service,
compatibility layer, compiler/formatter features or test infrastructure.
Document a discard if an example truly requires infrastructure. No
mocks or fake harnesses. Use Lykn for authored helper, orchestration,
validation, evidence-processing, JSON or command-construction logic.
Use native shell only for direct commands and simple lifecycle. No Python
execution, Git identity changes, external actions or golden adoption.

## Four runnable specimens

- `geometry-and-units.lykn` ports tagged temperature conversions and shape
  perimeters from the sequential exercises. Prefer small local ADTs and
  pure typed functions with match arms. Celsius to Fahrenheit is
  `32 + c * 9 / 5`; Fahrenheit to Celsius is `(f - 32) * 5 / 9`. The
  source names of the two helpers are reversed in effect. Circle
  circumference is `2 * pi * radius`; explain the deliberate correction.
  Demo output is one JSON object with keys in this order and exact values
  `{"fahrenheit":32,"celsius":0,"square":12,"circle":6.283185307179586,"triangle":12}`.
  Use 0 Celsius, 32 Fahrenheit, square side 3, circle radius 1, triangle
  sides 3, 4 and 5. Keep local constructor and match layout readable.
- `collection-folds.lykn` ports min/max via a native array reduction using
  the first value as the seed, plus the source's compact Swedish date
  from explicit year/month/day inputs. An empty collection gives null.
  Demonstrate `[-2,9]` from `[5,-2,9,2]`, `[7,7]` from a singleton, null
  from empty, and `"240207"` from `2024,2,7`. Print one JSON object
  `{"range":[-2,9],"single":[7,7],"empty":null,"date":"240207"}`.
  Use ordinary number operations and string padding. Avoid relying on
  current time, timezone or an external calendar.
- `guessing-game.lykn` combines both origins in a pure tagged high/low/
  correct decision with a bounded scripted transcript. For answer 7,
  use guesses `[10,1,5,7,2]`; stop recording after the correct guess.
  Print exactly one JSON array `["too high","too low","too low","correct"]`.
  Keep the terminal case visible in the control flow. Preserve the
  record/status lesson while translating the source's interactive and
  process-driven examples to a deterministic script. No new game engine.
- `in-memory-record-queries.lykn` adapts ETS record filtering and
  projection to a real built-in Map keyed by name. Use Paris entries
  Jean (waiter), Gerard (driver), Claude (painter), Yves (waiter), in that
  order, and at least one extra-city row, such as John in London. Project
  names and jobs and compare all results with the non-painter query.
  Print exactly
  `{"paris":[["Jean","waiter"],["Gerard","driver"],["Claude","painter"],["Yves","waiter"]],"nonPainters":[["Jean","waiter"],["Gerard","driver"],["Yves","waiter"]],"absent":[]}`.
  Choose a city absent from the fixture for the third query. This models
  collection filtering and projection using ordinary arrays, with an
  actual Map lookup or iteration as the source. No ETS emulation.

## Verify and return

Use the real release CLI at
`/private/tmp/lykn-p10-starter.Tzl6i6ac/candidate-clean/target/release/lykn`,
built from unchanged compiler code at the prior pin, and Deno 2.9.6 from
`/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime` on PATH.
Use a private DENO_DIR. Run actual `lykn check`, `lykn lint` and
`lykn run examples/surface/FILE.lykn` per file and compare the exact
observations above. Preview the baseline `lykn fmt` in stdout mode and
preserve source bytes. Report representative formatting differences.
CDC runs the full repository gate, and a separate reviewer independently
runs the focused checks at the exact commit. Do not introduce fixture
files when the deterministic demos already exercise the behavior.

Run `git diff --check`. Make the local commit of exactly the four authorized
files with the two contiguous repository trailers. Return the SHA promptly
with the command/exit evidence, open findings, candidate scope, and a
DC-01–04 row walk. The Operator layout disposition stays pending.
