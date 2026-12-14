# Arc01 verification ledger

| ID | Criterion | Evidence or acceptance | Status |
| --- | --- | --- | --- |
| AC-01 | The guides and Book claims are mapped to executable behavior | Current guide and Book pins plus positive and negative native/public probes. | [Initial report](slice01-current-support/artifacts/current-support.md); [focused exhaustiveness independently reproduced](slice02-exhaustiveness-audit/cdc-verification.md). Full initial-scope independent review remains open. |
| AC-02 | Deferred work has a correct current disposition and destination | Cross-check named arcs, originating decisions, backlog entries and newer release receipts. | [Initial inventory](slice01-current-support/artifacts/deferred-work.md), review open. |
| AC-03 | The comparison distinguishes language semantics, libraries and host boundaries | Primary technical references and a candidate optional API with explicit dependencies and open decisions. | [Initial comparison](slice01-current-support/artifacts/language-comparison.md), design acceptance open. |
| AC-04 | The evidence covers published routes with visible denominators | Extend position and pattern coverage, verify browser/embedded/package surfaces and review composition. | [Slice02 focused exhaustiveness](slice02-exhaustiveness-audit/cdc-verification.md) reproduced: native 23 check/23 compile/17 runtimes, each API 23, actual browser 23, cold macro four. Broader census and arc composition remain open. |
