# S02d independent verification

Status closed, accepted under the explicit temporary 120 KiB policy at
0c440763. Earlier failed/held observations below remain historical evidence.
The immutable
[lead input](../artifacts/ls04-functional.md) is an export of 4d6dcb27 plus
patch fdcb5e5c3da21a6f0f26f3781d2878824f4b22d484ce3062d41bcc761c95a630.
CLI hash is 5c936c319b0daa1e20959606960f7568d270989af6f87b12d2f0149ca7e08119;
the 920-entry packet and nine digests are preserved there. Do not write to
target/p21-lead/ls-functional. No size edits began before this pin.

CDC confirmed native identities and passed 120 local four-route assertions,
67 focused JS tests and 62 prior native pattern/trust/effect/frozen-shell
assertions. See [the record](../slice02b-local-stored-signatures/artifacts/cdc-local-signatures.md).
Lead separately verified 464 local outcomes, 548 earlier records and 16 private
controls. Populations overlap. Starting size is 114,941 gzip, 253 over cap,
confirmed with pinned Deno 2.7.7 by lead. Full delivery checks remain pending.

The existing Luna CC was dispatched after the lead go and a source-grounded
assignment. Its input preservation/readback and per-change evidence belong in
artifacts/cc-execution.md. First reported change: one annotation-to-lowering-kind
WeakMap replaces two WeakSets; expander hash 0c6e3b89, matching mirror, binding
unchanged. CC measurement is 843,078 / 389,047 / 114,867, exit 2: 74 gzip saved,
179 still over. This is CC evidence, not yet independently reproduced by CDC.
No size acceptance follows from it. Signature sharing remains the initial scope;
classifier extension is conditional on the next measured shortfall and a
documented handoff before edits.

The parameter trial measured 114,875 (8 worse than the first retained change)
and was reverted. Further annotation-kind sharing contributes 5: retained
78c56c40 measures 842,970 / 388,995 / 114,862, still 174 over. These are CC
measurements pending independent reproduction. Iteration 1 documents the
classifier extension before edits, preserving GenFn yield-owner capture before
preparation and separate return/yield mechanics. Lead has a separate 48-record
catch projection oracle, captured identically on 4d6dcb27 and the functional
input; its potential refactor remains conditional on the classifier result.

## Trial history and independent checkpoints

Sizes here are CC measurements until independently repeated; full raw/minified
receipts and hashes are retained in artifacts/cc-execution.md.

| Trial | Gzip | Disposition |
| --- | ---: | --- |
| Frozen functional input | 114,941 | Lead pinned reference; 253 over |
| Lowering-kind WeakMap | 114,867 | Retained; saves 74 |
| Parameter preparation | 114,875 | Reverted; 8 worse |
| Local annotation kind | 114,862 | Retained; saves 5 more |
| Fn/GenFn helper | 114,890 | Reverted; 28 worse |
| Discard recursion | 114,860 | Temporarily retained; saves 2; prefer original when possible |
| Catch traversal bda18a35 | 114,829 | Retained; saves 31 |
| Label search c929cbb4 | 114,783 | Retained; saves 46; 95 over |
| Surface lookup 97deab88 | 114,832 | Reverted to original 59ef700d; 49 worse |

CDC source review found catch phases remain separate and only their traversal
is shared. Independent Lykn comparison matched all 48 full catch snapshots at
bda18a35. At c929cbb4, CDC matched all 30 full label and 48 catch snapshots.
JSON/logs under target/p21-cdc/s02d compare the immutable functional module and
current raw module. Labels' Identifier-leaf containment search is unreachable;
unbound-use field normalization remains, as required. CC reported 163 tests /
14 steps green. Surface trial's 182 tests / 24 steps are historical evidence,
not a reason to keep a cost regression.

Iteration 5 is the final lead-authorized single coherent projection pass.
Source inspection established exact VALUE_ROLES membership, no earlier consumer
of duplicateExact, stable declaration order and preferred physical initialization.
The prompt requires CC to recheck all writers, preserve field order and initial
versus suffixed preference, then stop if still over. No further trial branch is
authorized. The final classifier recheck is explicitly allowed once under cap.

## Final independent acceptance

The last fixed-112 checkpoint measured 840,202 / 387,755 / 114,734, exit 2,
46 over. CDC independently reproduced that failure and retained the complete
log. Duncan then explicitly amended the policy to temporary 120 KiB (122,880).
CDC inspected the exact two-file policy diff a16cbc38: only budgetKiB changed
in the script; docs retain prior observations and name scope/review. Baseline,
comparison, tools and compiler stayed fixed. Independent phase A measurement
was the same 840,202 / 387,755 / 114,734, now exit 0.

After a deliberate pause for that check, classifier and mirror were restored
verbatim from 4d6dcb27. CDC independently verified git-show/cmp identity at
a602c4b1 and full raw/embedded tree parity. Phase B independently measured
840,229 / 387,757 / 114,735, exit 0: one gzip byte larger on this input and
8,145 below the amended cap. Independent logs are policy-only-size.log and
restored-classifier-size.log in target/p21-cdc/s02d. The old failure is not
reclassified as a successful 112 KiB result.

CDC's own export used exact final CLI
4a1a3638e566cf377fed5176b67c9ffd0a33d4d149a1e8547ec71b3383e875d9,
matching source/staged hashes and source/embedded trees. It passed 182 focused
tests / 24 steps and 120 local four-route assertions. Native macro compilation
and execution of S01 callbacks passed 2/2 with a fresh absolute XDG cache;
all 47 extracted lang files matched raw source. Macro compile emitted no
diagnostic. No shared bin/source/staging writes were made. Full 30-label and
48-catch comparisons remained byte-identical, supported by the allocation and
traversal source proofs above.

The lead's [final receipt](../artifacts/ls04-amended.md) records full 2,465 Rust /
70 groups (none ignored/filtered), 1,976 suite / 121 steps, 501 docs, 1,060
unchanged records, 464 local expectations, 48 catch / 30 label / 375 order
comparisons, 16 controls, archive replay, 13 source digests and 66 committed
citation documents. Test populations overlap. The lead retained and excluded
its wrong-root reconstruction, then repeated it with root/worktree verified;
CDC's two gate measurements used the actual callbacks Git worktree.

Source policy commit 33587bde and compiler commit
0c440763d76f9b30ee3fcd09e886cb8749bd74fb are clean. CDC independently compared
the committed diff to its tested export: byte-identical SHA-256
15b5238e8bfb3c1dd773eae3de2e5b4fcfd0dfebd0eb45a84606f805d2a7de06.
All SZ rows are met under the amended policy. The [closing report](closing-report.md)
and [retrospective](retrospective.md) retain the budget review obligation.

The [CDC packet](artifacts/cdc-final-replay.tar.gz) preserves own helpers,
fixtures, generated outputs, JSON/logs, original failure and both policy gates.
SHA-256: 1fc0df9645b6fc422702001f8cf674597e71b997941303dc42ad2ed8cab62a27.
It contains test artifacts, not the CLI or full source export; use the committed
source and lead packet for those inputs. S02b LS-05/06 and parent work remain open.
