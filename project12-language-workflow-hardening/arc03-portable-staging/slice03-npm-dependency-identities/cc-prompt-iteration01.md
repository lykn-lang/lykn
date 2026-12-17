# CC follow-up01 — Preserve internal spaces in opaque npm versions

Project12 Arc03 Slice03,2026-12-17. Own path:
arc03-portable-staging/slice03-npm-dependency-identities/cc-prompt-iteration01.md.
Predecessor: [initial issued prompt](cc-prompt.md), planning392199d7.
This is a binding pre-edit contract correction, issued during phase1 intake;
no product implementation or candidate test has yet been released or executed.
The initial prompt remains unchanged. Same selected CCgpt-6-luna high and
CDCgpt-6.1-sol high; whole-Arc03 authority/endpoint and all ten open rows remain.

## Exact correction

Initial section3.2 rejects whitespace-bearing versions yet also preserves range
operators/opaque text. The identity and version boundaries are unambiguous
before optional subpath, so rejecting internal ordinary spaces unnecessarily
narrows the intended faithful-version contract. Replace that single rule with:

- Reject empty version; leading or trailing whitespace; and any control
  character anywhere (including tabs, CR and LF). Keep the other initial
  invalid identity / malformed scope / URL-protocol checks.
- Permit internal ordinary ASCII spaces in version text and preserve the
  complete version byte-for-byte, e.g. >=1.0.0 <2.0.0. Do not trim, collapse
  spaces, resolve a range, validate registry availability or select latest.
  Other whitespace characters remain unsupported, including internal ones.
- Identical complete version strings coalesce. Different literal strings,
  including differing internal spaces, conflict deterministically rather than
  being treated as semantically equivalent ranges. This is structural metadata
  extraction; actual downstream resolver support remains its own boundary.

N01–N03 need same/different space-bearing range controls in both alias orders,
preserved exact successful metadata text, and explicit edge-space/control
failures. Existing explicit1.9.0 real runtime consumer remains the executable
oracle; do not pretend a range was runtime-resolved by a unit metadata test.
Guide/Book wording must agree with the admitted grammar without claiming a
general semver solver. No public API/CLI scope, product path or delivery change.

## Current assignment and return

Read this complete follow-up and initial prompt/governing plans. Finish the
original full phase1 manifest/source-cited contract readback on clean source
124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb and Book
a83053c500fed491f9fe17c513179dd235c55ac9, identifying this later correction's
actual chronology in artifacts/cc-evidence.md. Yield before dependent edits;
CDC must review and commit phase2 release in slice-plan.md. No later reading
may be described as original prompt compliance.

After that internal release, implement the original bounded recipe plus this
correction, run every original source/Book/runtime/format/citation gate and yield
the same stable paired clean commits. Preserve the original initial prompt,
readiness failures, phase1 receipts and all actual attempts. No Python, npm/Node
or Elixir; helpers Lykn; no generated edits/snapshot acceptance/broad grants.
Same SOURCE/BOOK target/p12-a03/s03/cc01 absent-root and literalbook01 render
checkpoint apply because no implementation/render attempt exists yet. Every
rerun gets a fresh path. Same explicit-path commit trailers/ownership and
CDC-owned FF integration/CI/publication/planning endpoint remain mandatory.

This is numbered follow-up01, not a completed implementation refinement pass.
Record actual executed repair passes against the maximum five; no budget reset
or retroactive initial compliance. Return evidence to CDC, not self-acceptance.
