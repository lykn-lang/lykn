# EC-01 / D-2612-ECAC — same-version embedded payload reuse

CDC directly reproduced this bounded cache-invalidation residual while reviewing
the clean S01 composition d91e3ba6443bb05c9a5d5d31a18b7a6510bc5b57. It is
received by [P08 MP-03/04, EC-01](../../../../project08-maintenance/ledger.md#dated-receiving-queue--2026-12-17),
not repaired or globally audited by Project12. The cache code is unchanged by S01.

Owning source: `crates/lykn-lang/src/expander/embedded.rs:17–65` at d91e3ba6.
The readiness condition checks version, package directory, deno.json and
deno.lock; it does not compare embedded JavaScript bytes. The incoming grouped-
mutation compiler changes retain version0.6.0 and identical metadata. This is
the observed condition, not a claim about every possible cache population.

Current immutable native binary SHA256:
`557cfbddc8e9186447ec5696ef452458ff2c86becbdcb1a5cafa4df295d96feb`.
CDC copied the earlier CC03 extracted XDG tree into a new isolated
`SOURCE/target/p12-a03/s01/cdc02/stale-xdg-control`; the original stayed intact.
With that XDG, the current binary ran `check test/surface/func_test.lykn`
successfully (12 top-level forms), yet the extracted compiler stayed old.
The command used restricted native PATH and the separately warmed Deno cache.
No generated payload was edited. [Actual check](embedded-cache/stale-check01.log),
[before](embedded-cache/stale-before01.log), [after](embedded-cache/stale-after01.log)
and [all compared hashes](embedded-cache/embedded-hashes01.log) are retained.

| Compared bytes | SHA256 |
| --- | --- |
| Current committed embedded compiler.js and fresh current extraction | 76f96315e92fd9c48dafee5935a66bbb5ac97928b6acd91c29c7a2fecd954f4b |
| Earlier CC03 extraction, copied negative before and after current check | 6391de0269cbfe318e13caf82697f2d4432ca443435a34c6d1b5fab01f7f69db |
| All compared deno.json | d5babd2afb670544d35588b81be6bcf44b945d680fa981ddbe9bc8f27added70 |
| All compared deno.lock | 739f42d4212589d44d2d621943be66739b4ccd9747a3823699f2bdeeb29db728 |

No functional compiler failure beyond stale byte reuse was demonstrated. All
current S01 acceptance commands instead use initially empty attempt-owned XDG
materialization caches; fresh extracted compiler bytes match current embedded
bytes. Warm Deno/npm package caches are a separate population. Earlier old-lineage
CC results retain their own pins; none is relabeled as current composition proof.

Re-enter P08 before same-version embedded-payload changes or CLI refresh/cache
lifecycle work: decide content identity/invalidation, reproduce same-version old
and fresh extraction with identical metadata, retain missing-config controls
(`macro_dependencies` already has that distinct case), and verify affected
materialized/native/public routes. Pair source guides/Book if the adopted fix
changes reader workflow. This note grants no cache command, dependency wrapper,
permission change or implementation authority.
