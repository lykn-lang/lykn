# S02b refinement 01 · all reader-generated prefix containers

This is the first preserved refinement of [the initial assignment](cc-prompt.md),
issued during initial implementation, before a frozen candidate. Execute it
and return evidence to Sol CDC. It records the lead's explicit scope extension
within Duncan's general reader repair; it is not a failed-candidate correction.
The five-pass correction limit remains in force.

Source remains the dedicated constructor worktree/branch at baseline
`2400fa8b`. All original plans, RI-01–04, role matrix and operational
constraints remain binding. Lead owns Git and ledgers. Do not stage or commit.

Lead reproduced another instance of the same synthetic-head defect:
`(type Signal :constructors 'Ready)` introduces `quote` and `Ready`.
Native also accepts quasiquote, unquote and unquote-splicing prefix containers
as the required structural list. Extend the container-origin distinction to
all four reader prefixes, together with `#a` and `#o`. Mark only the generated
container. Explicit ordinary `(quote Ready)` and equivalent names/lists remain
ordinary syntax. Quoted data, real quasiquote/unquote/splice and existing
macro behavior remain valid in their proper roles.

Native additionally accepts `#a #o()` as a reader literal, while Public
rejects it. The reader's own required grouping after `#a` / `#o` must require
ordinary parenthesised syntax grouping, rather than any already generated
list container. Include prefix and nested-literal attempts plus genuine nested
values inside the correct outer parentheses. Use the origin distinction;
do not add source-coordinate guessing or name bans.

Read this prompt and the updated
[design matrix](artifacts/reader-intent-design.md) fully before affected edits;
give a brief readback. Lead baseline evidence is under
`target/a22-s02b-lead/prefix` and `target/a22-s02b-lead/data/roles/inputs`.
Add paired direct, template, unquote and newly generated list controls,
transport/serialization checks and empty cases. Preserve actual data and
value equality; keep origin out of emitted runtime values. No head-only origin
carrier is acceptable because fresh lists may reuse extracted head atoms.

No Python execution is permitted. All authored research/adaptation helpers
remain Lykn-only, bounded to reviewed paths, unshipped; no Ruby, Fennel,
handwritten JS helpers, Node or dependencies. Existing product languages
remain allowed. Keep evidence in `target/a22-s02b-cc`; Cargo uses the existing
`target/a22-cc` cache with incremental off and dev/test debug 0, with serialized
build slots. No broad S03/S04 work. Preserve failures, commands, denominators,
API consequences and the exact frozen candidate identity on return.
