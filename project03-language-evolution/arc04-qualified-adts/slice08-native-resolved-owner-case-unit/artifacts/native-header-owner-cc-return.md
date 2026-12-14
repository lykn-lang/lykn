# S08 CC scratch return

## Pins and scope

- Delivery 04 was authored and gated at `fc6621ac4509df9207d26a674eeaa09d2f4eef2d`. Root repaired its commit message only; source tree and parent stayed the same, and the clean source pin is `519b626bd2dcde60e9b00d74599292bf3dd31085`.
- Delivery 05 is `63c98b462d20266650eed01e73549b2fb5e2f167`, parent `519b626bd2dcde60e9b00d74599292bf3dd31085`. It changes only `crates/lykn-lang/src/analysis/lexical_owners.rs`.
- The worktree was clean after commit. No planning, release, or GitHub changes were made. No binaries or caches are included in this packet.

## Delivery 04: native header facts

The lexical owner preparation now keeps private function-header facts keyed by an original owned-form path. It captures exact annotation spelling against the unit's owner reference and observes classified headers before parameter bindings. The normal named exported and inline-exported function DTS routes use those facts; public standalone DTS helpers retain raw-name fallback. Nested bodies, default expressions, preconditions, `do`, match clauses, and sequential bind initializers share structural reclassification. Grouped RHSs see preceding pairs only. Genfunc post expressions stay outside the observation walk. Ordinary runtime, kernel emission, and diagnostic policy were not changed.

The linked 9-fixture × 5-route replay has 45/45 zero statuses. Across the matching candidate/base receipts, 63 stdout and generated-JS artifacts are byte-identical; all 45 stderr warning multisets match. The six DTS differences are exactly the expected owner-name projections in the positive and fallback header specimens and the linked header specimen; see `iteration04/replay/iteration04-dts-differences.patch`. The candidate positive declarations pass `deno check --no-remote --no-npm`; its successful log is `iteration04/replay/headers-positive-consumer-check-retry01.log`. The first consumer attempt used a wrong relative import path and is retained with its failure log. The accepted-base consumer had 18 unresolved-type errors in the frozen Sol receipt.

Canonical disposition is preserved: the first run found Clippy findings, retry01 exposed the harness's hard-coded stale workspace CLI path, retry02 reached the actual cold-JSR failure, and the network-authorized retry03 completed green. Logs are under `iteration04/canonical/`.

## Delivery 05: raw declaration barrier correction

The held candidate treated any owner-map key as a shadow when projecting raw declaration sites. The fix adds one private predicate that returns true only for ordinary scope entries (`Some(None)`) and shares it across nested `observe_sequence` and top-level `KernelPassthrough` projection. The resolver remains authoritative for dispatch through `as_form_head`; the regression control confirms a genuinely bound `let` head remains a call.

The first two new raw-declaration tests fail on the original 519 source (`iteration05/focused/iteration05-before-test.log`): nested child annotation incorrectly captures `Packet`, and the top-level header incorrectly captures the forward `Packet` owner. The bound-head control passes on that source. After the fix, all 14 lexical-owner tests pass. The top-level test uses the strict `(kernel:let Packet 1)` fixture followed by `(bind Alias Packet)`, an exported typed function, and a later `Packet` type declaration. Original 519 CLI check/compile both exit 0 and emit `later(value: Packet): Packet`; the corrected CLI check/compile both exit 0 and emit `later(value: Alias): Alias`. Both JS artifacts retain `let Packet = 1;`. For the nested witness, both CLI versions check/compile successfully and the JS is byte-identical with the genuine `let Alias = 1;` declaration.

The final standard-target canonical run used the prompt-authorized network retry for the two existing cold JSR tests. It passes build, Clippy, formatting, syntax/lint, all Rust tests, and 482 documentation tests. The final log is `iteration05/canonical/iteration05-canonical-network.log`. A prior strict-fixture run and an interim run stopped for the fixture-only refinement remain preserved with their dispositions; the un-escalated cold-JSR failure remains in `iteration05/canonical/iteration05-canonical-final.log`.

The retained pre-correction candidate executable SHA256 is `0974a22a26942a94ea803ecab7db50dd50bc1f1458abb98b7b305417245467cd`; the final corrected CLI SHA256 is `f599c99603e2f00da389151ec948be7ce06fdb57868f205bb5306dda5990e2e2`. Executables are intentionally omitted.

## Evidence map

- `iteration04/replay/held/` and `iteration04/replay/candidate/` contain the 45 before/after route receipts, without executables.
- `iteration04/replay/` contains Lykn-authored capture logic, original specimen sources, candidate/base comparison results, DTS diff, and positive Deno consumer check attempts.
- `iteration04/canonical/` contains all canonical attempts, including the final green full log.
- `iteration05/raw-barrier/held/` and `iteration05/raw-barrier/candidate/` contain strict top-level and nested fixture sources, native CLI stdout/stderr, JS, and DTS receipts.
- `iteration05/focused/` contains original-candidate failures, bound-head control, retry evidence, and final focused pass.
- `iteration05/canonical/` contains the interrupted/failed attempts, dispositions, and final green network-authorized canonical log.

Independent Sol review and acceptance remain separate. The scratch evidence does not change NO-03/04/05 disposition.
