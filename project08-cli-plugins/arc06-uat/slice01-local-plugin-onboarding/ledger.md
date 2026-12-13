# Arc06 S01 ledger

[Plan](slice-plan.md). Opened 2026-12-12; nine open, zero done/deferred/no-op.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A06-S01-01 | A normal local provider is added and invoked from a separate consumer without hand registration. | Public create/build/test/dist, consumer init/add/list/invoke with distinctive asset/output/context. | correctness-grade | Manual setup UAT | open | | Existing v1 provider. |
| A06-S01-02 | Static discovery and explicit selectors are deterministic and do not execute provider code. | Single/multiple package/export controls, invalid metadata and absent execution marker. | serious | Source metadata inspection | open | | No automatic build. |
| A06-S01-03 | Actual core names/aliases and existing registrations remain protected. | Actual parser collision matrix, occupied-name rejection and ordinary dispatch controls. | correctness-grade | Core ownership requirement | open | | No silent renaming/overwrite. |
| A06-S01-04 | Config editing preserves unrelated supported state and is idempotent; unsupported numeric manifests fail unchanged explicitly. | Byte assertions for preview/repeat/rejection; absent blocks, nested decoys, malformed/duplicate keys, exact integer limits, numeric refusal, literal marker-like keys and existing providers. | correctness-grade | Automatic setup reliability; explicit root-dispositioned refinement01 | open | | Ordered exact i64/u64 input boundary; decimal/exponent/negative-zero/out-of-range refusal must be visible. No arbitrary-JSON claim or blind textual upsert. |
| A06-S01-05 | File failure/concurrency outcomes are accurate. | Snapshot-change and write/rename failure controls; report actual pre/post-commit state. | serious | Manifest ownership | open | | No false rollback claim. |
| A06-S01-06 | Generated runtime policy grants only declared resources and explicit choices. | Actual asset/context success and read/env/write/net denial controls, visible preview. | correctness-grade | Scoped execution | open | | No broad path workaround. |
| A06-S01-07 | Root/path/lifecycle behavior composes with current host. | Nested cwd, space/Unicode, unbuilt recovery, native argv/status and broken consumer build controls. | serious | Existing host contract | open | | Known Deno path limits retained. |
| A06-S01-08 | Maintained guidance/examples and appropriate gates match delivery. | Actual guide/example command run, focused native tests and applicable full gate at candidate; current platform receipts. | serious | Usable increment | open | | Book narrative follows S04. |
| A06-S01-09 | Independent acceptance and canonical close/retrospective are complete. | Reviewer row walk and own process witness at exact source; reconcile findings and reports. | serious | Framework discipline | open | | Planning is not acceptance. |

## Version history

- 2026-12-12 correction02 prepared: root-authorized bounded file-URL prerequisite
  for the actual spaced-checkout scaffold/full-gate failure, plus missing original
  runtime-denial/broken-consumer controls. Candidate b76773e5 remains proposed
  only; all nine rows retained open, Linux and independent acceptance pending.

- 2026-12-12 refinement01: make S01-04's accepted numeric input/refusal boundary
  explicit before source edits. Root accepted no-mutation refusal rather than
  broad parser/serde-feature/discovery expansion; A06-UAT-01 retains UX debt.
  Nine rows remain open; no evidence or executed correction claimed.
