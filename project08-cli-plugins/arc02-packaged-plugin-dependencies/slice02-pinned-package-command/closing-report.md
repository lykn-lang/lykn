# S02 doer return — correction04 and published consumer phase

This is a doer return for CDC review, not final S02 closure. Correction04 candidate `bbacd5506930ca632df1afd80a4a7df9baf5b634` is followed by original held-phase commit `e170a7915f106f01199bc7a5db76bbaba9354b0d`. Source remains on `codex/cli-plugins-packages`, clean at e170; `release/0.6.x` remains `82f1b65b92529979afd6c624183912ca31453927`. The final phase touched only the real consumer lock and three allowed guidance files; no provider source/config/assets or native product code changed.

Doer evidence: focused collision tests 3/3; package binary unit group 18/18; local seeded CLI process test 1/1; fmt, diff check, and Clippy `-D warnings` passed. The captured canonical `make check` exited 0: lib104, binary225, lifecycle5, locally seeded package process1, package-dist8, project8, JS/Lykn1578/67, docs482; committed citations64/601. Full log: `target/lykn/arc02-s02/make-check-correction04-bbacd550.log`. At that correction04 return, CDC's dry-run had a slow-types warning/13 files and package/version GETs were404; root later published the reviewed bb payload under the receipt below. These prepublication observations are retained as historical evidence, not a current availability claim.

Root's [publication receipt](artifacts/evidence/publication/receipt.md) records the approved actual `@lykn/plugin-fixture@0.1.0` publication. CC's normal prepare generated and committed the real consumer lock from a cold consumer-owned target; its integrity matches the SHA256 of retained public `version.json`. With the same reviewed binary, the committed recipe passed normal prepare, `fixture-tool Ada` (`Hello, Ada!`), frozen offline prepare and consumer `lykn build`. Normal/offline prepare were silent with exit0; command logs and hashes are in [execution notes](artifacts/execution-notes.md). Guide15 docs test passed1/1, citations passed64/601. The full bb gate was not rerun: e170 leaves native product, provider code/config/assets/runtime fixture and binary unchanged, but changes the provider README that is copied into distribution, so the complete provider tree/payload is not claimed unchanged and e170 has no full-gate claim. CDC's independent full bb gate remains separately identified evidence.

The four correction attempts and earlier failed gates remain in [execution notes](artifacts/execution-notes.md); no historical failure was rewritten. Publication and this doer witness do not constitute S02 acceptance: CDC's recorded separate-consumer controls still require explicit per-row disposition, bubble-up and retrospective. Native product/provider code/config/assets/runtime fixture are unchanged from bb; provider README is copied into distribution and changed at e170, so the full provider tree/payload is not described as unchanged from the published bb payload. CDC's full gate was on bb, not e170. Source/index ownership is handed back to CDC. Planning ownership is handed back after this evidence-only commit.

After source handback, CDC reported its independent actual-public controls and e170 source/diff/lock review complete with no new finding; its separately generated lock compares byte-for-byte equal to the CC lock. This is attributed to CDC and does not close any row in this doer report.

## Final close — appended by independent CDC

S02 accepted at e170a7915f106f01199bc7a5db76bbaba9354b0d, all9 rows done.
The [independent final verification](cdc-verification.md#final-acceptance--e170a791)
contains the complete per-row walk, actual separate-consumer failures/recoveries,
exact gates/applicability and source-versus-public-payload qualification.
S02-01 through S02-09 are done/reproduced; none is deferred or no-op.
The [CDC retrospective](cdc-retrospective.md) is complete. Source/planning are
separately owned and clean on handback; closure planning commit is this scoped
close packet (its exact hash is reported after commit).

Actual S02 source range bcffe4ce→e170 changes these22 paths:

```text
Cargo.lock
README.md
crates/lykn-cli/Cargo.toml
crates/lykn-cli/src/dist.rs
crates/lykn-cli/src/main.rs
crates/lykn-cli/src/plugins.rs
crates/lykn-cli/src/plugins/package.rs
crates/lykn-cli/src/plugins/package_store.rs
crates/lykn-cli/src/plugins/registry.rs
crates/lykn-cli/src/plugins/registry_fetch.lykn
crates/lykn-cli/tests/plugins_package.rs
docs/guides/15-lykn-cli.md
examples/plugins/README.md
examples/plugins/package-consumer/.gitignore
examples/plugins/package-consumer/README.md
examples/plugins/package-consumer/lykn.plugins.lock.json
examples/plugins/package-consumer/packages/consumer/deno.json
examples/plugins/package-consumer/packages/consumer/main.lykn
examples/plugins/package-consumer/project.json
examples/plugins/package-provider/README.md
examples/plugins/package-provider/packages/plugin-fixture/cli.lykn
skills/lykn/SKILL.md
```

Artifact inventory: artifacts/execution-notes.md and jsr-publication-proposal.md;
original evidence groups first-review, correction01-review, commit-outcome,
publication-preflight, publication and public-consumer. Issued prompts and
verification/retrospective remain first-class slice documents. Generated JS and
auth-bearing PTY raw stay ignored, with qualified provenance/hashes in receipt.
The current close changes only this slice's canonical close/status records,
its original public-consumer receipts and governing project/arc status/ledgers.

## Bubble-up to the arc

The real compiled package/pin/CLI graph/cache/lock/grant increment is delivered,
including actual public metadata/assets, normal separate-consumer preparation,
offline invocation and exact lifecycle/context/status controls. A02-02/03 close;
S03 consumes e170 for reversible local overrides and final platform/composition.
No promised S02 item is silently deferred. Provider README changes after the
immutable publication are documentation divergence, not equality or republish.
The arc records those facts and the committed-durability/ownership lessons before
S03 assignment. Actual Linux/final fresh arc judgment remain open; no Arc03,
project completion, further upload, source push or CI authority follows.
