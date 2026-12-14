---
project: project09-htmx-port
arc: arc08-consl
slice: slice05-docs-and-examples
status: planned
planned-release: null
depends-on: [slice01-standard-console-package, slice02-live-host-members, slice03-iterable-log-helpers]
related: [project10-surface-examples, project08-maintenance]
---

# Roll out consl in Lykn documentation and examples

Teach `consl` as the Lykn console vocabulary once the staged package
supports all standard methods, live host extras and both line helpers.
The 2026-12-14 Operator decision covers the guides, Lykn book, new surface
examples, READMEs and related user-facing Lykn snippets. The same decision
starts Slice01; Slice05's implementation begins with its own source pins
and an accepted package. It can run alongside [htmx adoption](../arc-plan.md#slice-04-verification).

## Source homes and coverage

- The assigned Lykn source release/task worktree owns `docs/guides/`,
  `examples/surface/`, root and package READMEs and other maintained
  user-facing snippets. Inspect the selected tree and staged package
  documentation to derive the complete affected population.
- The separate Lykn book repository at `~/lab/lykn/book` owns its chapters
  under `src/` and book READMEs. Its current local baseline is
  `6fefa86`; pin the actual book branch and check its instructions at
  dispatch. Edit source chapters and let the existing book build emit
  the rendered book.
- [Project 10](../../../project10-surface-examples/project-plan.md)
  supplies new surface examples and proposed formatter reference layouts.
  The local source task `codex/project10-surface-examples` and
  [#10's golden plan](../../../project08-maintenance/slice05-formatter-layout/slice-plan.md)
  may differ from the release tree. Reconcile actual status before editing.
  Coordinate golden layout changes with both owners and record exact paths,
  revisions and checksums after the layout review.

Inventory `console:` occurrences in maintained Lykn prose, fenced samples and
programs, plus adjacent runs of log calls and the existing package-resolution
instructions. Record each site's migration or reason it remains a native
host specimen. Source fixtures teaching or testing the existing host API
and quoted historical inputs retain their original meaning. Files moved
between source homes require the current owner and exact pin.

## Migration rules

1. Add one explicit `@lykn/consl` root import per runnable Lykn module and
   use `consl:*` for its console operations. Keep examples runnable from
   their documented checkout or project, including no-network local
   resolution for the repository checks through the actual staged package.
2. Group adjacent runs of two or more equivalent one-value log calls with
   `consl:log-lines`. When one formatter is applied per line, use
   `consl:log-lines-with` with the callable and the ordered inputs.
   A lone log uses `consl:log`.
3. Preserve evaluation and logging order, output, error propagation, execution
   boundaries, argument formatting and native object inspection. In
   particular, building an eager array can move computation before a
   previous log, and a native variadic log is one console entry. Use a
   per-item formatter where it preserves the original sequence. Review
   cases whose grouping would change the teaching point or observable
   behavior, and record the reason for keeping direct calls or an approved
   rewrite.
4. Preserve each example's lesson, attribution, inputs and useful layout.
   Compare any accepted golden changes to the exact prior source, show
   representative layouts to the Operator, and reconcile the #10 oracle
   before handing off revised golden bytes.

## Verification and handoff

Use the accepted installed package from a real `lykn build` and
`lykn dist`. Record consumer imports and the package pin. Run affected
standalone Lykn examples from their usual invocation and compare stdout,
stderr and exits against the previous expectations. Retain one repeatable
check for literal runs, one for unary formatter runs, and one for an
effectful or variadic boundary. Verify runnable documentation through the
native guide/doc gate and `make check` for the changed source checkout.

In the book's own worktree, use its maintained book build and snippet checks
where available. Exercise changed runnable chapters against the same
staged API and verify generated pages by stable chapter anchors and visible
syntax. Review code block imports, prose, rendered links and navigation.
Keep the book and language changes in their respective repositories and
record both source revisions and the accepted package revision together.
The [ledger](ledger.md) defines the slice's exact exit checks.
