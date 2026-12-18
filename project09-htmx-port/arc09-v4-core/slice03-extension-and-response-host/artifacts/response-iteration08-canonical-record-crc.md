# Slice03 stopped-record reconciliation

Date: 2026-12-18. Read-only CRC record review; no source, runtime, fixture,
server, protocol, browser or test action.

## Inputs checked

Planning slice `project09-htmx-port/arc09-v4-core/slice03-extension-and-response-host`:

- `slice-plan.md` version 2.7 and the current stopped-B section;
- `ledger.md` stopped-B addendum and RF status table;
- `artifacts/iteration08-stopped-handoff.md`, SHA-256
  `8fadb0a4eca48f9dde4f220c7251db5ea0b3aa7ca29dcf1402b7922a18d3af6a`;
- `artifacts/response-iteration08-express-cell-crc.md`, SHA-256
  `f5a1664105f54f13e899b2c4424387b7d45cf4bb080d50d046f797c407afb996`;
- `artifacts/response-iteration08-iab-stopped-operator.md`, SHA-256
  `9027647508b1b46beaf8e63c95518c7df289cd259092d889a19587e5bf5332aa`;
- `artifacts/response-iteration08-stopped-evidence.tar.gz`, SHA-256
  `51625cc945d7c0c68a09e53617880600c9d1b2c6ced9564dfc9f02b475265a38`.

The archive passes `gzip -t`; its included CRC audit and operator primary
hash-match the planning copies. The archived complete trace, stopped health,
and receipts hash-match the independently reviewed originals:

- IAB trace: 127 records/29,605 bytes, SHA-256
  `fb96bd58228cb9442ae4a3292c8ac69d49e97c1cab33d8a1e321d1a1a1db9975`.
- Health: SHA-256
  `1612b5e29c3507bb08e3528c445387741f638b27d4349b8c3cea07f9d2f51b3e`.
- Receipts: SHA-256
  `4c4723c4862fb46ba92db9a402dc1119139d65862467215abf3456c354f90e56`.
- Archived protocol stdout matches the captured stdout, SHA-256
  `adbb0510e1f9430721c54650e6b7bd4bc0117ed4ed271abe7b7c041e0d4844ab`.

## Reconciled disposition

The records preserve the actual final5 source state and native result without
overclaim: 63 `express` uses and 119 emitted `.value` accesses were checked;
61 receivers are cell-backed and exactly two are plain-string mismatches at
the completed and detached sentinel comparisons. The complete stopped trace
shows 11 controls with three accepted ACKs each, followed by completed's
trigger, fixture error, and only its accepted after-request ACK. Terminal
counts remain 12/12 applications and 34/34 accepted control ACKs, with no
server errors. Detached, custom, returned-node, and remaining modes are unrun.

The original archived `crc-protocol-receipt.md` still contains the historical
“eight protocol result groups” wording. The contemporaneous raw stdout and the
newer handoff/audit correctly identify three top-level groups and 12 ACK rows
(9 rejected, 3 accepted). This is documented as a receipt prose error; the
original artifact remains preserved, and the protocol run is not repeated.

The plan and ledger keep all eight RFs OPEN, record five of five returns spent,
and prohibit a sixth pass or Slice04 start. The only proposed source correction
is a direct comparison of the two saved plain-string snapshots instead of
unboxing them as cells. It remains proposal-only and requires Operator
authority. If authorized, affected checks and the complete upstream-first
re-entry sequence remain required; no previous evidence is silently promoted
to full acceptance. No authority, closure, or acceptance inflation found.
