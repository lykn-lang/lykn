# Delivery 08 — Migrate source examples and the paired Lykn Book

2026-12-17. Project 03, Arc 04, Slice 11. Predecessor:
[Delivery 07](cc-prompt-iteration07.md). This is CC implementation work.
Luna 6 High owns each distinct private source worktree. Sol 6.1 High
reviews independently. Operator-approved endpoints remain private
commits and local evidence. Promotion remains on hold.

## Intake and ownership

Read this prompt, [plan](slice-plan.md), [ledger](ledger.md) and your
repository AGENTS in full. Read your D07 receipt before editing and the
S01 “Source forms, binding resolution, and diagnostics” and “Runtime
representation, match guards, and mutation” sections. Read repository
`skills/lykn/SKILL.md` and the applicable guides covering type and
pattern syntax, error handling, module boundaries and tests. The Book
leg reads [Book delivery](artifacts/book-delivery.md) and
[Book boundary dispositions](artifacts/book-boundary-disposition.md)
in full. The source leg reads [parsed source census](artifacts/parsed-source-census.md)
and the D07 source and private-compatibility rows. Record loaded extents,
readback, changed paths, pin and executed gates in your scratch receipt.
No Python authoring or execution. Use real Lykn for newly authored
verification helpers and real compilers, runtimes, fixtures and sources
for evidence. No mocks or replacement implementations.

Compiler private parent is `ce45825269290288f3f117d3f568bdff4b4f7753`
on `codex/s11-local-qualified-adt` in the existing S11 compiler
worktree. Book private parent is
`ff5d438984111d050e67e5e2c6b513618538a6d6` on
`codex/s11-local-qualified-book` in the existing S11 Book worktree.
The independently checked live inputs are compiler `d91e3ba6` and
Book `a3da36a`. Commits stay on those private branches from the known
parents. The CDC separately composes patch content on scratch copies
of the two live tips. Author and commit only owned files (explicit path
lists and the repository coauthor trailers). Do not rebase either
branch, publish, push, merge or trigger remote CI.

## Source corpus leg

Migrate only real owned Source consumers and their adjacent claims from
the D07 inventory. Production examples are `examples/surface/` files
`data-types.lykn`, `geometry-and-units.lykn`, `guessing-game.lykn`,
`showcase.lykn`, and `threading.lykn`. Rewrite the affected snippets
and prose in `README.md`, `skills/lykn/SKILL.md` and
`docs/guides/` files 00, 01, 02, 03, 04, 05, 10 and 11. Preserve any
intentional legacy public export example as explicitly scoped
compatibility, or use a normal structural record boundary if it is
only teaching data crossing modules. Keep raw/kernel examples and
plain-object patterns structural. Use qualification in calls,
detached fielded function references and patterns. Write a zero case
as a value and the canonical bare qualified case in an arm. Do not
qualify declaration member names. Retain substantive teaching and
program outputs. A tracked generated file changes only if evidence
shows an active corresponding source and the real normal generation
step supports it. Record stale artifacts separately.

Use an explicit private Option family where the example assumed
runtime Some/None, and explicit Result with a named Option payload
where data-types tests a nested Option pattern; a raw :any field does
not establish its nested owner. Keep direct open-parameter fallbacks.
Preserve the geometry/calculation and guessing termination behavior,
showcase's open fallback, and threading's nullable branch and
ordinary nil-binding control. Run the five actual examples and
record exact output or an existing unrelated failure, along with
native strict check, checked/stripped representative execution and
the actual documentation gate for changed source docs. Do not
change the emitter, inherited compatibility tests, raw/lax or public
JS/DTS ABI as part of this authoring pass. Record bridge blockers
and exact owning tests for the follow-on compiler pass.

## Book leg

Use the Book D07 site list and paired delivery map. Migrate affected
reader-facing examples and the actual surrounding claims with minimal
scope. Keep Chapter 10 §§10.2–10.4's accepted semantics, bring
§§10.1 and 10.5–10.8 into the same local-owner story, and teach the
Chapter 14 §3 reconstruction as an executable program. Show that
decoded/enumerable data of the same shape falls through a qualified
pattern. Validate the plain fields and reconstruct through the local
constructor in the same program. Retain explicit open fallback and
the native proof and guarded-row scope in §10.7. In Chapter 13 keep
the plain nil and structural controls, and show qualified success,
false/foreign-owner fallthrough, and `when-let`. Update matrix prose
in Chapter 33 §§4,6 to actual checked-route scope. Correct explicit
or implicit prelude claims in the census. Preserve continuation and
negative tests such as Chapter 29 §6.

Follow the existing Ch36/37 design decisions. Ch36 document.lykn
contains the private Block type, parser and renderer, exporting
only a normal string rendering function. Update the project map,
CLI-local Result, test/diagram references and coverage language as
needed. Ch37 storage owns ShortUrl; transport and persistence use
plain records and explicit field validation. Keep the actual wire
keys, route fallback and project layout. Verify relevant assembled
finite examples through genuine execution, including real in-memory
Deno KV for the storage boundary. Keep the D02 Chapter 38 structural
producer/consumer and unrelated source/tool draft unchanged. Mark
partial multi-page excerpts and environmental prerequisites as such,
while retaining real runnable tests where appropriate.

Run the real Lykn Book fence checks on changed files. Report separate
native strict/strip/diagnostic runs and Public/browser output for
representative full programs. Do not label a compile or skip as
runtime evidence. Compare any failures to exact D06 before changing
an example; route unrelated failures instead of editing around them.
Run the configured HTML and EPUB plus `make test-build` and preserve
locations and exact exit/output for CDC review.

## Joined acceptance

Return each private commit, exact author checks and scope changes to
CDC. CDC checks D07 classification, validates the pair against
latest-pinned upstream composition and records verified gates.
The qualifier-use bridge still needs audited removal. Public export
and declarations stay with S12. The real DD-37 budget already fails
on D06 under the available runtime; keep that evidence and the final
LQ-05 release gate open while the migration advances. Do not weaken
the budget or conflate this known failure with migration outcomes.
