# Fetch and message-channel ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| FC-01 | Three portable files and accurate LFE licensing and provenance | Inspect exact delta and five pinned inputs, including the ping-pong permission notice; compare eleven earlier golden files | correctness-grade | SE-01, Operator | done | [Independent review](cdc-verification.md) | Native APIs only |
| FC-02 | Real Fetch and port behavior match the deterministic oracles | Run check, lint and all three demos on pinned Lykn/Deno; inspect concurrency ordering and port closure paths | correctness-grade | SE-02 | done | [Independent runtime review](cdc-verification.md) | All three native demos exited zero |
| FC-03 | Source layouts receive Operator review before golden adoption | Compare exact hand sources and read-only formatter outputs and obtain the Operator disposition | correctness-grade | SE-03, Operator | done | [Approved layouts](artifacts/layout-review.md#approved-golden-source) | Operator approved the nested async layout and all three source files.|
| FC-04 | Exact local source candidate passes the normal gate | Diff check, independent reproduction and full make check from space-free checkout | serious | SE-04 | done | [Exact-pin gate](cdc-verification.md) | Full gate passed |
