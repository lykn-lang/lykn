# CDC verification — compiler freshness

Current verdict: S02c independently verified and accepted, five of five rows
met on `9c69bcb9c775ab3b31710f8b7b5aeb2d65682799`. Source home is
`lang/.worktrees/p21-compiler-freshness`, branch `codex/p21-compiler-freshness`,
from `c69dbae3` with exactly the nine named source paths. This is slice acceptance;
lead retains integration and publication ownership.

Sol 6.1 High CDC reviewed Luna 6 High CC's implementation independently under
the lead's architecture, Git and full-gate ownership. CDC did not implement
product code or tests. [Assignment](cc-prompt.md), [CC evidence](artifacts/cc-execution.md)
and [independent observations](artifacts/cdc-observations.md) retain the contract
and failed attempts.

The nine paths are Makefile, Cargo.lock, crates/lykn-lang/Cargo.toml,
crates/lykn-lang/build.rs, build_support.rs, build_refresh.rs,
crates/lykn-lang/src/expander/embedded.rs,
crates/lykn-cli/tests/macro_dependencies.rs and
test/forms/abrupt-tail_test.lykn. The lead reports final checksums match its
`target/p21-fresh-lead/input.sha256`. CDC's final embedded/build-script hashes
are `46e3c094…` and `dad99f6e…`; full hashes are in CDC observations.

## Source review

Workspace builds compare complete canonical and embedded file sets and bytes
before embedding. Cargo watches both directories, so changes, additions and
removals rerun the check. The diagnostic identifies the first relative path and
an explicit refresh command. No build silently updates tracked source. The
packaged crate has no outside workspace-source prerequisite.

The refresh entry point reads and validates both trees before mutation, refuses
an empty canonical tree and symlinks, removes only obsolete individual files,
and copies changed files. It does not recursively delete directories. The build
support entry-point split avoids warning suppression.

Build-time SHA-256 uses sorted relative paths and bytes with separate length
frames. The existing locked dependency is reused. The digest remains private;
the pre-existing public version constant and materialization API remain.
Distinct payloads receive distinct version/content directories. Runtime keeps
the existing file lock and completion sentinel, compares all embedded files,
and repairs only missing/damaged owned files. Sentinel removal precedes repair,
so interrupted repair is retried. Unrelated siblings survive. User/system cache
base aliases are accepted; checks protect Lykn-owned descendants. General cache
cleanup and new flags remain outside scope.

The two test consumers preserve their real execution checks and reject ambiguous
cache selection. M6 now compares the entire payload instead of a partial list.
The first helper revision incorrectly rejected an intentional legacy sibling;
that failure and correction are retained. No blocking source finding remains
from this review.

## Verification and row disposition

CDC independently reproduced 5/5 embedded tests on final guard-corrected source,
1/1 M6 standalone/full-tree/Public test, and cold/warm real macro compilation
through macOS `/tmp`, with output `42` and byte comparisons. CC reproduced
14/14 macro tests and 8/8 abrupt-tail tests, strict workspace Clippy, formatting
and diff checks. Counts overlap; they are not additive unique-test totals.

Lead reports final-checksum-matched A/B/A and parallel same-version CLIs, all
47 files per instance, a compiler-sensitive reject/42 witness, damaged/missing
recovery, `/tmp`, parity negatives, refresh and offline locked package verification.
CDC read the durable [lead replay](artifacts/lead-replay.md) and reconciled its
positive and negative controls, complete 47-file comparisons and offline
130-file package verification. Lead reported final full make check on the
checksum-matched input: **2,443 Rust tests in 69 groups, zero ignored/filtered;
1,967 suite tests with 121 steps; 501 documentation tests**. Post-commit citations
passed 66 documents with the unchanged 601 historical census. CDC inspected the
named commit's exact nine-path scope and confirmed clean source status; no
implementation delta separates the reviewed/tested tree from that commit.
Ten warm trials had medians 57.68 ms old / 58.23 ms new under build load; neither
that comparison nor CDC's single samples establish statistical significance.

| Row | Current disposition |
| --- | --- |
| CF-01 | Met: source review, direct Cargo/Make negatives, explicit refresh and unchanged-source controls. |
| CF-02 | Met: content identity review and lead A/B/A, concurrent and compiler-sensitive witnesses. |
| CF-03 | Met: independent repair/metadata/warm/concurrent tests plus lead full-tree recovery, siblings and bounded cost observations. |
| CF-04 | Met: independent standalone M6 and lead offline package/full payload verification. |
| CF-05 | Met: workflow review, preserved failures, exact nine-path commit, full/citation gates and retrospective. |

This is contributor workflow and embedded delivery repair. Make help supplies
the explicit refresh command; language semantics, surface lessons, Guide/Book
content and browser size policy do not change. The callback task must refresh
against any accepted release update before promotion. Lead retains integration
and release authority.
