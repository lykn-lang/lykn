# Independent Slice01 verification

**Verdict: ACCEPT all six Slice01 rows** on source commit
`fa6441ea9fb2ed74549586e1f4fd9b0825837b33`, tree
`0d202b2bdd288302671e194cd6f4fd94239b7cfa`, assigned baseline
`78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a`.

The actual independent reviewer was fresh context
`/root/consl_cdc/consl_reviewer`, explicitly launched as GPT-6 Luna/high.
CC was the separate `/root/consl_cdc/consl_cc`. CDC assembled this durable
record from the reviewer's final attributed return and directly inspected
its real probe source, full-gate logs and candidate diff. This filename does
not attribute CC's implementation or the reviewer's replay to CDC. Root
separately supplied the actual ChatGPT in-app browser observation.

## Scope, intake and candidate identity

Reviewer loaded the required contracts/current iteration01 and inspected the
intake/readback, full four-file diff and actual generated output. The exact
source population is `project.json`, `lib/consl/deno.json`, `lib/consl/mod.lykn`,
`test/lib/consl_test.lykn`. The implementation matches the 19-key lazy native
getter design, native camelCase keys and default export. It adds no invocation
wrapper, helper, host write, htmx/SSE dependency or unrelated source change.

The original reviewed SHA was `022c541de12ab360e40da89e7dbf5c03374a21dc`.
Reviewer independently found literal backslash-n in its trailer block. Root
authorized a metadata-only local amend; reviewer and CDC independently confirmed
old/new tree equality and parsed the corrected two physical trailers. Earlier
checks retain their original SHA attribution and apply to the final identical
tree; they are not represented as fresh executions after the amend.

Reviewer replayed only in its owned local clone
`/private/tmp/lykn-p09-consl-review-luna/source` and owned external consumer/output.
No source/planning repair, identity config change, remote action or integration
was performed by the reviewer.

## Reproduced checks and evidence strength

| Row | Independent result | Strength |
| --- | --- | --- |
| CS-01 | Real `make build-release`, `lykn build` and `lykn dist` passed; exact 19-key default façade; both generated manifests export existing `./mod.js` | reconciled |
| CS-02 | Focused actual native tests 6/6; extracted call and real variadic output; standalone native table-error name/message comparison exit0; dynamic import plus all 19 member reads preserve every native own key and descriptor field/reference; direct bound emitted code inspected | reconciled |
| CS-03 | Actual count output 1/2/1, cross native/façade timers/groups and omitted-label cases; root's actual browser output independently corroborates cross-boundary state | reproduced |
| CS-04 | Independent fresh package copied from reviewer's own dist, generated-export-derived consumer map, successful real Deno consumer and no-import control; graphs contain consumer+copied root or control only | reconciled |
| CS-05 | Root's actual in-app UI/native-console receipt plus reviewer's exact escalated GET comparisons against independently regenerated page/client/package bytes | reconciled |
| CS-06 | Correct final scoped commit/trailers, no unrelated diff, focused checks and independently captured canonical `make check` exit0; all six rows and bubble-up accounted for | reconciled |

The passive probe is retained at
[fixtures/passive-check.lykn](artifacts/fixtures/passive-check.lykn), with
[actual pass output](artifacts/reviewer-passive-check-result.txt). It compares
`Reflect.ownKeys(console)` including symbols and each descriptor's flags/value/
getter/setter references before and after dynamic import and member reads.
The standalone [table-error probe](artifacts/fixtures/table-error.lykn) ran
outside Deno.test and produced matching actual native/façade Error name/message.
The real Deno.test console did not throw for that invalid table input; this
host difference was disclosed rather than hidden with a mock.

The default-sandbox full gate exited 2 at syntax checking with CLI read
`Operation not permitted` for `test/surface/func_test.lykn`.
[Original log](artifacts/reviewer-make-check-sandbox.log) is preserved.
The same required gate under scoped managed escalation exited 0;
[complete successful output](artifacts/reviewer-make-check-escalated.log) is
preserved. It includes dependency/cited-path checks (64 documents; 601 accepted
historical citations), clippy/rustfmt/syntax, lint 201 files, all Rust suites,
JS/Lykn **1667 passed / 76 steps / 0 failed**, docs **482 passed / 0 failed**,
and terminal `All checks passed`. No bypass flag or weakened gate was used.

## Exact browser and installed-byte reconciliation

Root's [actual observation](artifacts/root-browser-observation.md) was made
before the source commit, so reviewer independently regenerated and matched the
final candidate's exact bytes rather than assuming commit identity. Its own
scoped-escalated GET checks succeeded and matched root's receipt:

| Artifact | SHA-256 |
| --- | --- |
| Page | `cf6b2dc952625b2b4bc879a36b2583413e27567d49696d1593dcd13de4806a48` |
| Browser client | `3d9da45a392cfe08bd6fd349c6e16098663fe5e5ed27a40fa716c9b92d0bece4` |
| Staged/copied/served module | `507051bd207f379debf80a25142429a216785b52bb19ef41f515b03e40987312` |

Initial un-escalated curl attempts exited 7; scoped escalation reached the live
owned server and proved those comparisons. Root independently observed before-
click no-call state, exact PASS DOM after one AX button click, native severity/
format/count/group/timer events and trace attribution to the real browser client.
No substituted browser or console was used.

## Limits, discrepancy dispositions and bubble-up

- Native Error occurrence/name/message were independently compared across
  separate real calls. Fresh errors were not asserted to be the same object.
  Unchanged argument/error identity forwarding is supported structurally by the
  direct native bind implementation; the browser capture cannot expose every
  identity or stack-internal property.
- The `.d.ts` is only a forwarding `export *` shim, with no useful default type
  shape; npm metadata has no `types` field. Acceptance is JS runtime delivery.
- Existing release tip moved 13 commits beyond the approved baseline during
  execution. This is pre-integration candidate acceptance, not validation
  against the newer release. No rebase/integration was authorized or attempted.
- The malformed initial trailers, bad first staged export, wrong literal keys,
  fixture HTTP failures and sandbox-blocked attempts are preserved and resolved
  in the [reproduction](artifacts/reproduction.md), issued iteration, logs and
  root receipt. No currently unresolved production finding remains.

All six opening criteria are accounted for; no deferred/no-op row is hidden.
The source candidate delivers exactly Slice01. Host extras, both helpers, htmx
adoption and documentation remain Slices02–05. Arc CL-01 can close on this
standard-method evidence; CL-04 retains this first delivery increment while
composed later delivery stays open. No additional arc slice or architecture
change is required by this review. CDC's separate retrospective records local
prompting/fixture lessons without substituting for this verdict.

After reviewer's byte checks completed, CC stopped only owned server session
`63525` with Ctrl-C (exit130), then observed no PID7366/no8128 listener and
connection-refused health. Root independently confirmed no listener. The source
worktree remained clean. A CDC process-inspection escalation had earlier timed
out automatic approval; cleanup used the actual CC-owned session instead, with
no remaining blocked action or broad process kill.
