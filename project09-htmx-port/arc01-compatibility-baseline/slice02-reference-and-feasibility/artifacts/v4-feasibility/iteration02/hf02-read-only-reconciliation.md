# HF-02 read-only reconciliation after reported clicks

2026-12-16 America/Chicago. The user reported clicking buttons while the
interop fixture tabs were open. The server owner had already stopped the
candidate02 loopback process after the operator completed the first three
observations and receipt read. The last directly captured server receipt
remains sequence 21. The stopped process did not persist any later
in-memory receipt.

The browser operator inspected the existing tabs without clicking,
refreshing, resetting or requesting the server. The candidate02 test page in
tab 107 still showed exactly the same three trace rows:

| Case | Request ID | Result of reconciliation |
| --- | --- | --- |
| references | `e192792e-50f0-4841-b71a-50b7bd18ce3f` | Original row only |
| callback | `1cb09cfb-4242-448f-bedb-45c24c641d2c` | Original row only |
| abort | `a8885e43-6712-47a8-9ba7-a604a9972d9d` | Original `["reject:AbortError","finally","after-await"]` |

There was no stream row or additional request ID in that tab. The recorded
test tabs were 105 and 107, with receipt views in 106 and 108. The older
iteration01 page in tab 105 had **Run UTF-8 stream** focused and no
rendered trace. Focus does not establish who acted or when. The original
iteration01 page had previously shown the initialization exception before
attaching handlers.

Treat the two original browser receipts as observations at their recorded
cutoffs. The operator did not invoke the stream on candidate02 and the
captured server receipts contain no stream through sequence 21. This addendum
does not establish the full history of subsequent actions.
