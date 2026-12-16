# Independent Slice02 verification

**ACCEPT all six HM-01–HM-06 rows**, no findings, on source
`877c8cb8bd62be072214baebe655d99368bc5d04`, tree
`e2a4c54c25866fb354d146fc34e94bd07afdf80d`, accepted Slice01 baseline
`fa6441ea9fb2ed74549586e1f4fd9b0825837b33`.

Actual reviewer: `/root/consl_cdc/consl_reviewer`, reused explicitly approved
GPT-6 Luna/high independent context. Implementer: separate
`/root/consl_cdc/consl_cc`. CDC preserved this attributed final return and
inspected actual source/ESM/tests, retained root sources/receipt, and gate
summaries/logs. CDC did not implement this source or relabel CC self-checks as
independent. Root alone performed the actual in-app CUA observation.

## Source and independent replay

Reviewer used a detached exact-candidate local clone at
`/private/tmp/lykn-p09-consl-s02-review-luna/source`, with only owned temporary
consumer/output/log writes. Exact diff is only `lib/consl/mod.lykn` and
`test/lib/consl_test.lykn`; source status is clean and both physical trailers
parsed correctly. No source/planning repair or identity config change occurred.
No integration/rebase/remote/publication/release action was performed.

| Row | Independent evidence | Final strength |
| --- | --- | --- |
| HM-01 | Actual module/ESM inspection, standard 19 regression and focused 11/11; extracted valueOf returns exact native console, task result 42, standalone native table error occurrence/name/message | reconciled |
| HM-02 | Exact root real live-data fixture replay gives 0/7/0, captured getter follows change/restoration, exact descriptors restored; outer Lykn driver confirms prototype unchanged; actual inherited lookup and browser property observations | reconciled |
| HM-03 | Full actual native key/string/symbol order/identity, standard vs projected extra descriptors/enumerability, own/inherited/absent membership and prototype reflection | reconciled |
| HM-04 | Real Reflect false and throwing Object mutation cases; native key/descriptor/prototype snapshots unchanged, private target remains extensible and reflection remains usable | reconciled |
| HM-05 | Independent build/dist, existing generated root export, copied generated-manifest-derived package import, successful fresh consumer/control/error/live runs, exact graphs and page/client/module GET hashes | reconciled |
| HM-06 | Exact scoped commit/trailers, focused check/lint/fmt and independent full make check exit0 with full log; six-row and scope/bubble-up walk complete | reconciled |

Build-release, build, dist, focused11/11, lint2 files/no findings and fmt check
passed in the independent clone. Fresh staged Deno consumer and no-import control
exit 0; graphs contain consumer plus copied module or control only. The retained actual
standalone table fixture passes outside Deno.test; fresh errors are compared by
occurrence/name/message, not falsely assumed cross-call identity.

The exact root fixture is
[root-fixtures/live-deno.lykn](artifacts/root-fixtures/live-deno.lykn), source
SHA `a0aa9b23bb7518a4dda6ab806d945cfa7d5585b7de4e90744aa9b77f5b6b9184`.
Only its explicitly authorized existing writable numeric data slot changes in
one fresh real process; finally restores the exact native descriptor. Reviewer
reused it, with an [outer driver](artifacts/fixtures/reviewer-live-prototype-driver.lykn)
and [actual pass result](artifacts/logs/reviewer-live-prototype-result.txt).
No native console/function/accessor replacement or invented property was used.
The same fixture's real previous-package [negative output](artifacts/root-negative-slice01.log)
fails at missing projected getter before any host-data write.

## Native population and observation limits

Deno 2.9.6 actual inventory: **25 own strings plus 2 symbols = 27 keys**, eight
beyond the standard 19: five functions, indentLevel and two symbols. The browser
observed seven extras. Reviewer explicitly clarified that its initial phrase
“seven current host extras” referred to browser scope; its Deno check covered
all 27. [Actual inventory](artifacts/native-inventory.log) is retained.

Public Deno indentLevel around groups was 0/0/0; no false group-driven liveness
claim is made. The real existing-data witness proves 0/7/0. Deno own descriptors
in this inventory are data descriptors. Its inherited __proto__ lookup is
present/non-own and returns undefined; no accessor kind is inferred from its
name. Native accessor receiver behavior follows the explicit emitted
Reflect.get(host,key,host) path; actual available browser properties were read
and compared by kind/availability where native reads may return fresh objects.
No fake accessor supplied missing host evidence.

Native function results/arguments/errors remain direct bound-native behavior.
The actual valueOf result proves native receiver/result identity; caller/error
identity properties not directly exposed by the host are supported by emitted
code inspection, not fabricated runtime receipts. The staged `.d.ts` remains
only an export-star forwarding shim, not useful default-export types.

## Full gates and exact final bytes

CC's complete [gate log](artifacts/logs/make-check.log) exited 0 on the committed
tree. The reviewer independently ran the same canonical gate. Its first default-
sandbox attempt failed reading `test/surface/func_test.lykn` with EPERM and
exit 2; [blocked log](artifacts/logs/reviewer-make-check-sandbox.log) is preserved.
Scoped managed escalation of the real gate passed exit 0, with
[complete output](artifacts/logs/reviewer-make-check-escalated.log): cited paths
64 docs/601 historical citations, lint201 files, clippy/rustfmt/syntax, all Rust
suites with zero failed/ignored, **1672 JS/Lykn passed (76 steps), 0 failed**,
**482 docs passed, 0 failed**, terminal `All checks passed`. Focused lib checks
supplement the Makefile's existing omission of lib from its source traversal.
No bypass or broader wrapped runtime permission was added.

Independent fixture regeneration and three scoped-escalated GET comparisons
matched exactly:

| Artifact | SHA-256 |
| --- | --- |
| Generated/served page | `5e02f9b890b1cefb17951f7799d0f22f7848e56c6ab1b9fb1c56ea7a09360220` |
| Compiled/served client | `9837190ace2377d89b1339efd6b5f8c4ee73333d8c2da52ae45c9e488d8eefba` |
| Staged/copied/served package root | `d5cb064354d01ee481c9bb2ea796f7e130afd19206ff5ec1c210a0f01ba34550` |

Initial un-escalated curl exit 7 was a localhost sandbox block; escalated GETs exit 0.
Root's [actual in-app receipt](artifacts/root-native-observation.md) records
fresh tab 3 at 08:32:14 CST, initial Ready/empty native capture, one AX Run checks
click, exact PASS text with 19 standard/7 extras/task result 42/memory/symbol/absence/
intact descriptors, and native count 1/2/1. Reviewer did not use CUA and does not
claim root's UI observation as its own. Independent exact final byte equality
ties that earlier live candidate observation to this source commit.

## Closure and bubble-up

All six opening rows are accepted without hidden deferral/no-op. Source scope,
actual artifacts, issued initial prompt and downstream exclusions match the
plan. CL-01 is retained with standard regression, CL-02 can close on this live
host evidence, and CL-04 remains open for later helpers/htmx composition. No
new architecture/slice is required. This is pre-integration acceptance at the
approved baseline; newer release changes remain a separate authorized replay/
integration decision. Slices03–05 are not started.

After reviewer GET completion, root stopped only its owned TTY session 75303
on port 8129 with Ctrl-C (observed exit 1 and ^C), then observed no listener
(lsof exit 1). No source file changed. The compatibility cwd is kept until
closure/remaining tool commands finish. No browser or server work remains.
