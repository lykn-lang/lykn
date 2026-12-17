# Iteration07 final scratch proposal CRC

2026-12-17. Read-only independent review of the final CC proposal. No source,
canonical planning, test, server, or browser action was performed.

## Inputs and bounded verification

- Final report `/private/tmp/lykn-p09-s02-cc-iter07-attempt02.G8wqLm/audit-44-final.md`, SHA-256 `1e8d0d36a5a007d2ee93e3143d640f852a0f4af264b1b72a9663386c8772e47f`.
- Final patch `proposed-attempt02.patch`, SHA-256 `a01723cbad0e854e17582b6069367b67ceca71219f552fa538ea840e2c327d60`.
- Exact preimages match read-only source c1fd1b50857146d716f44fd5749bab266d2e9077/tree 1ee3e6430a3b8df280f6d3bc08e94a2253a4ffff. Source worktree status and diff remain clean.
- Exact postimages: main Lykn SHA-256 `2f7a4fca2363793414235ebcc1f156a81e595af82e0e10246d0d1b6be5efa97a`; observer Lykn `a4a84c0b96e170e972954568c85529612a68cd1fa436f1d55a7d857205959109`.
- Scratch compiler outputs: main JS `8c5a705985d0c4ab21e218f2df680d505c8b5062fec54025a9e2bebfb63398df`; observer JS `49a1bc93d333c9f3f0367b1d5a65c4e0e90d7513556ea12ec3cb214cb1d73db4`; both actual pinned Lykn compile commands exited0. The first observer proposal's real compile failure (`unterminated list at 349:1`, exit1) remains preserved as a separate earlier attempt and is not called a pass.
- Independently ran final `git apply --check --verbose` against source. It checked only `examples/htmx-v4/fixture/main.lykn` and `observer.lykn`; no apply/mutation. Exit0.
- Final report privacy correction is present: inherited PATH was not overridden; full unrelated PATH entries are omitted and retained only outside the review archive. Report records absolute compiler path/hash, cwd, exact argv, DENO_DIR unset, exits and logs.

## Review verdict

The final report's44 rows, current native boundary, source/upstream scope and confirmed finding set are factually aligned. It corrects the earlier setup count: request rows1–5 and7–12 produced11 matched ACKs; row6 DataTransfer setup had no ACK; row13 failed only `query.tag`. It corrects the reported PATCH click semantics, row9's earlier target rejection attribution, non-form button submission semantics, status418 request/response body distinction, insertion row ownership, and detached ACK's actual server-side no-request oracle.

The exact two-file patch addresses the nine reviewed items without changing index markup, product behavior, targets, status/body/header predicates or row ownership: F1 tagValues, F2 DIALOG method/defaultPrevented, F3/F4 expected DOM routes, F5 pre/post mode, F6 config cancellation state, F7 inserted GET empty body, F8 ordered first accepted ACK barrier, and F9 missing afterCleanup handling. It keeps no-cleanup special rows, normal cleanup strictness, actual detached click and receipt comparison, and the separate detached ACK. Emitted observer bytes confirm the safe missing-cleanup false value, strict cleanup checks when present, boolean ACK result paths, and async callback's awaited normal ACK before the detached-source flow.

The detached-source helper still initiates its own final ACK without awaiting that promise internally. This does not recreate the reported ordering defect: it runs only after the first normal ACK returned accepted=true, and no later source action depends on the second ACK. The issued operator procedure still must wait for and inspect the second raw HTTP200/matched ACK receipt; a painted label is not sufficient. No native scheduling or profile success is inferred.

Readiness is limited to the frozen scratch proposal and compiler lowering. No tests, parser, package gate, fixture server or browser were run. The first observer compile failure remains evidence; the corrected compile is source emission only. No source application or Operator approval is inferred.
