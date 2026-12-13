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
