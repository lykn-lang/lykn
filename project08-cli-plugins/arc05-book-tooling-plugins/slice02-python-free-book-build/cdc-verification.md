# S02 independent review — initial native candidate

2026-12-12, CDC `/root/cdc_arc05`, requested OpenAI Sol6.1/high, independent
of CC Luna6/high `/root/cdc_arc05/cc_book_arc05`. Initial assignment cc-prompt.md,
candidate `9636d8262c755ee0c277ea498a00594565c37fba` on clean
codex/book-cli-plugins. Requested configuration is not backend attestation.
Current verdict: **NOT ACCEPTED**, corrective assignment required and real
normal HTML/EPUB remains blocked by existing badge DNS under the ordinary
environment. No Python execution or workaround.

## Inspected and independently reproduced

CDC read full lib.rs/main.rs/protocol.rs/manifest/lock/tool README, exact
Make/book.toml/ignore/root README/static workflow delta and original Python
specification at18f (190/86lines), eight source-backed oracles and CC execution.
All13 committed paths are within scope; chapter18 unchanged. Root preserved
native candidate9636 via scoped commit and both trailers, no source acceptance.

Independent `make test-build` exit0 at the returned identical source candidate:
fmt check, all-target clippy -Dwarnings,14 integration tests passed0failed,
0 unit tests in lib/main and0 doctests. Exact eight original behavior cases map
to real tests, including actual source cover and attribution, not fabricated
fixtures. Unknown nested metadata/large numeric values, items precedence,
sections legacy shape, strict process args/streams and selected-shape failures
are discriminating. Rust code has no unsafe/async/additional script interpreter.
Private application lib errors are named; main's terminal parse diagnostic
String is not an exported library API. CLI args_os is transported into clap,
not used as an ad hoc flag parser.

Root's narrow absolute-chapter boundary was also independently run through the
actual native binary: input chapter `/README.md` with
`![Cover](images/cover-large.png)` returns unchanged content/book-only JSON and
exit0. Code explicitly retains absolute markers in POSIX parent/normalization;
it does not accidentally turn /images target into relative images. Existing
leading../backslash/title/exclusion/nested/unknown-field cases pass.

Active Make/book.toml/workflow route is native Cargo; original Python paths are
deleted. Direct source inspection and scoped active-route scan find no Python
execution hook. Static workflow changes only replace setup-python with Rust
component readiness; triggers, permissions, release/deploy steps are unchanged.
Target ignore is anchored; book/target output is owned and ignored. Git diff
check0 and clean committed source. Language08/bina88fce remains frozen.

CC's initial fmt1,13/14 test101(backslash fixture encoding), native rerun14/0,
Clippy collapsible-if2, corrected gates and final post-retirement14/0 are
preserved in artifacts/execution.md. These are self-review attempts inside
initial assignment, not formal CDC corrections. CC pre-edit readback/Rust11
order is recorded before authoring, unlike S01's earlier timing gaps. CDC's
own late guide-section-tail qualification remains in slice-plan; no retroclaim.

## Findings and next exact work

**R01, correctness-grade, lib.rs run_preprocessor:** write_all is followed by
Ok without writer.flush. Buffered stdout can defer an OS write error to the
flush that occurs after this result is returned; the promised output-error
propagation does not cover that completion. Existing BrokenWriter only tests
write failure. Add explicit fallible flush before success and one focused
flush-failing writer control: write accepts all bytes, flush returns Error;
the existing function incorrectly returns Ok before correction. Preserve
parse/shape-before-output and no transactional-stdout overclaim.

**P01, polish, tool README:** qualify the actual tested Rust/Cargo1.100.1
toolchain rather than leaving “Rust2024 support” to imply an unverified minimum
for let-chain/dependency compatibility. No invented MSRV or toolchain update.

The normal mdBook attempt ran the native preprocessor, then exited101 because
mdbook-epub could not resolve
https://i.creativecommons.org/l/by-sa/4.0/88x31.png and could not open its missing
downloaded file. Partial owned book/epub/Lykn.epub is0bytes; no HTML. It does
not establish rendered cover/navigation or a valid archive. Root will perform
the exact normal `mdbook build -d book` through authorized environment escalation
after corrected immutable source is independently reviewed. No badge source
edit, broader grants, disabled preprocessor, Python or HTML-only substitute.

## Initial row walk

| Row | Initial review disposition | Evidence |
|---|---|---|
| S02-01 | done | Reconciled actual private crate/three direct pins/generated lock/13paths/frozen08. |
| S02-02 | done | Reproduced14-test source policy and actual absolute-root negative; full code/old spec reviewed. |
| S02-03 | done | Reproduced process JSON fixtures/unknown numeric preservation and inspected Value traversal. |
| S02-04 | open | Actual usage/input/status tests pass; R01 buffered flush error remains. |
| S02-05 | done | Reproduced all original-eight native mappings and actual source-based checks. |
| S02-06 | open | Native Make passes; normal standalone build not completed due actual DNS. |
| S02-07 | open | No valid normal HTML/EPUB output to inspect yet. |
| S02-08 | open | Retirement/static workflow verified, but final normal build must complete. |
| S02-09 | open | This review/row walk preserves scope; canonical close/retrospective depend on accepted delivery. |

Four done/five open. S02 correction01 is bounded to R01/P01 plus affected native
gates; retain original source/policy/JSON/8-oracle evidence where unchanged.
Required final Make and normal render still run at corrected candidate. S01's
four chapter findings/correction budget and all eight arc rows remain pending.
