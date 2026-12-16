# Upstream contract closed

The static inventory covers htmx 2.0.11 and SSE 2.2.4 with the downstream application's 2.0.8
control. Independently reviewed evidence records 50 configured core test files,
862 ordinary declarations and one explicit skip. The SSE case index has 28
declarations. Four core support JavaScript files and 68 manual HTML files are a
separate source inventory. All four HC rows are closed at source-accounting
strength. [Independent verification](crc-verification.md)

The initial [source receipt](artifacts/upstream-inventory.md) is preserved.
The final [manifest](artifacts/manifest.md),
[contract catalog](artifacts/api-contract-catalog.md),
[behavior matrix](artifacts/behavior-matrix.md),
[case index](artifacts/case-index.tsv),
[reverse file map](artifacts/test-file-behavior-map.md),
[consumer census](artifacts/downstream-consumer-census.md),
[downstream application oracle crosswalk](artifacts/downstream-consumer-oracles.md) and
[feasibility readback](artifacts/feasibility-decision-readback.md) are the
handoff to Slice02 and the later port. Nested/dynamic assertions and real
browser outcomes remain for their owning proof and implementation arcs.

The published SSE source, script and notice match the checked-in downstream application bytes.
An official repository source is byte-identical and provides the retained
test cases. The registry's reported Git commit was inaccessible in the
official repositories. Release ancestry stays unverified. The exact npm
release remains the execution oracle.

[Slice retrospective](cdc-retrospective.md)
