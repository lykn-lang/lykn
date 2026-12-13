# S04 independent chapter review — HOLD

2026-12-13. Reviewer: the sole independent Sol reviewer
`/root/arc06_composition_review`, using the user-approved Sol6.1/high dispatch.
Actual backend identity beyond dispatch is not inferred. This is the independent
verification record under the Autonomous arrangement; CDC coordinates and owns
canonical records. I did not implement the chapter or repair the source.

## Exact input and authority

Book `7dc9066da4d4f19af0d4219d166b84511eb5316b`, tree
`0271460fdc4f585b23f4eb9e9456ddde20a4f2ea`, clean
`codex/book-plugin-onboarding`. Only
`src/part6/chapter30/4-lykn-cli.md` changes from accepted `ee850eab`:
191 insertions/48 deletions. I read the complete 486-line candidate and its delta,
the original assignment, resumed assignment, current plan/ledger and existing
local prestate. Required commit trailers are adjacent in the actual commit body.

Language input remains accepted/merged `3627901409018217552adb5d8b664512445f427a`;
no language audit, build or change was performed. The copied CLI
`/private/tmp/lykn-arc06-book.fbMEeV/lykn` independently rehashed to
`fe89dc11219a454619fa9fdef815b5ccdc17777e9b0b0dfa1235dad87557ea8e`.
Root owns temporary book build/output and actual IAB observation. My lease is
read-only book content and ordinary owned temporary consumer workflows only.

## Findings requiring chapter correction

1. **High — printed local consumer is not a project (235–242, 355–360).**
   The reader only creates `plugin-work/consumer` with `mkdir`; no
   `lykn new` creates its `project.json`. After successful generated-provider
   creation and build, the printed local add returns status2:
   `plugin add must run inside a consumer project containing project.json`.
   Even treating this section as independently started does not fix that error;
   following the earlier public section continuously also leaves an unstated
   directory reset. Use an ordinary scaffolded consumer with explicit cwd
   transitions. The author prestate records a different, separately scaffolded
   `local-consumer`, so that evidence does not establish the printed sequence.

2. **High — environment edit cannot produce the claimed greeting (370–414).**
   The shown edit binds `style` and a new `greeting-prefix`, but never replaces
   the generated `prefix` or uses `greeting-prefix`. The generated CLI calls
   `(greet prefix name)`. Inserting the shown bindings therefore leaves its
   greeting unchanged even after granting the environment read. The assignment
   specified replacing the actual prefix binding with the env-backed fallback;
   give the precise file/location and replacement rather than an unbound
   standalone example. This conclusion is from the complete printed edit and
   unchanged generated template, not a claim that the separately edited author
   fixture failed.

3. **Medium — unconditional lifecycle prose contradicts generated policy
   (206, 213–224 versus 366–368).** The provider-kind table and following
   paragraphs say local invocation builds the provider and promise no stale
   output after build/source failures. The generated registration actually has
   `buildPolicy: "existing"`, correctly described later. Rewrite the general
   explanation to distinguish explicit author builds for generated entries
   from absent-policy legacy/manual auto-build; state the existing checks
   without implying a compiled-source freshness guarantee. This distinction
   was explicitly in the original assignment.

4. **Medium — current v2 reference is linked to an older feature baseline
   (321–322; 474–477).** The new metadata-bounds sentence points to source
   `08a20a1`, which predates the new installer/v2 reference. The other same-pin
   links are also presented as the maintained current guide/examples. Do not
   invent a publication URL for the unpushed new source. Keep older/manual
   references explicitly qualified and provide current chapter/reference
   guidance consistent with the assignment.

5. **Medium — agreed reader contract remains incomplete (343–477).** The
   chapter omits installation-only `--command` selection, unchanged provider
   argv/context, alias-only `--as` behavior/default ambiguity; repeat add,
   deliberate conflict and unbuilt-add0/invoke2/build-first behavior; the safe
   integer-only manifest-editor boundary and truthful partial registry
   outcomes. These are existing S04 requirements, not new feature requests or
   a demand for a full schema tutorial. Existing link/unlink prose is conditional,
   but matching-source override/restoration has only the author attestation
   described below, not own final-candidate proof. Any later evidence must retain its actual fixture and
   execution attribution, without pretending the placeholder package matches
   the public fixture.

## Own bounded reproduction

Owned root: `/private/tmp/arc06-s04-review.wfSXWa`. All product invocations used
the rehashed copied CLI above and explicit owned
`DENO_DIR=/private/tmp/arc06-s04-review.wfSXWa/deno`,
`XDG_CACHE_HOME=/private/tmp/arc06-s04-review.wfSXWa/xdg`.
No cold-cache success claim is made. Each stdout/stderr receipt below is retained
at that root. No helper program or source/book mutation was used.

| cwd relative to owned root | Actual native argv after the explicit env assignments | Exit | Receipt |
|---|---|---|---|
| `.` | `mkdir -p plugin-work/consumer` (filesystem setup, no env assignments) | 0 | tool receipt |
| `plugin-work/consumer` | `/private/tmp/lykn-arc06-book.fbMEeV/lykn plugin create test-plugin --path ..` | 0 | `create.raw` |
| `plugin-work/test-plugin` | `/private/tmp/lykn-arc06-book.fbMEeV/lykn build` | 0 | `build.raw` |
| `plugin-work/consumer` | `/private/tmp/lykn-arc06-book.fbMEeV/lykn plugin add ../test-plugin` | 2 | `add-empty-consumer.raw` |

The add error discriminates the missing-consumer-project defect without
duplicating provider tests/dist, public-v1 integration or broad source gates.
This is not a completed local or registry happy-path verification. No provider
was invoked and no root-scope permissions were involved. There are no active
command sessions; I hold no source or book build lease.

## Gate and row disposition

The already observed required whole-book gate remains **RED**: pinned CLI in
the authoritative nonproject book, `test --docs src --fence lisp`, extracted178
files/429 blocks/19 skipped, then exit1 on missing `book/project.json`.
Existing raw: `/private/tmp/arc06-s04-lisp-fence-baseline.raw`. I did not rerun,
diagnose, substitute configuration/cwd/binary, or change source. Root owns the
separate disposition. This is not an affected-chapter pass.

Author native `make test-build` (15 tests/fmt/strict Clippy), normal HTML+EPUB,
ZIP and diff checks are tool-attested successes on the identical precommit
draft. They have no separate saved raw native logs and are not executions at
the later commit. I did not automatically repeat those broad gates. Root's
actual render/IAB observation is pending and must be attributed separately.

CDC also relays the author's ordinary-workflow tool attestation: a separately
scaffolded public consumer add/list/help/invoke0 (`Hello, Ada!`); local build,
four tests/dist and argument/context checks; a separately executed untouched
starter add, env edit/rebuild, old-alias1, missing-consent2 including explicit
runtime-arg coverage, then granted-alias0 (`Good morning, Ada!`); matching
disposable-source link/unlink restoring the public greeting. Existing env raw
paths have prefix `/private/tmp/arc06-s04-envseq-`; no new export/rerun was
requested. These are author-attested evidence inputs with their actual separate
fixtures, and do not establish the defective printed sequence or env edit.

| S04 row | This review's disposition |
|---|---|
| 01 public registry literal happy path | Pending own final corrected-candidate coverage; no public-v2 claim. |
| 02 local author/consumer | HOLD: finding1, then finding2 prevents claimed env result. |
| 03 ownership/lifecycle | HOLD: finding3; generated-output labels and distinct tool lock are useful but do not cure the contradiction. |
| 04 metadata/default/policy | HOLD: findings2/4/5. Public-v1/local-v2 distinction is present. |
| 05 inspirations/unified executable | Content inspected: Cargo/Rebar3/gh credits retained; general framing, no current REPL or dependency-free-runtime claim. No row closure from this partial review. |
| 06 development/troubleshooting | HOLD: finding5 and matching-override evidence pending. |
| 07 normal required gates | HOLD: required documentation gate red; native format successes qualified above. |
| 08 reader/edition coordination | Pending root actual reader observation and canonical edition coordination. |
| 09 independent acceptance/closure | HOLD; this report is a concrete correction handoff, not acceptance. |

All nine S04 rows remain open. S05's three repair outcomes remain independently
accepted and merged; these book findings do not reopen them. The original37
children/nine arc rows, fresh actual Linux/platform requirements, rolling-UAT
choice and human project acceptance remain separate and unclosed. The old
initial-batch report remains historical HOLD. No merge, release, remote or
publication action is authorized by this record.

## Correction01 — affected content PASS; overall S04 HOLD

2026-12-13. The preceding `7dc` review is preserved unchanged as history.
Current corrected book is `c29c39c05633f19b710d1a1cb312f217e6299a8d`, tree
`9510c59625530834c21d5706a606db625a4985a0`, clean
`codex/book-plugin-onboarding`. Only the same chapter changes; actual stored
commit body has adjacent required trailers. I read the complete correction
delta and affected context against iteration02 and its dated root chronology
addendum. Source/pinned CLI remain `36279014`/`fe89dc11…57ea8e`; I rehashed the
copy. No source or book builds, source audit, docs-red rerun or configuration
substitution was performed. The only edits during my controls were the specified
provider source/metadata changes inside my own temporary generated fixture.

The five findings are resolved for this affected review:

| Historical finding | Correction disposition |
|---|---|
| 1 consumer project/cwd | PASS: the chapter continues from scaffolded `public-consumer`, creates one sibling provider, and returns explicitly. Duplicate build/test/dist block removed. Own ordinary add/invoke succeeds. |
| 2 environment source edit | PASS: exact generated file, branch and prefix binding replacement are stated. Own edit reproduces old alias denial, acknowledgment refusal despite runtime flag, and granted greeting. |
| 3 lifecycle/freshness | PASS: table, general explanation and closing security paragraph distinguish generated existing-policy from omitted-policy legacy auto-build and explicit rebuild responsibility; no source freshness guarantee remains. |
| 4 older reference attribution | PASS: new v2-bounds attribution to08 removed; historical guide/examples explicitly qualified as earlier v1/manual background. No invented unpublished URL. |
| 5 concise reader contract | PASS: selector/alias/default/ambiguity, repeat/core conflict, unbuilt add/invoke/build boundary, exact integer limitations, selected offline prerequisites and partial commit outcomes now taught. Matching source identity/export requirement is explicit. Author witnesses remain separately attributed below. |

The early full metadata excerpt still previews the future env-bearing result,
explicitly saying it is the result **after** registration and the later edit.
The generated initial fixture itself has no capability request, and the actual
instructions install its ordinary alias before making the precise author edit.
I found no technical chronology contradiction in that explicitly labelled
preview; root retains the actual reader judgment.

### Independent affected controls

Owned root `/private/tmp/arc06-s04-correction-review.Z7Vfuv`; explicit environment
for every product command below:
`DENO_DIR=/private/tmp/arc06-s04-correction-review.Z7Vfuv/deno` and
`XDG_CACHE_HOME=/private/tmp/arc06-s04-correction-review.Z7Vfuv/xdg`.
Every `lykn` below is the exact rehashed
`/private/tmp/lykn-arc06-book.fbMEeV/lykn`; no PATH substitute. Each named raw
file is stdout+stderr under that owned root, retained with actual native tool
exit. There is no cold-cache claim or helper program.

| cwd relative to owned root | Actual product argv (after executable) | Exit | Raw |
|---|---|---|---|
| `.` | `new public-consumer --path plugin-work` | 0 | `new.raw` |
| `plugin-work/public-consumer` | `plugin create test-plugin --path ..` | 0 | `create.raw` |
| `plugin-work/test-plugin` | `build` | 0 | `build.raw` |
| `plugin-work/public-consumer` | `plugin add ../test-plugin` | 0 | `local-add.raw` |
| same | `test-plugin test-command Ada` | 0, `test-plugin: Hello, Ada!` | `local-invoke.raw` |
| `plugin-work/test-plugin` | `build` after exact chapter author source/metadata edit | 0 | `env-build.raw` |
| `plugin-work/public-consumer` | `test-plugin test-command Ada`, additionally `GREETING_STYLE='Good morning,'` | 1, env denied | `env-old-alias.raw` |
| same | `plugin add ../test-plugin --command test-plugin --as styled-plugin --runtime-arg=--allow-env=GREETING_STYLE --dry-run` | 2, missing acknowledgment | `env-missing-consent.raw` |
| same | `plugin add ../test-plugin --command test-plugin --as styled-plugin --grant=env=GREETING_STYLE` | 0 | `env-add.raw` |
| same | `styled-plugin test-command Ada`, additionally `GREETING_STYLE='Good morning,'` | 0, `test-plugin: Good morning, Ada!` | `env-invoke.raw` |
| same | `plugin add jsr:@lykn/plugin-fixture@0.1.0 --dependency plugin-fixture --as fixture-tool` | 0 | `public-add.raw` |
| same | `fixture-tool Ada` | 0, `Hello, Ada!` | `public-invoke.raw` |
| same | `plugin list` | 0 | `list.raw` |
| same | `--help` | 0 | `help.raw` |
| same | `styled-plugin inspect "" "two words" "λ"` | 0 | `inspect.raw` |

The directory was prepared by native `mkdir -p plugin-work` (0). Initial
generated metadata was inspected with no capabilities, then only its command
received the printed env request; its existing prefix binding received the
exact printed replacement. Registry network access was through the ordinary
approved native command. The own public installation occurred after the local
controls, proving coexistence/preservation of all three aliases; it is not
misrepresented as an independent replay of every printed fence in chapter order.
The author's separate printed sequence supplies its own chronology evidence.
Own list/root help show `fixture-tool`, `styled-plugin`, and `test-plugin`;
inspect preserves `inspect`, empty string, spaced value and Unicode, with the
five context fields and the consumer root. No second JS lifecycle host or
public-v2 package proof is implied.

### Retained/executed evidence and remaining acceptance

I inspected the existing author correction receipts for local add, exact env
build/denial/consent/recovery/repeat, generated tests (4 passed/0 failed), dist,
direct source run, unbuilt missing-output and post-build greetings, decimal
safe-edit refusal, offline public repeat, native-tail inspect and child help.
Their paths are the supplied `/private/tmp/arc06-s04-printed-*.raw`,
`/private/tmp/arc06-s04-unbuilt-decimal-refused-with-snapshot.raw`, and
`/private/tmp/arc06-s04-public-offline-repeat.raw`. Author native exits and
unchanged-file comparisons retain author tool attribution; reading raw output
does not create a second execution. Existing matching override/restoration
also remains author-attested, not an own rerun. These are proportionate evidence
inputs for the repaired prose, not new source/platform acceptance.

Correction HTML+EPUB/build-mdbook, ZIP and diff are author-attested0 at the
changed content. Prior native test-build15/fmt/strict Clippy is retained because
no native tool, Makefile or dependency changed. I find that retention applicable
and did not automatically duplicate broad gates. Root's observed reader result
and canonical edition coordination remain separate. The required documented
book-root docs gate remains red exactly as above; no affected-doc pass is claimed.

Thus this is **PASS for the five affected content findings and own bounded
consumer controls, overall S04 HOLD**. Rows01–06 now have the qualified content/
workflow evidence described here, without canonical closure; rows07–09 still
require the unresolved docs gate and root/canonical completion. All nine rows
remain open. Original37/nine arc rows, Linux and human gates remain unclosed;
S05's three repair outcomes remain accepted and merged. No active command
sessions, source lease or book build lease remain with me. Report freezes after
this append for CDC's attributed checkpoint; no source/book/index edits or
merge/publication action is taken.

## FINAL S04 independent acceptance — PASS

2026-12-13. Same sole reviewer and exact accepted content:
book `c29c39c05633f19b710d1a1cb312f217e6299a8d`, tree
`9510c59625530834c21d5706a606db625a4985a0`; source
`3627901409018217552adb5d8b664512445f427a`, tree
`5b1755c124f1ac63ddcf00cf4b721371c36a8d23`. No product, book content,
manifest, native tool, dependency or skip-marker repair was required after the
preceding content acceptance. Earlier HOLD sections remain historical evidence.

### Corrected validation setup and actual gates

Iteration03 corrects our explicit prompt's validation setup mistake. In a
nonproject caller, `doctest.rs:258–291` looks for compiler/config fallback in
the invoked executable's checkout ancestors. The copied `/private/tmp` binary
had lost those ancestors. I read that narrow source path and the existing
same-book-cwd, same-cache four-block discriminator at
`/private/tmp/arc06-bdoc-location.WaQRxs/{copied,checkout}.raw`: copied bytes
fail on missing book `project.json`; identical checkout-resident bytes pass4/0.
This is not evidence that the book needs a project manifest or that a product
fix was made. Recommend closing **D-2612-BDOC as validation setup corrected**,
preserving the copied-binary failure and the original prompt attribution.

Correct executable, with source code AND outputs frozen throughout:
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang/bin/lykn`,
SHA256 `fe89dc11219a454619fa9fdef815b5ccdc17777e9b0b0dfa1235dad87557ea8e`.
Actual cwd for both author commands and my independent command was the
authoritative codehome **book** checkout. No caller-cwd/config substitution.

| Producer | Actual executable arguments | Result | Existing raw/exit receipt |
|---|---|---|---|
| Author | `test --docs src/part6/chapter30/4-lykn-cli.md --fence lisp` | Native0;1 file/3 blocks/0 skipped;3 passed/0 failed | `/private/tmp/arc06-s04-c01-affected-retry.raw`, `/private/tmp/arc06-s04-c01-affected-retry.exit` |
| Author | `test --docs src --fence lisp` | Native0;178 files/431 blocks/19 skipped;431 passed/0 failed | `/private/tmp/arc06-s04-c01-whole-docs.raw`, `/private/tmp/arc06-s04-c01-whole-docs.exit` |
| Sole independent reviewer | `test --docs src/part6/chapter30/4-lykn-cli.md --fence lisp` | Native0;1 file/3 blocks/0 skipped;3 passed/0 failed | `/private/tmp/arc06-s04-reviewer-final-affected.raw`; actual native tool exit0 |

Author reports DENO_DIR/XDG_CACHE_HOME unset before/after; no cold-cache claim.
I read the actual affected raw, whole-book generation/target/results and failure
scan, actual native exit files and all four before/after hash receipts:
`/private/tmp/arc06-s04-c01-affected-retry-binary-{before,after}.raw` and
`/private/tmp/arc06-s04-c01-whole-binary-{before,after}.raw`. Every hash is the
exact value above. The431 footer is one population, not added to extraction
counts or the independent chapter result; individual zero-test files add no
proof. The19 existing skips remain visible.

For my command I explicitly used `env -u DENO_DIR -u XDG_CACHE_HOME` before
the exact executable, with ordinary `require_escalated` selected up front for
the authorized book output writes. Native stdout/stderr is the named raw above.
I independently hashed the executable immediately before and after: unchanged
fe89. Book HEAD/tree remained exact c29/9510 and tracked state was clean.
No duplicate whole-book, native format, provider or browser run was performed.

The earlier `/private/tmp/arc06-s04-c01-affected-docs.raw` says output writing
was denied, then says no testable blocks. Its transport exit0 represents
**zero executed tests** and is excluded from all passing evidence. Root/CDC
retain **D-2612-DWRT** for that independent observable write-error handling
issue; no fix or acceptance claim for it is made here. The genuine writable
affected and whole-book runs above supply the required gate. Original copied
baseline `/private/tmp/arc06-s04-lisp-fence-baseline.raw` is also preserved,
superseded by the corrected setup rather than rewritten as a pass.

### Final nine-row disposition

| Row | Independent disposition and evidence basis |
|---|---|
| A06-S04-01 | PASS. Own actual public-v1 add/invoke, generated registration, list/root help and coexistence with local aliases; original author public-first literal sequence is separately attributed. No public-v2 assertion. |
| A06-S04-02 | PASS. Corrected printed cwd sequence and ordinary generated provider/consumer; own create/build/add/invoke, precise author edit/rebuild and child behavior; inspected author four-test/dist/direct-run receipts retained. |
| A06-S04-03 | PASS. Generated-output labels, dependency versus activation/preparation, provider/consumer ownership, tool lock/cache and exact existing/legacy build-policy distinction reconcile with accepted behavior. |
| A06-S04-04 | PASS. Public-v1/local-v2/version1 catalogue separation; default/profile/alias semantics and bounded explicit consent; own old-alias denial, runtime-arg consent refusal and exact-grant recovery. |
| A06-S04-05 | PASS. Cargo/Rebar3/gh credits and unified language/tooling executable retained; general chapter, no domain-specific host, implemented REPL, dependency-free runtime or second JS lifecycle host claimed. |
| A06-S04-06 | PASS. Corrected repeat/conflict/unbuilt/offline/safe-editor/partial-outcome prose reviewed against existing accepted source behavior and actual author receipts. Matching override/restoration remains qualified author evidence, not a new own run. |
| A06-S04-07 | PASS. Genuine corrected chapter and whole-book docs gates above; corrected-content HTML/EPUB/ZIP/diff author success, unchanged native test-build15/fmt/Clippy appropriately retained. No execution-at-a-newer-content claim. |
| A06-S04-08 | PASS. Root directly observed c29 IAB readable corrected flows/code/sidebar, actual next-chapter navigation and back; explicitly accepted future-result metadata lookahead. This is root observation, not my browser attestation. Existing native format/EPUB evidence remains applicable; Arc16 coordination checkpoint is recorded without reopening its historical acceptance. |
| A06-S04-09 | PASS for independent acceptance. All nine criteria reconciled at exact identities, historical failures/findings preserved, no unresolved S04 blocker remains. Recommend CDC complete the canonical closing report/retrospective and mark all nine rows done from this sole independent verdict. Those clerical closure records remain CDC-owned. |

**Recommend canonical S04 closure, nine of nine accepted, with D-2612-BDOC
closed as setup corrected.** The retained native checks and c29 content/format/
reader witnesses apply unchanged; no source repair or additional content
correction was needed for iteration03. D-2612-DWRT remains an explicit separate
follow-up, not hidden by a zero-test pass.

This closes only the S04 verification boundary. Original S01–S03 final platform
and37-child/nine-arc composition requirements, actual latest-source Linux,
rolling-UAT closure choice and human project acceptance remain separate; this
does not close Arc06/project or authorize release/publication. S05 remains
accepted/merged. Canonical ledgers, Arc16 final coordination and close/retro
updates belong to CDC. No source/book/index changes or Git commits were made
by me during this final check.

**Book doctest output lease returned to root/CDC immediately after the native
chapter run and before this report append; no active sessions or other leases.**
Root may restore the preview. Report frozen for the attributed canonical commit.
