# Independent CDC: first native typed declarations/cases checkpoint

**ACCEPT the checkpoint only** at final clean commit
`345cdfcd30edd6e26a16e7713780d64ab6df9433`, tree
`f01fa4529faa36518a67c2f7090d8964a6860176`, parent
`b44b52effcdcffa55751f286337b031efa2cad2c`.
Worktree: /Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering;
branch: codex/adt-native-owner-unit. Baseline: ead939c3.
NO-03 lexical queries, NO-04 nested reconstruction and NO-05 closure remain open.

The [independent replay](typed-native-cdc-replay.tar.gz) has 242 archive
entries and verified SHA-256
`0708e683c3767490a160e36832a9af9e13a76d3e280fc6ad9fa8fba75d3a6878`.
The [CC return](typed-native-cc-return.md),
[CC run receipts](typed-native-cc-replay.tar.gz) and
[focused proof correction receipts](typed-native-cc-proof-correction.tar.gz)
retain the preceding attempts separately.

## Review and preserved correction history

Read all four changed source/test paths and their surrounding contracts.
Original b44b52ef was independently held only for missing explicit lifecycle
proofs, despite green focused119 analysis/32DTS/4Rustdoc. The original hold and
logs remain in hold-b44b52ef.md and candidate/. No full Make ran at that pin.

The test-only correction at 998477ca resolves cloned handles after a real
AnalyzedUnit move, asserts actual own payload names/field/type in both genuine
units, checks both foreign directions, and performs a real failed analyze
followed by fresh successful analyze with fresh identity and payload lookup.
The corrected assertions call the real constructor resolver. No production
code changed in this correction. These close the specific proof HOLD.

Full independent software evidence ran at original corrected commit
998477caae7939bb0e434255cbdab6133902e7e8. Root then repaired only its malformed
Billo trailer. Independently verified final345cdfcd is clean, retains exactly
the same tree and parent, has both correct contiguous trailers, and has a zero
tree diff against998477ca. Backup adt-native-proof-before-trailer-20261213
retains998477ca. Final committed citations were independently rerun. No new
build was needed for a message-only repin; original proof receipts are retained.

No source edits, Git/remote mutation, source timestamp changes or gate weakening
were performed by the reviewer. Exclusive source/build lease was returned
immediately after software gates, before root's message repair.

## Production judgment

No blocking defect found in the issued tranche.

- analysis/local_types.rs:25 uses a strong anonymous Arc token and explicit
  Arc::ptr_eq equality; declaration and case keys are distinct normalized
  types. Case equality excludes the private constructor-index locator.
- register:87 checks occupied owner before in-owner cases and returns before
  insertion on errors. A duplicate cannot publish a partial local declaration.
  Separate owners can retain equal short case keys in the private table;
  actual legacy registry admission still rejects the flat binding collision.
- constructor_at:161 validates domain/owner before borrowing its case from
  the owning forms. Indices locate the immutable source AST; they are not
  semantic identities. type_def_at:188 projects actual raw metadata through
  those references, avoiding a duplicated TypeDef inventory.
- AnalyzedUnit owns the table and original AST; its private declared_type_at
  supplies the DTS view. emitter/dts.rs:277 consumes the shared direct-Type/
  inline-Export projection, preserving source order, private bare aliases,
  explicitly exported bare constructors, and all inline exports.
- Prelude has no local handles. Ordinary source binding identity stays exact;
  no emitted-name/path identity, module graph, lexical query, namespace or
  nominal runtime is added. Public standalone TypeRegistry behavior is unchanged.

## Independent execution

Final built binary SHA256:
`c835adeb55be01947fc2b5f866be99862944f22f0f3022ad2313d3de431ddcfa`.
It remained unchanged through final source checks.

| Evidence | Result |
| --- | --- |
| Corrected focused native analysis |119 passed, including all4 real local_types tests. |
| Focused native DTS |32 passed. |
| Relevant actual CLI integration |13 passed: semantic preparation5, compile validation3, match validation5. |
| Sole external privacy error |Repository-pinned rustc1.97.0 with the freshly built actual release rlib reports exactly E0451 for genuine-unit struct update. No missing-field/private-type/inference/API substitute. |
| Canonical make check |Exit0:1,961 Rust tests across51 successful target reports;1,660 JS/Lykn tests with73steps;482docs. No failed/ignored Rust cases. Real cold JSR tests used authorized narrow network escalation. |
| Original and final committed citations |Both0:64documents/601historical citations. |
| Native negative probes |Repeated owner, stale-field repeated owner, repeated case, and occupied bare/inline variants fail before payload. Owner error precedes case error at2:7 then2:28 in the combined probe. Later inline/bare owner spans are2:15/2:7. |
| File protection |Stripped repeated-owner file compile rejects; preexisting JS/DTS sentinels remain byte-identical, rejected stdout0bytes. |
| Interleaved declarations |Checked/stripped JS, both kernel JSON modes and module DTS byte-match the calibrated baseline. Both real JS runs produce the same distinct payload JSON. DTS retains exact LocalAudit/private, LocalEvent/named, auditMiddle, PublicAudit/inline all, auditCount, PrivateTail/private order. |
| Owner/case same spelling |AuditToken remains legal, JS/DTS byte-identical, runtime47. |
| Zero-case macro |Distinct replay-guarded actual macro retains byte-identical flat JS/DTS, checks, and runs ready. No fielded macro repair claimed. |
| Raw and no-type source |JS and kernel JSON byte-match; ordinary DTS byte-matches. Valid grouped checks retain original counts8/3/2/2/3. |

All valid artifact comparisons above succeeded. Already-invalid normalized
owner/case sources gain an additional typed duplicate-normalized-key diagnostic
before the existing identifier-collision error at the same later name span.
An attempted invalid-stderr byte comparison therefore differed as expected;
both raw stderr versions are preserved. Cross-owner duplicate-constructor
stderr remains byte-identical. This additive diagnostic impact belongs in
the downstream API/source audit alongside the new exact-duplicate rejection.

The frozen ead baseline concretely compiled and ran repeated owners as
["First","Second"], and its stale-field source printed undefined. Exact repeated
cases compiled to duplicate const declarations. The candidate now diagnoses
these before emission. These are intentional analysis compatibility changes,
not namespace activation. Baseline calibration needed no fixture corrections.

The first external privacy attempt used scratch's floating rustc1.100.1 and
hit E0514 against the pinned1.97 rlib. Its failed receipt is retained. Reading
rust-toolchain.toml and using rustup run1.97.0 produced the sole actual E0451.
No source change or rebuild workaround was used for that correction.

## Reproduction and limits

Full/focused commands ran in the task worktree with copied DENO_DIR at
/private/tmp/lykn-s08-typed-cdc.LRUt8oKv/deno-cache and final/{xdg,npm,tmp}.
The exact full command is make check; focused commands are cargo test -p
lykn-lang --lib analysis:: -- --nocapture, cargo test -p lykn-lang --lib
emitter::dts::, and cargo test -p lykn-cli --test native_semantic_preparation
--test compile_validation_parity --test match_clause_validation -- --nocapture.
The full gate includes actual Rustdoc. Logs and numeric status files are final/.

Privacy uses rustup run1.97.0 rustc --edition=2024 with the actual task
target/release/liblykn_lang.rlib and dependency directory. Its intentionally
invalid external client is privacy.rs. Direct runtime commands use Deno run
with no config/remote/npm/net and the copied cache. Native cmp comparisons
operate on actual retained generated artifacts. Rust totals are calculated by
the real compiled summarize-rust.lykn over the retained full log; its source,
compiled JS, scoped read invocation and output are included. No Python or
handwritten JavaScript evidence helper was used.

Only anonymous local declaration/case storage and its actual projection/DTS
consumers are accepted. Captured source occurrences, aliases, forward queries,
field TypeRef resolution, nested reconstruction, named modules, graph/ABI,
Maranget identity migration, public parity and qualified nominal activation
remain later work. Existing dist declaration stubs and fielded native macro
keyword transport retain their prior open dispositions. No release integration,
push or publication follows from this checkpoint verdict.
