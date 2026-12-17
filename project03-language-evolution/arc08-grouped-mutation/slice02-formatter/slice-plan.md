---
project: project03-language-evolution
arc: arc08-grouped-mutation
status: active
version: "1.0"
---

# Grouped mutation formatter goldens

Deliver reviewed formatter goldens for the two grouped mutation forms.
Preserve compact forms within the configured width and keep clause boundaries
visible in wrapped groups. The pre-feature formatter preserved a hand-written
multi-line example but produced staggered grouping when expanding compact
long input. Use the narrow/default outputs to decide the smallest formatter
adjustment that supplies the agreed layout. The formatter and tests belong to
the same source task branch, following the independently accepted compiler
candidate. The [CC prompt](cc-prompt.md) states the scope and observed checks.

CDC preflight used the release formatter on compact, commented, and narrow
inputs and inspected `render_source_expr_at_limit` in the source formatter.
The formatter must remain source-preserving, with no changes to parsing or
compiler semantics. Independent Luna/high review records
`crc-verification.md` against the exact candidate.

S02 starts at the accepted compiler pin
`14eb713b51593692358bb3108045bfdbcf8b4225`. Source home is
`/private/tmp/lykn-p03-grouped-forms.OUtn68bP/lang` on
`codex/p03-grouped-mutation`. The separate Luna/high contributor arrangement
continues under the Operator's approved Arc08-to-Arc09 run.
