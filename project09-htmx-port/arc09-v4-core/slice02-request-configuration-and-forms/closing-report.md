# Project09 Arc09 S2 — iteration10 return

## Candidate and source delta

- Source worktree: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`.
- Commit `9145caeaf64fe6dde479f4fb329412ad6a8ed92f`, tree `9906f4ab453c1df5c7052a265d0208d4ea38edac`, parent `20296532f98ee4abb2be3b42655e24b7054a83d5`; clean after checks. Only source path changed: `examples/htmx-v4/fixture/observer.lykn`, one approved predicate operand from mutable `source-id` to request snapshot `snapshot:sourceId`.
- Final observer SHA-256: `8d281b51089cf8157ef15dea0b1a794413e1f0bf9c9cf8472dd4dced8d33b996`. Runtime main stayed byte-identical at `c402df62422df2a5178dbe31b29a20342a9f188bb649cc56fc670b45d00cccb2`.
- No source edits followed this one-line commit. Source `target/release/lykn` stayed SHA `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`; the independently retained before-check copy compares equal. `Cargo.lock` stayed `0a37e2c41f5033ecb4e27717bc759072b00a10d262d2fb9a0671019527583772`; `deno.lock` stayed `89a16852b41ef458c283c0ec88d49f82b9a158f61f9c88df9d83692754afc8dc`.

## Source and package checks

- Focused Lykn observer check and lint both exited 0. A full copied example workspace matched committed example inputs outside generated `target/`; actual standalone `lykn build` exited 0. Native pinned esbuild 0.25.5 parsed the changed observer output, exit 0.
- One full `make check` was completed at commit9145/tree9906. The default-sandbox invocation exited2 at `make clean` because the sandbox denied removal of ordinary owner-writable `bin/lykn` and `bin/`; no test/build phase ran in that attempt. The same unmodified command was rerun once at the narrow elevated boundary, exit0. Its log records 1,775 suite tests and 486 documentation tests passed, dependencies current, cited paths valid (64 documents; 601 historical citations accepted), and “All checks passed (build + lint + test).” The elevated full-check stdout/stderr are in `make-check-02.stdout` and `make-check-02.stderr`; hashes are `b035f08ea30bdaa073d05660fcf547e7be2b834f720275c4d787e801e46e7276` and `fd83487c4d38cf7d8e9828a29b9f3561ef87b5b8a20b6c3f3accc555d4937593`. The first failure is retained separately as `make-check-01.*`; no permissions were changed.
- The original classic artifact in root06 had SHA `96646344aab7af9d47a2df0075bdd9edd1b2e1487fdd8774c7115f7ce7e8a608`; it failed candidate-classic startup with SyntaxError before any click. Raw receipts and served bytes are preserved.
- Under explicit Operator authorization, pinned Deno2.9.6 ran the prescribed `deno bundle --format iife --platform browser` over the exact staged `target/lykn/dist/htmx/browser.js` and its unchanged transitive `runtime.js`, `v4-runtime.js`, and `v4-hcon.js` inputs, all byte-identical to root06. The initial default-sandbox bundle attempt exited1 because Deno could not resolve its declared `@esbuild/darwin-arm64@0.25.5` download. The same pinned Deno bundle recipe with distinct lock/output/log paths and normal declared dependency retrieval at the narrow elevated boundary exited0 and emitted a 45,595-byte IIFE, SHA `3114d824c66b2ec740b5aa7215b09b888c9b1167de3fa905d4f8bc1ac4d1922b`, with four modules, `globalThis.htmx = htmx`, and no import/export statements. Deno left the local-only owned `bundle-02.lock` unmaterialized. CRC independently cleared these exact output bytes. Nothing was hand-edited.
- Root07 contains 27 files; recursive diff against immutable root06 reports only `candidate/classic.js`. Root07’s external relative manifest SHA is `5480b4d7b5dfd1804ef554c24c79d294f74caba96bcc6064555c202bb3a02177`. Both root06 and root07 manifests passed after shutdown.

## Native outcome

The root performed all 41 default actions and three startup profiles on each of four fresh mode processes, with the approved same-process ordering. Every final mode passed the complete 44-case operator matrix:

| Mode | Default run | Prefix profile | No-inheritance | Append profile | Outcome |
|---|---|---|---|---|---|
| Upstream ESM | `977bc7a3-90ad-4d11-8a5b-e0d2687b6aca` | `65a3983e-4f1e-4aeb-a7b6-3e49fb92f924` | `2fc02440-f082-4e54-af55-d22bb1e3e825` | `3f81af9c-fefd-4b82-a0ee-773300dada02` | 44/44 pass |
| Upstream classic | `0459d541-4888-4d89-b52d-cf3c879e8363` | `23f5c48f-a60d-447b-9ae8-c61a8d4ed852` | `163ad41d-3194-4af6-b369-e6832b4d8ac2` | `85257ce9-e621-4cef-baeb-d4ef402f38a6` | 44/44 pass |
| Candidate ESM | `d20ec4b0-a4c1-4458-ab54-a37c1d26d89e` | `1293e190-dbb0-4ad5-a79a-2c4ea2dd60bf` | `488f7296-7887-4515-9d06-bff316cf30b9` | `8fb566b7-88ab-4818-adb9-e627cf57c07f` | 44/44 pass |
| Candidate classic (recovered root07) | `f248494c-c1eb-4a07-a693-5fbe0e459f3d` | `85af856c-852c-4f03-b5f9-dec73397c8d0` | `8d0064a8-b47a-4292-b13f-42e9f18fe416` | `874d0b1b-319e-49a0-b2b8-4963b296840d` | 44/44 pass |

Each passing default finished at global count30 with 39 matched ACKs, 30 application entries/completions and 31 finally records; row41 completed without ingress. Each mode ended at 43 matched ACKs and global count33. Prefix generated two valid ACKs: the ordinary request ACK preceded the real detached-source ACK; the request target changed while the stable request source identity remained correct. The no-inheritance and append controls each produced the expected ACK and one request. Root recorded and checked the global prefix at each stage; full+compact raw receipt pairs are retained for each mode’s default and final append cutoff. Browser console was clean except for the expected malformed-input event path, which passed its case.

The failed root06 candidate-classic startup `de7656c1-3b75-4135-946c-8f90c005fd04` is a preserved served artifact-format startup failure over HTTP200, not a native case result: SyntaxError before application actions, zero app ingress, and no retry on root06. The actual Deno-generated replacement was installed only in new root07, independently guarded, then passed all44.

## Scope, denominators and handoff

- The frozen case population is 356 unique IDs (312 original working IDs plus 44 additions); the full exact-ID crosswalk is included in disposition-inputs/working25-exact-ids.txt and added44-exact-ids.txt, with owner mapping in disposition-proposal01-cc.md and disposition-proposal02-cc.md and corrections in disposition-checkpoint02.md, selector-owner-review02-crc.md, and denominator-review01-crc.md. All 128 exact reference paths and all 23 `HtmxConfig` fields retain owner/evidence dispositions; the existing corrected aliases use the exact `01-attributes` reference paths. No denominator is inferred from “44 native cases.”
- The 5 pollution-oriented HCON cases remain source-only guard evidence, not runtime exploit claims. Of the 35 `__findAllExt` IDs, five actual shared-selector overlaps have native controls; 28 remain unrun in total: case234 plus the other27 shared-helper variants. The other27 are assigned to S10 assembled validation with S05/S06 consumer cross-references. One-argument internal `__findAllExt` and public `findAll` API cases remain S09-owned; case234 is a known request-relevant but unrun witness; S2 remains the source-primary owner and S10 is the assembled validation owner, and case242 disconnected-helper coverage remains distinct from detached no-ingress. Lifecycle/header events 136/148 are S03 primary with S05 dispatch cross-reference; historical case11 is S05 primary. The included exact rosters, both proposals, checkpoint02 and corrected CRC reviews are the detailed mapping.
- The static HtmxConfig/source-shape census also retains the S04 timeout handoff: candidate pre-seeds request timeout from config at create time, while upstream initializes timeout later; this S2 pass does not close the full request schema. See the existing S04 handoff addendum.
- Proposed evidence for RF01–RF05 is the source-cited behavior, exact mapped controls, pure tests and four-mode receipts; RF06 is the exact case/reference/config-owner crosswalk plus its stated unrun variants; RF07 is the clean source, full make check, staged build/parsing and recovered classic artifact; RF08 is the independent CRC source/output and four live guard clearances. Formal RF ledger state remains `open` pending CDC’s canonical close. No publication, integration or S03 activation is authorized by this return.

## Evidence locations

All iteration10 author evidence is under `/private/tmp/lykn-p09-s02-iteration10/`: frozen candidate and hash inventory; focused checks/build/parser; complete make-check logs; initial bundle DNS failure and recovered bundle output/logs; root06/root07 manifests; five server stdout/stderr sets; default/final full+compact native receipts for each successful mode; failed candidate-classic receipt and exact served bytes. Independent live-guard captures are under `/private/tmp/lykn-p09-s02-crc-iteration10/`. Caches are deliberately excluded from evidence archive payloads; exact DENO_DIR path and tool versions/hashes are recorded above.

## Exact server process and capture provenance

Every successful readiness and native mode process ran the same pinned Deno2.9.6 executable `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, environment PATH `/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/usr/bin:/bin`, and task-owned DENO_DIR `/private/tmp/lykn-p09-s02-iteration10/deno-dir`. The exact server arguments after the executable were `run --allow-net=127.0.0.1:8139 --allow-read=. --allow-read="<root>/upstream" --allow-read="<root>/candidate" --allow-read="<root>/upstream/htmx.js" "<root>/target/lykn/build/htmx-v4-example/main.js" 8139 "<root>/upstream" "<root>/candidate" "<root>/candidate/classic.js"`; cwd was the frozen root. Original stdout/stderr were redirected at launch to distinct external `server-01` through `server-05` files. The final argument was always the root candidate/classic.js path, never browser.js; process04 held the ESM-format artifact and process05 served the actual IIFE.

| Process | Root and mode | PID / session | CRC readiness UUID | Stop |
|---|---|---:|---|---|
| 01 | root06 / upstream ESM | 80378 / 99082 | `4b4bd839-07ef-4b40-85c3-d8b8f235df4f` | exit130 |
| 02 | root06 / upstream classic | 6174 / 74669 | `e37237c1-7240-4c46-8ad2-846b8bdb8a94` | exit130 |
| 03 | root06 / candidate ESM | 9140 / 48258 | `89be10aa-3a67-431c-9a39-b4b2df340625` | exit130 |
| 04 | root06 / candidate classic, bad old artifact | 10137 / 6697 | `553a444c-7a9f-448e-bef9-a5e25cc30102` | exit130 before click |
| 05 | root07 / recovered candidate classic | 22922 / 24268 | `83fd6061-ccf9-4b6b-9337-7f0fb23f03e5` | exit130 |

For all final mode processes the operator-reported action/profile cutoffs are in the table above and the author-captured receipt files are the distinct `native-*` full/compact JSON plus headers. The browser tool transcript, rather than a raw filesystem browser log, contains root's per-row UI observations and same-process ACK-sequence report. The live-guard captures are CRC-owned and remain separate from author files.

Readiness/setup transport history is preserved honestly: the first server02 command failed exit1 on an unquoted path with spaces; the error was read from `server-02.stderr` but that file was then overwritten by the second server02 invocation, so the first raw stderr file is unavailable (the original tool command and observed diagnostic are transcript-only). The second server02 default-sandbox launch failed exit1 at `Deno.serve` with PermissionDenied; its retained stderr is `server-02.stderr`. The same pinned command with quoted root paths at the narrow elevated boundary launched process02 successfully, with original logs `server-02-escalated.stdout/.stderr`. No app action occurred during setup failures. For default receipt archival, two default-sandbox curl calls failed exit7 despite the listener being present; the exact two read-only known URLs were then captured via narrow elevated curl, and those exit0 response files are the archived receipts. No HTTP was issued by CC except CRC-cleared readiness and the operator-directed receipt/static captures.

The candidate-classic failure in process04 has its distinct raw response pair and exact served old `classic.js` archived. It failed in startup before any application click, so no native row was counted against it. Process05 is the fresh root07 recovery run and is the sole candidate-classic pass evidence.

## Preserved command outcomes and limits

- First full-check command: exact argv `/usr/bin/make check`, same source cwd/PATH/DENO_DIR as the pass, default sandbox; exit2 at clean because managed sandbox denied deletion of `bin/lykn` and `bin/`. Logs `make-check-01.stdout/.stderr`; no permission changes or source mutation.
- Second full-check command: same unmodified argv at narrow elevated boundary; exit0. Full output and hashes are recorded above. Compiler, lock files and source tree remained unchanged.
- First real bundle command (pinned Deno2.9.6, same flags/config/input, owned cache, lock and output paths named `bundle-01`) exited1 in default sandbox due DNS failure resolving its declared npm esbuild dependency. The second identical-format real Deno command at the narrow elevated boundary exited0, fetched the existing `@esbuild/darwin-arm64@0.25.5` implementation and generated the archived IIFE. No npm command, package install, source edit or hand-authored bundle was used. The owned local-only lock file was not materialized.
- One early root07 overwrite attempt exited1 because the copied original classic file and directory were read-only; only the new root07 copy was adjusted temporarily, the old file replaced with the exact CRC-cleared output, then file/directory read-only modes restored. Root06 stayed immutable.
- An initial CRC comparator used the wrong local source directory for `/assets/*`; after correcting the expected mapping to `target/lykn/build/htmx-v4-example/`, all14 asset comparisons passed. No browser action occurred before that correction.
- The verified ordinary local-only graph did not materialize the Deno bundle lock; this is recorded as absent, not synthesized. The earlier reported S2 package/type/API limits and S04 timeout-shape handoff remain.

## Final CC row walk (proposal for CRC/CDC)

The current ledger has eight open rows. This is CC's proposed disposition, not the independent CRC verdict or CDC ledger update.

| RF | Proposed status | Evidence and exact limit |
|---|---|---|
| S2-RF01 | done | Source-cited method/action precedence and the 44-case native matrix on each of upstream ESM, upstream classic, candidate ESM and recovered candidate classic; roots06/07 and default/final receipts are inventoried above. This closes only the assigned non-boost request selection subset; S09 retains the broader imperative API matrix. |
| S2-RF02 | done | Native invalid-form, hx-validate, formNoValidate, submitter, successful-control and form identity cases passed in each of the four modes. No OS picker assertion is inferred from synthetic File/DataTransfer preparation. |
| S2-RF03 | done | HCON/config/value/header, explicit GET include ordering, shadow-root include, guest values and actual ctx.values seam passed on the four modes. Upstream __findAllExt.js:234 (hx-include="this" without thisAttr) remains an S2 request-relevant unobserved gap. Relevance is known; keep S2 as source-primary behavior owner and carry Arc09 S10 as the assembled validation owner. No target-this substitution or complete selector parity claim. Do not infer it from hx-target="this" or claim universal selector coverage. |
| S2-RF04 | done | Exact URL/query/body/MIME and real multipart byte/file receipts, including the frozen binary sentinel, passed in the four modes. The raw per-mode default/final full+compact receipts are retained; no text decoding is used to claim binary equality. |
| S2-RF05 | done | Pure Lykn HCON tests plus actual public HCON browser seam, malformed JSON error/no-ingress, startup prefix/metaCharacter, inheritance/mode profiles all passed. Five hostile prototype keys remain source-only guards by their explicit matrix disposition; no runtime exploit is claimed. |
| S2-RF06 | done | Crosswalk inputs in disposition-inputs/ retain the exact 356 IDs (312+44), all 128 reference paths, full matrix/census and all 23 named config owners. The 28 shared selector variants and exact non-S2/API/consumer owners remain explicitly unrun/assigned; this row closes accounting, not those future behaviors. CRC/CDC must accept the detailed owner corrections and the explicit 234 unrun evidence gap (not double-counted among the other27). |
| S2-RF07 | done | Focused checks, full make check exit0 at exact source commit, package/build inputs, actual pinned Deno IIFE recovery and fresh root07 all14-asset guard plus candidate-classic native run are preserved. This is local branch evidence only; no publish/integration or broader type/package format matrix is claimed. |
| S2-RF08 | done | CRC independently cleared exact source/emission, bundle bytes, roots and each live 14-asset/zero guard; root performed the native browser matrix. Attach CRC's final reconciliation note to the canonical close package; formal ledger update remains CDC-owned. |

## Bubble-up to the arc

1. Assigned capability delivered: Arc09 assigned S2 the v4 request-configuration/forms core. Commit9145 supplies the approved final observer identity correction atop the existing S2 implementation; root07 supplies a usable actual IIFE classic path. The source remains locally committed on the dedicated task branch and not integrated. The full check and four real native modes with 44/44 cases per mode demonstrate the usable improvement. hx-include="this" case234 is the named remaining request-selector gap and limits the delivery claim.
2. What the arc plan did not anticipate: the previously served classic artifact was an ESM module rather than an IIFE, so candidate-classic failed startup before any click. The planned pinned Deno recipe successfully produced a real four-module IIFE from unchanged staged inputs; replacing only the classic asset in root07 recovered the mode. This is an artifact-format/reachability correction, not a source runtime repair. No new slice or resequencing is proposed; retain the Deno-produced IIFE and tool/lock provenance in later root preparation, carry case234 into the planned S10 validation (CDC should add it there if absent), and preserve the S04 timeout-shape handoff.
3. Silent-drop diff: specified source, fixture, docs, package and owner accounting were preserved; iteration10 itself changes one source predicate only and adds no case or test. Delivered: 44 native cases per mode on four modes, check/build/parser evidence, root07 IIFE and exact 356/128/23 owner data. Explicitly not delivered: case234 and the 27 other shared-helper variants (28 unrun total), five source-only HCON hostile-key runtime claims, broader S09 public APIs/security, S04 timeout behavior, later S03–S08 consumer work, publication/integration and Arc10 live behavior. These remain assigned or deferred as named; none is silently counted as a pass.

## Artifact inventory

The following archive-relative members are staged under /private/tmp/lykn-p09-s02-iteration10/ for CDC to place at the durable canonical home artifacts/iteration10-evidence.tar.gz; this tmp directory is staging only:

- frozen-candidate-01/ and frozen-candidate-01.sha256: immutable source/emission, check/build/parser inputs and manifest.
- intake.md, iteration10-return.md, disposition-inputs/ and disposition-inputs.sha256: assignment readback, this close draft and copied exact census/matrix/ID/reference/config ownership inputs and corrected CRC records.
- checks/, example-workspace/, parsed/, make-check-01.*, make-check-02.*, lykn-before-full-check: focused gate artifacts, byte-identical example workspace, parser results, both full-check attempt records and retained tool identity.
- bundle-01.*, bundle-02.*, candidate-classic-recovered-02.js, served-root-06.relative.sha256, served-root-07.relative.sha256: actual bundle failure/success, recovered IIFE and frozen manifests.
- native-*, served-candidate-classic-failed.*, server-01.* through server-05.*: immutable author receipt pairs, exact failed old classic response, and server stdout/stderr. Browser UI event-by-event transcript is not claimed as a filesystem log.
- CRC-owned four-mode readiness files remain under /private/tmp/lykn-p09-s02-crc-iteration10/; CRC independent files are retained in place and are not relabeled as CC-generated.

Caches and Deno package contents are excluded from the evidence tar. All source, lock, compiler and root identities needed to assess byte applicability are recorded above or in the hashed manifests.

## Canonical close-set wiring

When CDC copies this report to the slice-root closing-report.md, link the independent [CRC verification](crc-verification.md), the [CDC retrospective](cdc-retrospective.md), and the durable [iteration10 evidence archive](artifacts/iteration10-evidence.tar.gz). CRC and CDC author their own records; this CC report does not substitute for either.
