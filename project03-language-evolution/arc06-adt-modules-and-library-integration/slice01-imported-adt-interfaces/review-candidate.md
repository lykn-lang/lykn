# Private review candidate · December 22, 2026

Use compiler `c4e40516` and Book `4f85bf6` on the dedicated
[assignment branches](../arc-plan.md). Baselines are the promoted C2
heads `5ddf0e40` and `b89c3c2`. Independent review is pending.

## Scope

* Luna 6 High CC owns native graph analysis, emission and declarations.
  A separate Luna context owns the Public reader, browser integration,
  tests and embedded mirrors. The coordinator owns the CLI local
  resolver, CLI tests, Book, guides and integration. Final review also
  replaced the approximate Rust check for identifier characters with
  the already locked ICU ID_Start and ID_Continue properties. Cargo
  gained a direct edge to the existing version, with no new package.
* The CLI checks one strict entry against supplied v1 data and verifies
  each relative local .js or .mjs dependency with adjacent .lykn and any
  generated .d.ts. It preserves queries, fragments and exact source routes.
  It compares the complete dependency against reproducible checked or
  stripped output. V1 describes nominal identity in both modes and does
  not assert which guard ran or establish helper trust. M1 must separately
  bind mode, profile, actual package resolution and producer receipts.
* Use the explicit type export. Inline compatibility syntax and ordinary
  value exports alone cannot claim the generated type ABI. Alias imports
  and actual forwarding retain the defining instance. Guarding a nested
  ADT field needs an accessible token. Keep private definitions private,
  and diagnose a guard that cannot check one. No implicit graph discovery.
* Native direct case reads preserve the qualifier. Public uses the
  namespace facade. S02 retains the separate comparative evaluation.
  No layout choice follows from these results.

## Early observations

The first CLI test observed unknown imported owners and a missing barrel
declaration. Once those passed, a real TypeScript consumer still failed
with TS2339 and TS2749. Pointing Deno from both import and reexport edges
to the producer declaration resolved both. The product test now checks
the generated result, including negative TypeScript controls. The Book
fence without a graph deliberately exercises the diagnostic. A separate
extracted graph run checks the same text positively and changes only the
case spelling as a negative control.

The native development run had restricted Deno subprocesses and lexical
regressions. The first integration check reached unfinished formatting.
Another detected a stale binary after subsequent edits. Repeat on the
fixed commit with a fresh release build before crediting any gate.
The Public implementation also needed a correction to preserve authored
ESM evaluation order and a guard diagnostic for unavailable tokens.

## Browser policy

The pinned Deno 2.7.7 gate measured 110,086 bytes on C2. The first reader
preview measured 113,075 bytes. Later stages measured 113,253, 113,925
and 114,016 bytes. Each exceeded the 110,592-byte cap. The Operator
approved a temporary 112 KiB cap if necessary. The same measurement
at 114,016 bytes now passes the 114,688-byte hard gate with 672 bytes
left. Keep measurement and baseline unchanged. No further increase is
implied by this approval.

Independent Sol 6.1 High CDC froze 32 scenario families before testing.
Original cohort SHA-256
`4c02320d59447917b7dd72a15e00998b3976fad55719c52474e76b6a36a12445`.
Preserve C26's distinction between nominal evidence and proof of
checked construction, and apply the approved hard cap to C32.
Track the actual disposition in the [ledger](ledger.md).
