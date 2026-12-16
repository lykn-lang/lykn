# Slice01 closing report

**Current status:** Closed by CDC after the fresh Luna review in
[cdc-verification.md](cdc-verification.md). All five scoped ledger rows are
done. The source remains unchanged at the selected `72c7e3e5` pin.

**Preserved CC submission:** The following original report and proposed row
dispositions describe the CC handoff, when independent whole-slice review and
CDC closure were pending. The final CDC reconciliation follows it below.

## Scope and result

The Operator authorized Slice01 only: verify issue #9 at the selected compiler
pin, then carry owner-local typed ADT behavior through the actual `lib/htmx`
build/dist and browser delivery paths. The dedicated source worktree was
`/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc07-slice01`, branch
`codex/project09-arc07-slice01-adt-witness`, pinned at
`72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830`. It was clean before and after the
work. No source compiler or test files were changed, no commit was made, and no
integration, publication, remote action, or Slice02 work was performed.

The native CLI built successfully from that exact pin with Rust/Cargo 1.97.0.
The public API route imported `packages/lang/mod.js` from the same pin. Its
`packages/lang/deno.json` maps `astring` to `npm:astring@^1.9.0`; the checked-in
lock and actual Deno graph resolve `astring@1.9.0` in the real cache. The pair
fixtures were recovered from immutable Project08 commit `1a1cb052`, not from a
later sibling checkout. The later observed sibling tip `0ad98903` is provenance
only and was not used as the build source.

Both original exported/unexported forms compiled and printed `42` through the
native and public compiler routes. Both stronger forms printed exactly
`[42,["getter-text",29],["a","b"],"guard-fallback"]`. The real Lykn
comparator accepted the four expected outputs and rejected expected value `43`
with exit 1. It compares payloads after trimming surrounding whitespace. These
results support a selected-pin same-module #9 pass; they do not establish
package delivery by themselves.

The actual Arc01 Slice02 `lib/htmx` fixture was copied to a fresh scratch home.
Its root, opt-in SSE entry and sibling helper remained in place. A separate
owner module used an inline exported typed ADT and owner-local matches, exposed
through an ordinary root function. Real `lykn build` and `lykn dist` both
exited 0 on the final clean build. A fresh consumer copied from the final dist
matched it byte-for-byte by `diff -qr` (exit 0). Root-only, root-plus-SSE and
no-entrypoint controls executed from that consumer; their actual import graphs
contained respectively the staged root/helper/owner without SSE, the same plus
SSE, and no package import. Native and public owner compilation both executed
the witness and returned the stronger exact value.

Generated `.d.ts` paths were present, but `mod.d.ts` and `adt-owner.d.ts` are
same-basename forwarding shims. The generated package maps Deno root and SSE
exports to JavaScript, and its `package.json` has no `types` field. The
consumers exercised staged JavaScript; this evidence does not prove substantive
typed declarations or a declaration typecheck. The result covers owner-local
matching only and makes no imported-constructor matching claim.

The actual staged consumer produced browser ESM and classic IIFE bundles. Both
real Deno bundle commands exited 0, bundling four modules, with Deno's
experimental-bundler warning. The Lykn-authored loopback server returned HTTP
200 and `text/javascript; charset=utf-8` for both bundle paths. Root's separate
ChatGPT in-app browser context navigated to both pages and observed the exact
strong result under headings `Lykn ADT ESM witness` and `Lykn ADT classic
witness`. Root independently hashed the served JavaScript bytes; they matched
the generated bundle hashes. This is the actual in-app observation, distinct
from the CC's Deno execution and curl receipt.

## Proposed ledger dispositions

| ID | Proposed CC disposition | Evidence and limit |
| --- | --- | --- |
| HW-01 | Done, attested | Exact source pin, historical compiler distinction, native binary identity and public dependency resolution are recorded in `artifacts/reproduction.md`. |
| HW-02 | Done, attested | Native and public original/strong pairs plus the same-comparator negative case passed. Fresh reviewer replay remains required. |
| HW-03 | Done, attested | Real build/dist, copied fresh consumer, entrypoint controls, owner-local runtime and generated declaration path observations passed. Declaration shims are not useful typed API proof. |
| HW-04 | Done, attested with independent browser subclaim | ESM/classic bundles and served hashes match; root reports actual in-app navigation and exact rendered values. Fresh reviewer replay remains required. |
| HW-05 | Open | Independent full-slice review, final discrepancy/scope walk, ledger update, and CDC close/bubble-up remain pending. |

CC does not close the ledger. A fresh reviewer must replay every proposed done
row and record its own verdict; CDC owns final row reconciliation and closure.

## Attempts, limitations, and gates

The first package build attempt exited 1 on an unterminated Lykn route list. A
later inspection found the witness server's initial scratch-root assumption was
wrong. The Lykn server source was corrected and only the owned scratch generated
output was cleared before the clean successful build/dist rerun. The first
loopback server start exited 1 with `PermissionDenied`; the authorized same
narrowly scoped loopback command then started successfully. These attempts and
their actual outcomes are retained in `artifacts/reproduction.md`.

The selected-pin native build plus the explicit pair, package, consumer and
browser gates were run. `make check` was not run because no compiler or test
source changed. This evidence-only slice is not a full compiler audit or
complete htmx parity claim. The browser witness proves delivery of the fixture
through real staged bytes, not that the current htmx product has an ADT-bearing
path. The experimental Deno bundler warning and forwarding-only declaration
shims remain limitations.

## Bubble-up to Arc07

The selected compiler pin passes the witnessed same-module #9 cases, and an
owner-local typed ADT witness survives real package build, dist, fresh consumer
imports, and both staged browser formats. No compiler discrepancy was found in
this bounded evidence. There is no basis here to claim imported-constructor
matching, useful generated TypeScript declarations, or full htmx port parity.
The evidence can inform Arc07's compatibility assessment; it does not by itself
amend the arc plan or authorize a product/compiler change. CDC should decide
whether those limitations require a later scoped slice. Slice02 remains
unopened.

## Durable evidence

`artifacts/reproduction.md` records intake, commands, versions, observed exits,
warnings, hashes, runtime outputs, graph observations and limitations.
`artifacts/fixtures/` contains the authored Lykn pair, comparator, public driver,
owner, consumer and browser/server source. The unchanged Arc01 sources and
immutable Project08 fixture provenance are cited there. Generated build,
consumer, graph and bundle files remain under disposable
`/private/tmp/lykn-p09-s01-run.0gtAHP/target/`; the loopback server remains
available for the independent reviewer until CDC releases it.

## Final CDC reconciliation

Sol 6.1/high CDC accepted the fresh reviewer's independent verdict and reconciled
the five opening rows against the actual evidence:

| Row | Final status | Independent basis |
| --- | --- | --- |
| HW-01 | done | Clean exact source, independently rebuilt native CLI, public source and real tool/dependency identities; historical pins remain distinct. |
| HW-02 | done | Eight native/public pair executions and the same-comparator negative control; getter order, once-only reads, renamed fields and fallback observed. |
| HW-03 | done | Independently reconstructed real build/dist, copied stage, three fresh consumer controls, graphs and both owner compiler routes. |
| HW-04 | done | Independent byte-identical ESM/classic rebuild and HTTP hashes, composed with root's actual in-app observations of those bytes. |
| HW-05 | done | Fresh full row/scope walk, discrepancy reconciliation, artifact review, bubble-up and [CDC retrospective](cdc-retrospective.md). |

All five are accounted for; none is deferred, no-op or silently dropped. The
review record distinguishes reproduced checks from root's actual browser
observation. CDC corrected one transcribed declaration checksum and the output
home summary after CC handoff; the reviewer independently verified those
metadata corrections. No source or generated byte was changed by the repair.
The build owner declaration contains substantive fields/signatures, while the
dist declarations are forwarding shims. No typed staged consumer is proven.

The two source forms comprise four cases per compiler route, eight executions
in total. Generated output lives under both the CC scratch `target/` and
`package/target/` homes named in the detailed reproduction. Independent Cargo
output is also in `/private/tmp/lykn-p09-s01-review-target`; its separate debug
binary hash is recorded in the review. The temporary server was stopped after
reviewer release; `kill` exited 0 and the health check then returned connection
refused (curl exit 7).

Durable supporting artifacts are `artifacts/reproduction.md` and the fourteen
authored Lykn files in `artifacts/fixtures/`. The unchanged Arc01 fixture and
immutable Project08 pair remain referenced at their original homes. First-class
plans, both preserved CC prompts, ledger, close, independent verification and
retrospective remain in this slice root. Generated binaries, modules, graphs
and bundles are not part of the planning commit. The exact source is unchanged;
CDC's local planning commit contains only the explicit Slice01 close/evidence
paths and scoped Arc07/Project09 status updates.

### Final bubble-up and endpoint

Slice01 delivers the arc's promised compiler/package witness at its explicit
verification pin. HA-01 and HA-02 now have reproduced/reconciled evidence. The
later observed `0ad98903` is a direct test-only child of `72c7e3e5`, not a second
tested pin in this slice. No compiler regression or imported-ADT caller was
found in the bounded witness. No structural arc-plan change is required.

HA-03 and HA-04 remain open. Slice02 owns the htmx product caller or justified
no-op, and Arc05 owns actual port/release composition, any stronger typed
consumer promise and revalidation on a changed compiler pin. Those obligations
are retained, not discharged by this fixture. The Operator's Slice01-only
Autonomous endpoint is reached; no Slice02 or arc closure is started.
