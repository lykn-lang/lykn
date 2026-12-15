# S04 iteration-budget decision

2026-12-14. **Current state: iteration07 returned; another scoped decision is required.**
Source is clean at `64fad26585cd05e5af600196081708890e6c62ef`, parent5eb2677a,
on the assigned S04 branch/worktree. Only the two allowed fixture files changed;
product, exact URLs, response bytes and all37 old assertions/waits are unchanged.
The upstream-only prerequisite returned40/42, so candidate ESM/classic were not
run. No eighth correction, observer change, repeat or further variant is issued.
All TR rows remain open and timed11 remains gated on independent full S04 acceptance.

## Post-07 evidence and proposed acceptance decision

The one native streaming-body variant returns actual no-store headers while
holding the exact `Requests: N` body. Root observed one native Run and eight
authored programmatic input clicks on the upstream111 page. **All37 preserved
assertions passed**, including the pre-release owner pairs a,b then a,b,a,b,
manual release composites and exact target text Requests:1/2/3/4. Two of the five
new evidence checks failed; the full42-check run remains failed:

| Check | Actual | Disposition |
| --- | --- | --- |
| TR01-changed-111-headers-first-pair | `[[],["pending","pending"]]` | Failed: no native XHR state2 snapshot yet at the existing first checkpoint |
| TR01-changed-111-headers-second-pair | `[[],["manual","manual","pending","pending"]]` | Failed: no native XHR state2 snapshot yet at the existing second checkpoint |

The held-body checks passed: target empty before first release and Requests:2
before second release. All four actual XHRs eventually exposed status200,
no-store HTML/chunked headers and state2-to4 timing deltas of0.20/0.30/0.20/0.40ms.
That final observation does not turn an earlier empty snapshot into an early
header callback. No browser-internal cause is established by these results.

Separate real curl warm-up `s04-iter07-warm-manual-3` recorded HTTP200/no-store/
HTML UTF-8/chunked headers while the origin record was pending and no body output
file existed. Manual release returned200; curl exited0 with exactly Requests:1
and the final record was manual. Earlier keys warm-manual and warm-manual-2
genuinely timed out; the second too-late release returned409. Those outcomes stay
preserved. The curl wire observation and browser callback observations are
different evidence and neither substitutes for the other.

Root independently read final upstream count4 and all four owner records,
correct real GET/HX headers/empty entity and manual releases. Its raw history
`/private/tmp/lykn-p09-a03-gate.ssmkTR/p07-upstream-history.json` SHA256 is
`b8eacd6cff79cd80276932b3c6bb27b5edb23173b9024e734c771ff7427e524c`.
Intended ESM/classic counters remain0/null. The released owned8118 server was
stopped, exit130, and its port verified free. Source stays clean and frozen.

Both actual driver graphs linked with all3/5 concrete HTTP modules freshly
downloaded and the new header assertion ID present. Global bundle SHA256 is
`ff08ee35d4ed3a76e579f83d3241de86f8b171c1eede52cde18b21607585c658`;
ESM is `addb6159058651c89570e5e09bcfb4bb5b039a9c456e062bc2e8ff5d58b88f07`.
The first prefix-reload attempts used stale p06 modules and are non-applicable;
the working preflight uses explicit concrete URL reloads or a truly fresh cache.
Root's exact64fad265 standalone no-dist suite passed1662 tests/76 steps, exit0;
canonical `make check` passed the same corpus plus482 documentation tests and
build/lint, exit0, with its detached checkout clean. Primary
[root receipt](root-ui-receipts.md) SHA256 is
`e0b7e804521e6d2e1f28c68c7527b86f2df2d870922f3f0b9792f1a84bd18262`.
The distinct reviewer independently confirms the native stream/oracle-preserving
scope and the failed upstream hard gate; curl early headers do not establish
earlier browser callback exposure. Its report retains the bounded hold and does
not accept a TR row or authorize a replay.

**Recommended explicit decision:** keep immutable64fad265 and all failed
observations. Make the two new native-XHR pre-release header-exposure checks
diagnostic, with their failed upstream values retained, rather than mandatory
product-parity predicates. Keep all37 original assertions, actual origin
pending/manual records, both held-body checks, final XHR completion and actual
curl headers-before-body proof mandatory. Authorize only fresh ESM/classic111
replays on the same bytes, followed by distinct review and then the remaining
original S04 witnesses. This changes the added verification scope and is not
approved yet. It does not claim42/42, repair a product defect, remove old failed
evidence or authorize another source variant. Record candidate diagnostic values
as observed without assuming that they will match upstream.

Alternatively retain the current mandatory42-check condition and hold the
slice; a further transport or observer investigation would need separately
bounded authority. No such investigation is commissioned here. Neither option
waives the full45+15 assertion walk, package evidence, final gates or independent
S04 acceptance before timed11.

## Preserved approval for iteration07

2026-12-14. **Then-current state: Operator approved the single iteration07 variant.**
The Operator approved the headers-first, held-body111 fixture against upstream
first; only if it passes may root verify ESM and classic in-app. Same Autonomous
roles continue. The budget is seven explicitly recorded passes, with six prior
rounds preserved. Exactly one native streaming-body variant is authorized;
same URLs, bodies, product and prior assertions stay unchanged. CDC issues
iteration07 before source edits. S11 still requires independent S04 acceptance.
The weaker acceptance-scope option below was not selected; no eighth correction
or additional variant is authorized.

## Preserved post06 hold

2026-12-14. **Then-current state: iteration06 executed; another decision required.**
The export repair and both complete driver graphs are verified, but the approved
replay produced three failed case111 assertions in each mode. No further source
change, repeat or additional iteration is authorized. The earlier approval and
decision packet below remain preserved.

## Post-06 evidence and next bounded option

Source is clean and held at `5eb2677ad25af4976ba4fd84e96dccc7bdd65e75` on the
same task branch/worktree. The entire delta from98d2 is the approved one-line
runner export. Both actual HTTP driver graphs now link (three/five modules), and
root's exact standalone no-dist and canonical Make gates passed1662/76 plus482
documentation tests, exit0 and clean. There is no production runtime delta.

Root executed exactly15 fresh in-app pages, one native Run each. Twelve pages
passed; case111 in all three modes was34/37. The actual aggregate is330/339,
not the predicted342. These identical failures remain failed:

| Check | Actual | Expected |
| --- | --- | --- |
| TR01-changed-111-wire-owner-pair-first | owner list a | One request per owner, arrival order unrestricted |
| TR01-changed-111-wire-owner-pair-final | owner list a,b,a | Two requests per owner, arrival order unrestricted |
| TR01-changed-111-final-pair-released | false | true |

Here a/b are the exact IDs `arc03-changed-owner-111-a` and
`arc03-changed-owner-111-b`. The last Boolean also includes a pre-release
fourthCount===4 test; it does not isolate a failed release. Direct final history
in every mode contains all four owners a,b,a,b and all four manual releases,
with the correct actual GET paths/target. All15 final counts matched1/1/2/4/2
per mode,30 GET total. Root observed synchronous configRequest order a,b,a,b and
target text Requests:1/2/3/4. These are bounded underlying observations; case111
is partial, not37/37 or accepted as a whole.

Current [root receipt](root-ui-receipts.md) SHA256 is
`19cfc93f2464c5d5843e0dba83621eafee833175e70164f983df9725a90553e7`.
The exact failed IDs/values, raw endpoint copies and gate identities are there.
CC reproduction update is local commit
`af373c0ceee5f1e15a69b54c1fdc9cc3c1dbf053`. Source and generated output are
unchanged after replay; all owned verification servers are stopped.
Distinct reviewer checkpoint is local commit
`7c2942c095ef62539c47b30496a076ca6be32ff1`, report SHA256
`ed7f561d3c098ea4c791afc923dff339bd75bf113321ad5618a4a31931e251e7`.
It verifies the export/link repair and preserves the unresolved111 boundary;
it does not independently accept any TR row or authorize a trial.

The runner waits for two same-URL arrivals before releasing either complete
Response, then repeats for count4. The current origin withholds headers along
with bodies. A response-header/transport barrier could explain why the
pre-release history has one/three entries while later direct history has all
four. This is a hypothesis, not a proven Chromium cause or htmx defect.

**Recommended next decision:** authorize one bounded fixture-only protocol check,
with one native Deno streaming-body variant. Keep the exact URLs, stimuli,
HTML bytes, product code and all failed assertions unchanged. Return genuine
no-store response headers while holding only the body; release the exact body
bytes through a real ReadableStream and preserve manual/timeout records. Observe
actual XHR header arrival and both real pending request records before releasing
bodies. Merely constructing a stream is not evidence that headers were delivered.

This needs explicit Operator agreement beyond the exhausted six passes: scope,
one-variant limit, actual substrate, consumer and stop condition. CC would own
only the fixture transport/necessary observers, root actual CUA and exact gates,
and the distinct reviewer the independent judgment. First test the prerequisite
with upstream; if both pending requests cannot be established before body
release, record the result and stop without more variants. If established,
perform the specified three-mode111 replay and independent applicability review
of the12 unchanged-case proofs, plus exact final gates. No product change,
query nonce, synthetic XHR/header event or weaker oracle is included. No trial
or iteration07 prompt has been issued.

**Separate, weaker scope option:** the Operator could explicitly accept only the
existing original count/text/config observations as bounded product evidence,
leaving the three pre-release diagnostics failed and unresolved under a named
owner. This changes the assigned verification scope and cannot be adopted by
CDC/CC or represented as37/37/full S04 acceptance. Any such disposition needs
an explicit amended criterion and retained obligation; it is not a repair.
The full core denominator and remaining S04 witnesses stay open either way.

Until a decision arrives, only record consolidation and read-only assessment
continue. All six TR rows stay open and S11 remains gated on independent S04
acceptance. The total completed correction count is six, with no reset.

## Preserved approval for iteration06

The Operator approved one fixture-only extra round on resumption. It permitted the
specific export repair, both actual HTTP driver linkage checks and all15 in-app
changed-case replays under the same selected roles and Autonomous Mode. CDC
issues preserved iteration06 before source edits; the total limit is now six,
with the original five-pass history intact. This is not slice acceptance or a
waiver of any remaining S04 criterion. S11 still requires independent S04 acceptance.

## Preserved pre-06 isolated failure

The clean task branch `codex/project09-arc03-core-parity-s04-verified` is held at
`98d2bfd7e5faa1e69c1b6c8920942260f83a88c7` in
`/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc03-core`.
The new driver imports `runChangedDom`, but the runner's final export
list omits it. The function is defined in generated runner.js at line1192.
Source runner.lykn line2116 and the served compiled export list agree; both
driver sources import the missing name. This is a fixture module-interface
defect, not an observed htmx production discrepancy.

Root's first actual upstream changed-case page remained Ready after one native
Run attempt and eleven seconds, with a real module-link SyntaxError. No changed
programmatic action or request executed. All15 intended mode/case receiver keys
were independently read as count0/request:null. The proposed342 changed-case
observations are unexecuted, not failed assertions or passes.

Primary evidence at that checkpoint: [root-ui-receipts.md](root-ui-receipts.md), SHA256
`89382b05ced00306c6029a28a7d76b33b902f0a86d7285f1a9b43c2d99d6fe1c`.
The earlier exact browser-failure checkpoint is local planning commit
`8a9cd2d89733fb40047f1c0850dacc8213c21dac`. CC's unaffected reproduction update
is local commit `d60f2373bed2f7503feee0d7cf64a2343420c486`.

## Completed unaffected checks

- Root's exact98d2 standalone `make test-suite`, initially without generated
  dist, passed1662 tests/76 steps, exit0. Exact canonical `make check` also
  passed1662/76 plus482 documentation tests and build/lint, exit0, clean checkout.
- Ordinary Deno `check` passed. Root separately bundled both real HTTP driver
  graphs, resolving runner/cases and the ESM package modules with no runner
  externalization. Both exited1 with the missing named export: global driver
  line1:82 and ESM driver line2:82. These actual checks detect this failure before
  browser interaction. Root stopped its disposable8121 server afterward.
- The real driver-graph command used pinned Deno2.9.6 with
  `bundle --no-config --allow-import=127.0.0.1:8121 --platform browser --format esm`
  on each actual HTTP driver URL, with ignored output. It is a resolved-module
  check, additional to the retained local syntax checks, not a replacement gate.
- No `lib/htmx`, project manifest or lockfile delta exists from the independently
  packaged beeb8 snapshot to98d2. Actual runtime/IIFE hashes remain4aade131… and
  34450eeb…. Prior bounded package and browser evidence retains its own pins;
  it does not establish the unexecuted changed cases or close a TR row.
- CC stopped only its owned8118 server; source/output remain frozen. Root's
  other verification servers are stopped. No new product or fixture work runs.
- The distinct Luna6/high reviewer independently checked the exact mismatch and
  package-proof applicability, recording the gate/failure boundary in local
  report commit `57b2a1252915c84fbbb3a9417c6c28aa1ec5e965`. Its report SHA256 is
  `b90ce5157bbf82277fdd35eedd921f3703bced8118e5e63a3afddd46f7de20c6`;
  no TR row or extra correction is accepted by that report.

All six [TR rows](../ledger.md) remain open. S11 and its dependent source work
cannot start before independent S04 acceptance. The preserved22/13 parser/cache,
native cancellation/default/focus and affected S01/S03 proofs remain bounded
successful observations, without becoming full45+15 acceptance.

## Why the decision is required

The installed collaboration-framework3.2.0 routes iteration limits to project
management. Its `03-planning-top-down.md` says: “At the cap without convergence,
surface the need for re-scoping or an explicit operator decision rather than
silently issuing more work.” The Autonomous assignment/refinement rule says:
“Pause and surface an exhausted budget rather than looping indefinitely.”

Iteration05 is already the fifth correction. A new frozen fixture failure now
requires an explicit decision. The original continuous Autonomous authorization
does not erase that limit. No iteration06 prompt has been issued, and no new
slice, contributor label or workflow change resets it.

The omission was visible at the source export boundary. CC's bundle check marked
runner as external, so it did not link that interface. CDC's freeze review
verified scope, trailers and hashes but missed the new import/export mismatch.
Root's actual browser and full HTTP graphs exposed it. This is a concrete
preflight gap; neither extra documentation nor the green stock suite cures it.

## Preserved proposed correction, subsequently applied in06

Only this source footer needs changing to repair the isolated link defect:

```diff
--- a/examples/htmx/arc03-trigger/runner.lykn
+++ b/examples/htmx/arc03-trigger/runner.lykn
@@
-(exports run run-native-regressions run-native-cancellations run-parser-cache-vectors)
+(exports run run-native-regressions run-native-cancellations run-parser-cache-vectors run-changed-dom)
```

No production runtime repair, compiler change, acceptance reduction, source
integration or remote action is proposed.

## Requested decision and re-entry

**Resolution:** the Operator explicitly approved the fixture-only round described
above. The required next assignment is `../cc-prompt-iteration06.md`. The
proposal/alternatives below retain the original decision context; its pending
language is superseded only by this bounded approval.

Recommendation: explicitly authorize **one fixture-only additional refinement
pass**, recorded as iteration06 with a total budget of six, while preserving all
five prior prompts and observations. Keep the original S04 scope and full
acceptance contract. The first concrete action is the footer change above.
Original remaining once/form/filter/from/target/inheritance witnesses, README
truthfulness, final gates and independent review remain required; no new core
feature or parity waiver is added by this request.

After approval is recorded, CDC must issue a distinct preserved iteration06
prompt before CC edits. It must require compile/emitted-output checks, actual
resolved HTTP bundling of **both** drivers without externalizing runner/cases,
fresh served hashes/counters, and the actual three-mode changed-case replay.
Use a fresh HTTP module cache or explicitly reload only the owned loopback URL
prefix so a previous cached runner cannot masquerade as the repaired output.
Stock no-dist/Make checks and independent final source/map acceptance still apply.
Keep Sol6.1/high CDC, Luna6/high CC and distinct Luna6/high reviewer, the existing
dedicated branch/worktree and explicit path ownership. All authored tooling stays
Lykn; no Python execution or temporary parity exception is permitted.

If another corrective return is needed after that additional pass, stop and
surface the new decision; do not silently add another round. Alternatively, the
Operator may hold S04 and explicitly re-scope the remaining work while retaining
every obligation and its budget provenance. Until a decision arrives, only
authorized evidence consolidation and read-only assessment may continue.
