# CC iteration01: repair actual staged export resolution

Project09 / Arc08 / Slice01. Execute this first refinement pass and return to
CDC. Predecessor `cc-prompt.md` remains preserved. Current source is the dirty
initial implementation in the same dedicated worktree/branch at baseline
`78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a`; no candidate has been accepted.
Operator-authorized model/scope/ownership remain GPT-6 Luna/high CC,
GPT-6.1 Sol/high CDC and a distinct GPT-6 Luna/high read-only reviewer.

Root's actual first-stage inspection found
`target/lykn/dist/consl/deno.json` exports `./mod.lykn`, but the runtime
package contains `mod.js` and no `mod.lykn`. A manually supplied import-map
path to `mod.js` would hide the broken exported entrypoint. CS-01 and CS-04
therefore remain open; every other row is unaccepted initial work as well.

Required-full before dependent edits: this iteration, sibling updated
`slice-plan.md` v1.1, sibling ledger, and preserved initial prompt. Retain its
complete required-reading manifest/policy; reload any binding material no
longer reliably available. Record these reads and a short revised contract
readback in the existing `artifacts/reproduction.md`; preserve the earlier
intake as historical evidence. Inspect the actual current source/staged
manifest and exports population completely. Source guide15 ID-04d and the
real Arc01/Arc07 staging route support package-root generated JS resolution.

1. Change only the local `lib/consl/deno.json` export declaration to the
   proven source form `"exports": {".": "./mod.js"}`. Keep runtime kind,
   name/version and Lykn source at the package root. Do not edit generated
   manifests or compiler/staging code. The recipe's earlier `.lykn` string
   is explicitly superseded by this correction.
2. Rerun actual `lykn build` and `lykn dist`. Inspect generated deno/npm
   manifests and assert that each declared runtime root target exists in the
   staged package. Use Lykn for any authored manifest/JSON verification logic.
3. Derive the fresh Deno and browser consumer import-map targets from the
   generated root export and verify that exact path before import. Do not
   route around missing exports with a manually selected `mod.js` target.
   Refresh staged/copied/served hashes and actual import-graph evidence.
4. Preserve standard camelCase façade keys and real colon-call coverage,
   exact 19 native-bound methods and 1/2/reset-to-1 shared-state checks.
   Continue all initial remaining source/real-host/browser/full-gate work.
   Run final `make check` and focused lib source checks after the correction;
   all source/staged-consumer/browser evidence must name the final candidate.

Research tooling authored for Lykn must use Lykn for all helper, script,
orchestration, validator, evidence-processing, JSON and command-construction
logic. Do not substitute Python, Ruby, Fennel, handwritten JavaScript/Node or
another scripting language. Native shell/CLI is for direct invocation and
simple filesystem lifecycle only. **No Python execution is permitted.**
No mocks/fakes, host writes/console replacement, Git identity changes, scope
expansion, rebase/merge/push/remote action/publication/release. You are not alone;
preserve others' work. Source/index ownership and explicit commit --only paths
plus both contiguous AGENTS trailers remain as in the initial prompt.

Return iteration identity, changed files, final source SHA, actual commands,
CS-01–06 evidence, original failure and correction, exact browser handoff and
any blocker. Do not mutate plans/ledger/close records. Distinct review remains
mandatory; this correction grants no weaker or substituted evidence gate.
