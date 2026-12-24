# S02d closed under the amended temporary budget

All four [rows](ledger.md) are met on task branch codex/p21-a01-callbacks at
`0c440763d76f9b30ee3fcd09e886cb8749bd74fb`, following policy commit 33587bde.
CDC independently confirmed the clean committed patch equals tested input
`15b5238e8bfb3c1dd773eae3de2e5b4fcfd0dfebd0eb45a84606f805d2a7de06`.

Private annotation sharing and catch/label projection cleanup preserve the
functional local-signature candidate. Unhelpful parameter, Fn/GenFn and surface
helper trials were reverted. The 2-byte classifier tradeoff was also removed:
classifier and mirror match 4d6dcb27 verbatim. The trial history, failures and
readbacks remain in [CC evidence](artifacts/cc-execution.md).

The original 112 KiB goal failed at 114,734 bytes, 46 over. Duncan explicitly
approved temporary 120 KiB (122,880 bytes), with review at Arc01 closing/before
another increase. The policy-only edit changed the constant and documentation;
baseline, comparison and tools stayed fixed. Its independent measurement was
840,202 raw / 387,755 minified / 114,734 gzip, exit 0. Restoring the classifier
then measured **840,229 / 387,757 / 114,735**, exit 0, **8,145 under** the
amended cap. These are distinct receipts; the old failure remains evidence.

CDC passed 182 focused tests / 24 steps and 120 four-route assertions in its
own export with matching CLI 4a1a3638. Both native macro callback tests passed;
47 extracted compiler files matched source in a fresh absolute XDG cache.
Full 30-label and 48-catch projection comparisons were identical. The
[lead](../artifacts/ls04-amended.md) passed 2,465 Rust tests / 70 groups with
none ignored/filtered, 1,976 suite / 121 steps, 501 docs, 1,060 comparisons,
464 local conditions, 48 catch / 30 label / 375 label-order checks, 16 controls,
archive replay and 66 committed citation documents. Populations overlap.

The [independent record](cdc-verification.md),
[CDC replay packet](artifacts/cdc-final-replay.tar.gz) and
[retrospective](retrospective.md) complete the handoff. Packet SHA-256:
`1fc0df9645b6fc422702001f8cf674597e71b997941303dc42ad2ed8cab62a27`.
It retains helper sources, generated outputs, failures, JSON and gate logs.
Use the committed source plus the lead's staged/CLI packet for replay; no Cargo
build is required to inspect the receipts.

S02b LS-04 is accepted. LS-05, LS-06, parent S02 and Arc01 remain open.
The temporary budget review belongs to lead/Operator at Arc01 close. Release
integration remains separately controlled by the Operator and lead.
