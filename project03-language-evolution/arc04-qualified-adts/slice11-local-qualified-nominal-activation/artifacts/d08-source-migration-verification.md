# Slice 11 D08 private source corpus receipt

## Commit and scope

- Compiler worktree: `codex/s11-local-qualified-adt`, parent `ce45825269290288f3f117d3f568bdff4b4f7753`.
- Local commit: `46c47dd6` — `Migrate local ADT source corpus`.
- Exactly 15 authorized paths: `README.md`, `skills/lykn/SKILL.md`, `docs/guides/{00-lykn-surface-forms,01-core-idioms,02-api-design,03-error-handling,04-values-references,05-type-discipline,10-project-structure,11-documentation}.md`, and `examples/surface/{data-types,geometry-and-units,guessing-game,showcase,threading}.lykn`.
- No emitter, bridge, public export/runtime ABI, fixture, Book, or planning changes. The `adt-exported-fields.lykn` inline-export fixture remains the compatibility control. The qualified-inline pattern remains intentionally rejected. S12 owns any nominal export activation; the known D06 `Outcome:Accepted` binding/export leak is not activated globally by this source migration.

## Source migration

- Migrated local ADT producers, patterns, guarded patterns, direct matches, `if-let`, and `when-let` in the five named examples to owner-qualified constructors/patterns.
- Added a local `Option` family and changed `Result:Ok` to a named `:Option` payload in `data-types.lykn`; retained explicit open-value fallback branches.
- Preserved threading's ordinary nil-checked `if-let` example and existing non-ADT threading material.
- Rewrote the in-scope user guidance with local owner/case semantics, qualified `Option` and `Result` examples, zero-case value usage, and the local/public boundary. `docs/guides/10-project-structure.md` explicitly limits its exported declaration example to compatibility syntax and does not claim public JS/TS nominal case ABI or cross-module owner identity.

## Artifact disposition

`examples/surface/showcase.js` remains a tracked, stale historical compiled artifact. It has no tracked references beyond its matching `showcase.lykn` source filename; `examples/surface/browser.html` instead loads the browser bundle and contains inline Lykn. Running the real CLI compiler on the migrated `showcase.lykn` produces a new 105-line owner-token output, while the tracked artifact is a 47-line older flat output. No active consumer or normal generation target for the tracked JS was found, so it was deliberately left unchanged. No tracked files were added or deleted.

## Verification

Using the assigned actual optimized D06 binary and actual Deno 2.9.6 with the provided cache:

- `lykn check` passed all five examples (20, 7, 6, 14, and 29 top-level forms respectively).
- Focused docs gate over the ten changed Markdown files: 320 passed, 0 failed, 9 skipped.
- Real cached execution passed for data-types, geometry-and-units, guessing-game, and showcase with expected outputs.
- `threading.lykn` still fails before its ADT examples at the pre-existing `str:trim` expansion (`ReferenceError: str is not defined`). Its ADT section was separately checked and run against the real compiler on the source excerpt; it passed and emitted the expected found/not-found, name/nil, and Option logs.
- Representative stripped-assertion execution of data-types and geometry passed on the scratch composition; outputs matched checked execution.
- `git diff --check` passed before commit.

This verifies D08's source-only leg against D06. Latest upstream has since advanced to `90c0a9a6`; the parent task is composing the source delta with that upstream and owns overlay verification. The independently open D06 browser bundle-size gate remains 84,362 gzip bytes against the 81,920 budget, and is outside this source migration.
