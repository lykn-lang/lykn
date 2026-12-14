---
project: project11-adt-research
status: active
version: "1.0"
planned-release: null
related: [project03-language-evolution, project07-core-library-research, project08-maintenance, project09-htmx-port]
---

# Lykn ADT research

Establish what Lykn's algebraic data types guarantee today, which guarantees
developers need at module and JavaScript boundaries, and which common operations
would earn an optional standard-library home. Keep the evidence useful even if
implementation is deferred.

## Definition of done

A pinned, reproducible capability matrix reconciles the guides, Lykn Book,
compiler routes and delivered packages. Every relevant deferral has an owner
or an explicit unassigned status. A decision record identifies which contract
changes, documentation fixes and library experiments are worth pursuing, with
evidence, dependencies, compatibility costs and independently reviewable
acceptance criteria. The project can close with research findings and handoffs.

Existing engineering ownership stays with Project03
[Arc04](../project03-language-evolution/arc04-qualified-adts/arc-plan.md)
for local qualified and nominal ADTs, [Arc05](../project03-language-evolution/arc05-binding-semantics-and-hygienic-emission/arc-plan.md)
for shared binding and emission prerequisites, and
[Arc06](../project03-language-evolution/arc06-adt-modules-and-library-integration/arc-plan.md)
for imported identity, selective delivery and integration. Project07 retains
its JSON/YAML research and library deliverables. Project08 owns the bounded
issue #9 regression. Project09 owns htmx's application and delivery checks.

## Roadmap

| Arc | Usable result | Delivery home and inputs | Status |
| --- | --- | --- | --- |
| [01 ADT capability audit](arc01-adt-capability-audit/arc-plan.md) | A release-pinned guide/Book/support matrix, deferral inventory, comparison and concrete reproducers | This arc's evidence, beginning with current 0.6.x and the Book's main branch. Prior Project03, 07, 08 and 09 reports provide their stated scope. | Initial review recorded. Broader route coverage and review remain open. |
| 02 Contract and library decisions | A decision on the level of static assurance Lykn should offer and the minimum optional Option/Result surface, if warranted | A project design record and concrete handoffs to owning arcs. Requires Arc01 evidence and accepted boundary examples from prospective consumers. | Candidate. Detailed planning follows the audit. |

## Execution and authority

The 2026-12-14 request covers diagnosis, comparison and this planning home.
The current record is a coordinator-authored audit with direct local probes.
Independent verification remains open. Subsequent research will use the
default two-contributor verification convention if commissioned. Its scope and
stopping point will be recorded before dispatch. Any source or Book changes,
package implementation, release assignment or publication require a separate
decision. Durable evidence belongs in the owning slice's artifacts.

## Version history

- 2026-12-14 v1.0 — Open the cross-project ADT research home and record the
  current-support audit, backlog reconciliation and standard-library comparison.
