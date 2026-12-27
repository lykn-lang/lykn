# S04 · Correction 01 · integrated lint

[Assignment](cc-prompt.md) · [Checks](ledger.md)

The first committed `make check` on 42604b50 stopped at two
`clippy::collapsible_if` diagnostics on Rust 1.97.0. Preserve the log.
In crates/lykn-lang/src/classifier/forms.rs near line 1619 and
crates/lykn-lang/src/expander/pass2.rs near line 306, combine each
pair of nested guards into a let-chain while preserving short-circuit
evaluation, early return and span. Format only the changed expressions.
Do not suppress lints or change diagnostics. Run all-target workspace
Clippy with all features and warnings denied, plus formatting. CDC
independently inspects the two sites. Lead owns pinning, all full
gates, and a fresh reader replay. All assignment restrictions apply.
