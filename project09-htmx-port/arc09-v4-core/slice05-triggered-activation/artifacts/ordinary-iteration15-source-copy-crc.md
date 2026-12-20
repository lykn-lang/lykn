# S05 iteration 15 source/copy CRC

## Disposition

Source, normal-emission and frozen-root readiness cleared for root's guarded four-mode matrix. This receipt does not claim native execution or E4 private-row observation.

- Clean source commit: `29588dc997c2eb29ca05ddcd6209f3852ad8ae8f`, parent `62a7f808a2fdba12f5169fbc57071c6e9ca48589`, tree `5f369acfda42901d61cc3aaefecae79cb23d96d0`.
- Exactly one authorized path changed: `examples/htmx-v4-host/fixture/trigger-host.lykn`, inside the existing powered-node ready scan. It retains `instrument-trigger-sources`, invokes the existing guarded/idempotent E4 probe installer for powered node `e4-owner`, then completes the scan and exposes readiness. The original `after:init` install call remains.
- Source SHA-256: `7152ec40fc4eae684efa92ab9726a740ab2e60a3bba654f114ed2d79fabda132`.
- Normal emitted host SHA-256: `c110a0d01c343800c15cbdae3a59165ad6ad3d3c535ae04e52ceb30a66ba3693`. The served root09 host has the same hash. The emitted ready scan shows the additional id-guarded call at lines 427–437; the original after-init call remains at 654–655. The installer’s existing exactly-once guard remains at lines 376–382.
- Root: `/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp`. Its 32-entry manifest SHA-256 is `b5c42fcbae298688e335d2b9867271cb8643af86a6deaf1ecd3a2ed1b6791fd9`; direct `shasum -c root-tree.sha256` returned success for all entries.
- Unchanged backend/protocol/HTML source and emitted hashes remain the retained iteration13 identities: server `9fd4367cbaab1a68657f82ca6752549283ed426217027efc8811655ef0b79fc1` / `539f02a5fec36a9fb7f285be92aab5e905c74c9ccfa94c0a826291093794205e`; protocol `d8006b5d7f4dda5845daa5a67eacd0bb57b3b0509c643b3d82e68bd7a18eaab9` / `35c26018a8fda690e7ce0c7642ba36d71f8cad513a9a3f92d42a87598a783c18`; HTML `3ea253296aa93468c971c345b841c5a6598ac4df2bf44d7149a720346c91c9f6`. No protocol rerun is claimed.

This is source/emission/copy readiness only. The root guard and native mode results are separate evidence.
