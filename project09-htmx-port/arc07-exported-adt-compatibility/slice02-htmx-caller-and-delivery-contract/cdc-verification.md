# Independent readiness verification — Arc07 Slice02

**Verdict: bounded readiness evidence for HC-01 and HC-02 is independently reconciled. This is not Slice02 or Arc07 acceptance.** The approved Arc02 response caller is still absent, so HC-03, HC-04 and HC-05 remain open. No product ADT adoption, product no-op, candidate parity or package-delivery conclusion is made here.

## Assignment and reviewed state

- Reviewer: `/root/slice01_cdc/slice02_review`, the fresh independent reviewer selected for this readiness assessment in Autonomous Mode (dispatch: OpenAI `gpt-6-luna`, high; no backend self-report claimed).
- Scope: the final frozen readiness artifacts, the two frozen Lykn sources, pinned htmx source behavior, accepted compiler/runtime identity, compiler outputs, served asset identities and the retained root-owned in-app receipt. The parent plans, ledger/status, Arc08 consL work, source/product implementation and Git/index are outside this review.
- Current assignment: [iteration02](cc-prompt-iteration02.md); original [initial prompt](cc-prompt.md) and [iteration01](cc-prompt-iteration01.md) remain provenance and binding context. I read the final [adoption and acceptance contract](artifacts/adoption-and-acceptance-contract.md) through EOF (180 lines) and [reproduction record](artifacts/reproduction.md) through EOF (460 lines) after explicit freeze.
- Frozen Lykn inputs: [observer](artifacts/fixtures/reference-observer.lykn), SHA-256 `ea6b5176a404bfcc88cbc2d6d78cf909a5866bfeac8f20b880a411dd1402cde8`; [server](artifacts/fixtures/reference-server.lykn), SHA-256 `c0cea8cfb47e4947673f86c754636e85336bf5374fb2f4875eebebc6843f242d`. I rehashed both after the freeze; these matched the reproduction record.
- Pinned upstream: htmx 2.0.11 commit `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`. The selected `src/htmx.js` SHA-256 is `30612ca7e3d3baf407481f1798281c4481dcb93390a9722d328ce07290250426`; pinned `dist/htmx.min.js` SHA-256 is `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.

## HC-01 — bounded caller, pin and execution boundary

**Independent result: readiness population and boundary reproduced; recommend CDC disposition as done for this readiness criterion only.** The exact current bounded checks returned Project09 planning directories `arc01-compatibility-baseline`, `arc07-exported-adt-compatibility` and `arc08-consl`; none is Arc02. `git branch --list '*htmx*' '*arc02*'` returned no matching local branches. The exact current release-worktree revisions and `lib/htmx` tree queries were:

- `.worktrees/0.6.x`: `78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a`, no `lib/htmx` paths.
- `.worktrees/0.7.x`: `74a90d51b853fc18fe2b7c6ee07417736e1ce464`, no `lib/htmx` paths.
- `.worktrees/0.8.x`: `0f3c28ce78f127ec122334c22fd15b8b433905b7`, no `lib/htmx` paths.

These are bounded local populations at the time of this review. The root-owned filtered remote branch observation remains attributed to root and was not repeated here. The earlier planning census of Arc01 and Arc07 only is time-correct; Arc08 was added later and was not part of this slice review. The kickoff `0ad98903` observation and the later live `78ffea1d` worktree are distinct. Neither this repository sample nor the remote sample proves global absence or a product no-op.

I directly rehashed the retained accepted Slice01 CLI `/private/tmp/lykn-p09-s01-run.0gtAHP/target/debug/lykn` as `cc6736888c5cf585866e8d036c7aa9eb8d187fdb03bc1ffe4a03549a59185841`, and retained Deno `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` as `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`. This is identity checking only; I did not rebuild on the later release worktree. The future Arc02 input remains the approved source branch/worktree and immutable commit, response owner, and intended path/API contract. Under the current plan authority, CDC may record a routine evidence-backed adoption or no-op within existing Arc07 scope when that input exists; seek Operator approval only for widened scope or material architecture/acceptance changes.

## HC-02 — pinned upstream readiness oracle

**Independent result: readiness oracle reproduced and reconciled; recommend CDC disposition as done for the upstream-reference/readiness criterion only.** Source inspection confirms the contract in the final adoption document: the pinned `makeEvent`/`triggerEvent` path keeps the supplied public detail reference mutable and creates bubbling/cancelable events; cancellation returns before the response handler rereads final detail fields or assigns later `failed`/`successful` flags; accepted callbacks are followed by reads of final mutable fields. In the selected zero-delay swap path, the resulting swap/settle events occur before `xhr.onload` emits `afterRequest` and `afterOnLoad`. This source order is not a universal event-order claim. The pinned event docs and `HtmxBeforeSwapDetails` declaration support the public mutable contract. Simulated-XHR tests remain static intent only and were not executed.

### Independent compilation and identity reconciliation

I used the accepted CLI on the frozen inputs and emitted only to the reviewer-owned scratch target `/private/tmp/lykn-p09-s02-review/target/`:

```sh
/private/tmp/lykn-p09-s01-run.0gtAHP/target/debug/lykn compile \
  /Users/oubiwann/lab/lykn/lang/.worktrees/planning/project09-htmx-port/arc07-exported-adt-compatibility/slice02-htmx-caller-and-delivery-contract/artifacts/fixtures/reference-observer.lykn \
  -o /private/tmp/lykn-p09-s02-review/target/reference-observer.js
```

Exit 0. The compiler emitted eight `unused binding` warnings for names that the generated output visibly uses: two `event` arguments plus `status-output`, `snapshot-output`, `sibling`, `button`, `body` and `target`. The warning output is retained as a non-blocking tool signal; it did not prevent compilation or the observed behavior.

```sh
/private/tmp/lykn-p09-s01-run.0gtAHP/target/debug/lykn compile \
  /Users/oubiwann/lab/lykn/lang/.worktrees/planning/project09-htmx-port/arc07-exported-adt-compatibility/slice02-htmx-caller-and-delivery-contract/artifacts/fixtures/reference-server.lykn \
  -o /private/tmp/lykn-p09-s02-review/target/reference-server.js
```

Exit 0, no warnings. Generated server SHA-256 is `8a57aea9e006985877f758f2afd2e6c4c051611337ee0c23523fa9333b97f330`; observer SHA-256 is `b32682e5bc22dd3412b946ef17aecfc305db871f7e3ec1b506e3e55b3bef93ce`. Both `cmp -s` comparisons against CC's frozen generated outputs exited 0. Emitted source inspection confirmed the explicit returned `Response` in each fragment route, the positive `detail.serverResponse` mutation, cancellation via `preventDefault`, the 150 ms wait, and the final selector counts.

```sh
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno check --no-config \
  /private/tmp/lykn-p09-s02-review/target/reference-observer.js \
  /private/tmp/lykn-p09-s02-review/target/reference-server.js
```

Exit 0, no output. This confirms generated-JavaScript checking, not browser behavior.

### Actual HTTP and root-owned browser evidence

The root-owned clean in-app run is retained verbatim in [the reproduction record](artifacts/reproduction.md#clean-root-owned-in-app-browser-observation). Root used fresh tabs 5 (`/positive`) and 6 (`/cancelled`), one native click each, and recorded Complete after the 150 ms window. The positive JSON shows status 200, `shouldSwap=true`, callback marker change from original to mutated, final `mutated-selected-v1`, unchanged sibling, one selected node, zero decoys, one request, and one each of `afterSwap`/`afterSettle`. Its selected event trace is `beforeOnLoad`, `beforeSwap`, `afterSwap`, `afterSettle`, `afterRequest`, `afterOnLoad`. The canceled JSON shows status 200, `shouldSwap=true`, `defaultPrevented=true`, unchanged original target and sibling, zero selected/decoy nodes, one request, and no swap/settle events; its selected trace is `beforeOnLoad`, `beforeSwap`, `afterRequest`, `afterOnLoad`. Its terminal payloads omit `successful`/`failed`; that absence is preserved. Root's browser clicks and DOM/event JSON are **root-observed** evidence, not clicks I performed.

I independently read the still-running real server's health and count endpoints through managed loopback escalation: `/health` returned `ready`, `/counts` returned `{"positive":1,"cancelled":1}`. I did not invoke either fragment endpoint, so I did not alter the clean counts. Two escalated GETs of the served script assets returned HTTP 200 with `text/javascript; charset=utf-8`. Downloaded served core SHA-256 `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717` matches the pinned runtime; served observer SHA-256 `b32682e5bc22dd3412b946ef17aecfc305db871f7e3ec1b506e3e55b3bef93ce` matches both independent and CC-generated observer output. I independently rehashed the CC-generated server/observer/core files; generated output hashes matched, and both server/observer `cmp -s` checks exited 0. These checks reconcile the root-owned UI receipt to the actual served assets and exact compiler output.

The clean browser run remains separate from the preserved attempt01 HTTP 500 and the iteration02 direct warm-up fragment GETs. The documented 500 arose because the original Lykn server blocks evaluated but did not return their `Response`; iteration02 added explicit returns. The two warm-up GETs are CC-attested real-HTTP checks reported as HTTP 200 with the expected original/decoy body. I did not repeat them because doing so would contaminate the clean counter state. Root's final JSON plus my independent build, live server, served-byte and count reconciliation support the two selected readiness cases only.

After my read-only HTTP checks, root/CDC reported the owned process stopped with Ctrl-C (exit 130). My separate `lsof -nP -iTCP:8116 -sTCP:LISTEN` returned exit 1 with no output, confirming no listener remained.

### Failed reviewer invocations, recovered

- Two initial pinned-source `git show`/hash queries were accidentally run from the Lykn planning repository, not the upstream htmx repository. They returned path errors/empty-file hashes and were discarded as evidence. The queries were rerun from `/private/tmp/lykn-htmx-baseline.nAtBUK1S/upstream-core`; correct selected source/runtime hashes are recorded above and matched.
- My first inventory-file path had a typo and failed; the corrected `/private/tmp/lykn-p09-inventory.oOHLoIhs/core/htmx.min.js` hash matched the pinned runtime.
- Default-sandbox loopback curls failed with curl exit 7. Scoped managed escalation succeeded for the health/count and served-asset GETs; the grants were not broadened.
- One initial combined `deno check`/process-inspection shell call displayed `/bin/ps: Operation not permitted` and returned exit 1; that combined status does not establish the `deno check` result. The exact `deno check` was rerun alone and exited 0; `lsof` was run separately and returned exit 1/no listener.

These are preserved command/recovery details, not product findings.

## HC-03, HC-04, HC-05 and higher-scale limits

- **HC-03 remains open:** no approved Arc02 source branch/worktree and immutable commit, response owner, or intended path/API contract was available. Absence is not a product no-op. CDC records the routine adoption/no-op decision within Arc07 authority when the actual path arrives.
- **HC-04 remains open:** no actual candidate exists. It still requires paired candidate/reference HTTP and in-app success/cancel observations, actual candidate build/dist, fresh root and SSE consumers, root/SSE exports and core-only graph exclusion, with exact pins and hashes.
- **HC-05 remains open:** this assessment is not a full slice/arc row walk, scope-diff closure, Arc05 delivery handoff, CDC retrospective or composition proof. No ledger rows or status were changed by the reviewer.
- The observer records the selected canonical lifecycle events relevant to this oracle. It is not a complete log of every htmx event emitted on the page; the exact selected trace is evidence for the listed callback/swap/terminal sequence only.

**Readiness disposition:** recommend HC-01 and HC-02 as independently reconciled for their bounded readiness scope. Keep HC-03, HC-04, HC-05 and arc rows HA-03/HA-04 open with the actual Arc02 input as the re-entry dependency. The ledger remains CDC-owned and was not edited. There is no whole-slice acceptance, product no-op, product adoption or port-parity claim in this record.

## Final metadata reconciliation — 2026-12-14

I read the final CDC plan/ledger and Project09/Arc07 diffs after the readiness disposition. The slice plan is `blocked`, its ledger marks HC-01/02 `done` only for bounded readiness, and HC-03/04/05 remain `open`; Arc07's HA-03 note is explicitly reference-scope-only and HA-03/04 remain open. The required next input is the approved Arc02 branch/worktree and immutable commit, response owner/path, and intended API contract. Routine adoption/no-op choice stays within existing Arc07 authority; there is no added approval gate. Project09 version 1.8 retains the concurrent Arc08 row and version 1.7 history; Arc08 was not reviewed. The updated contract distinguishes cancellation's early return from accepted `shouldSwap=false`, documents the kebab/extension short-circuit, links immutable pinned docs, and limits the trace to its selected lifecycle-event population. No product no-op, product parity, or closure is claimed.

I also independently reran the accepted CLI source lint from canonical planning:

```sh
/private/tmp/lykn-p09-s01-run.0gtAHP/target/debug/lykn lint project09-htmx-port/arc07-exported-adt-compatibility/slice02-htmx-caller-and-delivery-contract/artifacts/fixtures/reference-observer.lykn project09-htmx-port/arc07-exported-adt-compatibility/slice02-htmx-caller-and-delivery-contract/artifacts/fixtures/reference-server.lykn
```

Exit 0: `no lint findings (2 file(s))`. This is a source lint result; it does not erase the separately reported eight compiler unused-binding warnings, and it changed no source or generated bytes.
