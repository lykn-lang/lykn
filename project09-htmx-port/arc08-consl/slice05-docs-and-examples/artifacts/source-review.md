# Independent language component review

## Disposition

**ACCEPTED: language source component only**, candidate
`aba8847831bc2bb230711e8a1414549263c335cf`, tree
`2979d8a7257fe84d2ff4f72713de87f20cd962ac`, parent
`75665098d01e55be2446fd36d5ff35107809cecc` on the Slice05 task branch.
The detached clone was clean at review start and end. The commit's two
contiguous co-author trailers were parsed from the physical message. The full
diff from composed baseline `946f61ab31b5a37150b95239f9683890fe0fdc3d` is
38 files; `git diff --check` passed. Relative to the initial reviewed candidate
`75665098`, this correction changes only `docs/guides/00-lykn-surface-forms.md`
and `docs/guides/06-functions-closures.md`.

This is not acceptance of the Book component, the four-row Slice05 ledger, the
whole Slice05, Arc08, or S04's separate product-caller gate. It does not adopt
or repin Project08/Project10 golden records; no golden registry was changed.
Root owns any later language integration, validation and remote action under
its separate authority.

## Corrective review history

At `75665098` I withheld language acceptance for two missed compatible
same-path pairs under CD-02: pure own-field reads from the freshly constructed
plain object in Guide00, and two pure valid literal calls demonstrating the
one- and two-argument `greet` clauses in Guide06. The preserved iteration08
applies only those fixes. The current Guide00 uses raw-value
`consl:log-lines #a(user:name user:age)` and retains the later update and array
logs at their original statement boundaries. Guide06 uses
`consl:log-lines #a((greet "world") (greet "Howdy" "world"))`, so it keeps
both dispatch arities visible and produces two entries. The explanatory prose
now describes the two entries and dispatch distinction.

Both corrected full fences were independently run through the real Lykn CLI
from a fresh consumer with copied staged package bytes and explicit mapping
`@lykn/consl` → `./package/mod.js`. Their stdout exactly matches the canonical
pre-migration native fixtures (both `diff -u` exit 0):

- Guide00 old block54: `Duncan`, `42`, `43`, `[ 1, 2, 3, 4 ]`; corrected
  consumer source SHA-256 `dc0fc0c576edaa8c9cc90fd7090ca2e34c44bacaa71a083f424737a2817deebd`.
  The real CLI emits the non-fatal `unused binding 'updated'` warning for this
  excerpt; the four output entries and exit0 match the native oracle.
- Guide06 old block38: `Hello, world!`, `Howdy, world!`; corrected
  consumer source SHA-256 `ba42685e343c23818aaa34af7936196fcb4b1b8e0719f7bda2ac364e4576aa6b`.

The initial `75665098` is retained as a pre-review candidate, not accepted.
Its full source gate had passed, but the two behavioral groupings above were
missing. Iteration08 explicitly permits retaining the other 31 earlier native
after-comparisons by source/package identity: the corrected commit changes only
the two guide files, and the actual built/staged package module remains exactly
SHA-256 `cabc519aaadb41d64d067c3b693023b433bf28971de6d0d51a90a3af48aa468f`.
The two changed comparisons above replace their old after receipts. Earlier
root native evidence remains attributed to root and is not represented as my
independent execution.

## Independent build and checks

All replay artifacts are in the reviewer-owned detached clone
`/private/tmp/lykn-p09-s05-source-review.1mjylJ/`.

- Exact candidate checkout: `lang/`, `HEAD` `aba8847831bc2bb230711e8a1414549263c335cf`, tree `2979d8a7257fe84d2ff4f72713de87f20cd962ac`, parent `75665098d01e55be2446fd36d5ff35107809cecc`; status clean.
- Real `make check`, exact corrected candidate: exit0, `1711 passed (76 steps) / 0 failed`, documentation suite `485 passed / 0 failed`, `All checks passed`. It also reports 64 current cited documents, 601 accepted historical citations, Clippy pass, format pass, Lykn syntax pass, and 231 linted files with no findings. Complete raw log: `make-check-aba88478.log`; exit: `make-check-aba88478.exit` (`0`). This was an escalated real run after earlier sandbox denials, not a modified recipe.
- Focused exact-candidate gates: Guide00 `103/0` (`focused-guide00.log`), Guide06 `38/0` (`focused-guide06.log`), `skills/lykn/SKILL.md` `12/0` (`focused-skill.log`).
- Real `lykn build` and `lykn dist` both exit0 on the corrected checkout (`lykn-build-aba88478.log`, `lykn-dist-aba88478.log`). Both generated modules have SHA-256 `cabc519aaadb41d64d067c3b693023b433bf28971de6d0d51a90a3af48aa468f`. Staged `deno.json`/`package.json` export `./mod.js`; fresh package-name Lykn consumers ran with the actual copied package and no network.
- On the immediate prior candidate, the unchanged example source passed `lykn check` 26/26, lint 26 files/no findings, and the existing `ported-surface-examples` integration suite 18/18. The exact corrected full `make check` reruns the source-wide syntax/lint/test/docs populations, so these prior focused results are supplementary, not a substitute for its gate.
- Contracts consumer on the prior candidate exited0; eleven deterministic stdout rows matched the supported native reference byte-for-byte. Its timestamp was positive 13-digit and the separate browser client/module GETs matched the recorded root hashes. The correction only changes the two guide files; package, contracts, client, page and browser files are unchanged. Independent GET receipt: `/private/tmp/lykn-p09-s05-review.UL2Qjw/get-receipt.md`.
- The current exact-stage Guide00/Guide06 replay sources, stdout, stderr, and consumer mapping are under `consumer-iter08/`. The package module there has the same `cabc519a…48aa468f` digest.

A default-sandbox full-gate attempt on pre-review candidate `75665098` exited2 at syntax lint with `Operation not permitted`; its exact managed retry passed. Candidate `aba88478` was independently gated with the required scoped managed access and exited0. Both prior attempts remain in the owned temporary logs. A final package refresh command once used paths relative to the consumer cwd and failed before execution; it was immediately corrected using explicit paths, and the two exact candidate consumers and comparisons then passed.

## Semantic dispositions and limits

The full source diff and maintained-site inventory were reviewed. The 17 Project10 modules retain the approved `904b13a5` layout input and have no formatting/golden-registry rewrite; the two threading groups retain exact scalar values and surrounding branches. `examples/surface/threading.lykn` remains unchanged and retains its known pre-output `str is not defined` failure. `examples/surface/contracts.lykn` retains only the approved `!=` and `js:typeof` guard corrections. `data-types.lykn` keeps its two-argument labeled host logs as variadic entries. `showcase.lykn` keeps three direct one-argument calls because the third `(Point)` call throws after the first two logs; an eager array would move that throw before all logs. The inventory records the existing failure and preceding rows. The Guide00 `do` pair remains separate because statement-by-statement sequencing is the lesson; branch alternatives remain separate.

Local-package setup accurately describes the unpublished source package, the generated `./mod.js` export, repository build mapping and fresh-consumer mapping; the declaration is described as a forwarding shim, not useful public types. The browser development shim's actual indirect-eval/static-ESM limitation remains explicit; imported examples use compiled ESM and an import map. D-2612-BSMI stays open for future design work, with no runtime fix claimed.

No Book source, Book build/rendered output or in-app browser interaction was part of this independent language-component replay. No S04 caller gate, language release integration, push or publication was performed.
