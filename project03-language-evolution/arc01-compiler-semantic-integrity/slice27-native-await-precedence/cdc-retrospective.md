# CDC retrospective for native await precedence

The accepted revision is `be18fd34`. This assessment covers the
released baseline, shared fixture freeze, contributor handoff
and independent canonical and runtime gates. The exact reviewer
and execution records are included with the [closing report](closing-report.md).

The strongest discriminator was the value consumed after await.
A successful compile and process exit on the original release
still returned unresolved promises for a conditional operand.
The minimized baseline led directly to a writer repair using
the existing expression context. The six shared fixture families
covered the surrounding expression and operand in both directions.
The independent replays included the original S14 witness without
changing its conditional or its expected values.

Two witness-authoring problems were retained. The first root
member-call probe requested an unsupported raw method spelling.
A valid computed-member call retained the receiver discriminator.
The first independent bound-head probe ended a return-typed function
with a statement-only let. A narrowed bound-head case kept the
prospective result. In that exploration, public and browser
emission also exposed a genuine scoped-let await defect on the
prior release, independent of the native writer change. The
separate minimal Source and four successful native/kernel-writer
comparisons are preserved.

The generator-specific cold transport suite retained its existing
fixtures and staging assertions. New await parity checks belong
to the shared async-expression suite and the independent actual
route replays. This avoids using filename prefixes as semantic
test routing. Canonical populations and observed cold denominators
are recorded, with no inferred coverage from exit status alone.

This slice supplies evidence for the native writer change.
The [scoped-let finding](../../BACKLOG.md#await-inside-scoped-let-on-the-public-source-routes--2026-12-17)
has a concrete independent replay and remains open for its own
repair. No broader methodology change is proposed from this slice.
