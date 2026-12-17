# Operator-authorized post-cap fixture correction

2026-12-17. The Operator explicitly approved ONE post-cap fixture-only pass:
add the four missing targets, run the full existing matrix upstream-first in
IAB, then continue Arc09 in the same Autonomous Mode if S2 independently passes.
This is actual pass5+1 by exception, not a reset of the original five-pass cap.
Preserve issued05/amendment and every prior failure. No further repair is
authorized by this prompt if a new blocker appears.

Copy/paste path:
`arc09-v4-core/slice02-request-configuration-and-forms/cc-prompt-iteration06.md`

## Roles, homes and exact boundary

CDC `/root/htmx_v4_cdc` retains canonical planning/index ownership. Reuse CC
`/root/htmx_v4_cdc/v4_a09_s02_cc` and distinct no-fix CRC
`/root/htmx_v4_cdc/v4_a09_s02_crc`, each explicitly selected GPT-6 Luna/high.
Root `/root` exclusively operates IAB. You are not alone in the repository;
preserve others' changes and do not reset, stash, rebase, sync, merge or push.

Source home is
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`,
branch `codex/project09-arc09-core`, checked clean at
`408960e46dad9e581111b71e3e63e7fc42b248ab`. Planning at
`/Users/oubiwann/lab/lykn/lang/.worktrees/planning` is clean at47a67e918b677dd826839d1fc8dfcc9345023f01;
its entire Project09 tree equals the prior b0e8d971 handoff. Foreign history is
not authority or reason to synchronize. Recheck live source/status before edit.

The ONLY authored source change is four literal `hx-target="#advanced-result"`
additions in `examples/htmx-v4/fixture/index.html`:

| Element | Existing frozen line | Required addition |
| --- | ---: | --- |
| `button#truthy-action-button` |63 | `hx-target="#advanced-result"` |
| `button#empty-action-button` |64 | same |
| `button#late-config-button` |73 | same |
| `form#novalidate-form` |83 | same |

No other HTML text, attributes, layout, controls, server/observer expectation,
runtime, helper, config, dependency, source docs or package files may change.
Do not change the no-HTTP DIALOG/invalid/validate controls. Do not edit generated
JS. All authored helper/script/orchestration/validator/evidence/JSON/command
logic must be surface Lykn; no Python execution, handwritten JS/Node/Ruby/Fennel
or shell program, mock, fake CLI/service or second implementation. No temporary
Python exception exists. Direct native CLI/fs/Git inspection and lifecycle only.

## Required reading and narrow intake

Required-full: this prompt, current slice-plan and ledger; source AGENTS;
[blocked handoff](artifacts/refinement05-blocked-handoff.md),
[independent finding](artifacts/refinement05-independent-finding.md),
[operator matrix clarification](artifacts/refinement04-operator-clarification.md).
Required-section: arc-plan Authority/execution and Capability slices; retained
[CC table](artifacts/refinement04-cc-return.md), complete ordered native operator
table plus profile tables; source `index.html` complete request-configuration
fieldset, `main.lykn` complete case-specs map and observer complete `result-for`
and request witness; exact upstream `src/htmx.js:455–464`. These establish the
real source-default target and unchanged target/header/DOM oracles. Framework,
PM iteration preservation, evidence-retention and testing guides already read
remain governing; reload any lost material. Source Lykn skill/guides apply
before any helper logic (none is needed for these four HTML additions).

Return a concise readback of the four additions, current source and preserved
oracles. No additional receipt hierarchy or new test harness is needed.

## Implementation, independent guard and retained gates

1. Retain current source/HTML and last27-file served root unchanged. Make exactly
   the four additions. Inspect complete HTML diff, `git diff --check`, unchanged
   main/observer/runtime and source lock hashes. Commit ONLY index.html with
   `git commit --only` and both contiguous required Co-authored-by trailers.
2. CRC independently verifies all four exact additions and no other source
   change, actual ancestor/target resolution and existing server/observer target
   witnesses. Do not infer native success from this inspection.
3. Retain earlier full check (actual498eefc, same tree as408960e4), compiler,
   package/build/dist/staged known-lock test/classic/parser evidence at ORIGINAL
   revisions and strengths after exact input/hash applicability review. This
   Operator-approved HTML-only correction does not require replaying unaffected
   compiler/package tests. CDC's static search found no fixture-path/control
   references in test/, lib/htmx, Makefile, scripts or project.json. Do not repair
   old argv/PATH/lock provenance by guessing or new runs. Record actual new
   commands/cwd/tool/cache/exit facts while executing them.
4. Create a NEW ignored served-root-03 by copying exact served-root-02; replace
   only fixture/index.html from the corrected source. Keep every other26 file
   byte-identical, including original package build stamp (it describes the
   retained package build, not the new HTML commit). Whole inventory must have
   exactly27 files, fresh external manifest, no config/lock/log writes inside.
   No new authored validation helper is needed. Old root/manifest remain intact.
5. Start one fresh real loopback server per mode using the byte-identical Lykn
   server and pinned Deno2.9.6, explicit absolute cwd/cache/output and only
   loopback8139/read-root permissions. Port must be free first. Before first
   release, verify valid mode page200 and corrected served HTML, all14 known
   JS responses200/JavaScript type/exact bytes, health, fresh baseline ready and
   zero app entries/completions/ACKs/held receipts. CRC independently confirms
   actual known routes/zero state. Never derive HTTP paths from local filenames.

Exact14 known asset routes: `/assets/observer.js`, `/assets/receipt-reader.js`,
`/assets/upstream-classic-entry.js`, `/assets/candidate-classic-entry.js`,
`/assets/upstream-esm-entry.js`, `/assets/candidate-esm-entry.js`,
`/candidate/mod.js`, `/candidate/runtime.js`, `/candidate/v4-runtime.js`,
`/candidate/v4-hcon.js`, `/candidate/browser.js`, `/candidate/classic.js`,
`/upstream/htmx.js`, `/upstream/htmx.esm.js`. No unknown-route probe, bare-mode
guess, app action or extra negative-control campaign during readiness.

Pinned compiler SHA ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5;
Deno `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, SHA
b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71.
Keep official4.0.2 assets and existing candidate assets unchanged. Native parser
is prescribed esbuild0.25.5 only if an actual changed JS input requires it;
there is none in this authorized delta. Do not rebuild unrelated outputs.

## Immediate root release, full native matrix and stop

Send the exact first URL `http://127.0.0.1:8139/?mode=upstream-esm`, current
source commit, new root/manifest and HTML hash, guard runId (distinct from the
browser page's fresh runId), PID/session and pristine counters as soon as
independent guard is clear. Archive in parallel afterward; don't delay release.

Run modes upstream-esm, upstream-classic, candidate-esm, candidate-classic, each
on a fresh server process. Each process hosts its full unchanged default41-row
table, then three fresh pages in order prefix-meta, no-inheritance, append-order.
Expected default39 ACKs/30 applications/31 finally; prefix2 ordered ACKs/1 app
(including automatic detached-source ACK); remaining profiles1/1 each; total
43 ACKs/33 apps per mode. These are expected counts, not substitute proof. The
41 rows include File setup and process-twice actions without ACK. Retain exact
per-case body/query/headers/identity/phase/DOM/cleanup and literal QUERY/File
bytes, raw submitter, guest, ShadowRoot, configuration/profile checks.

Root clicks once and waits for actual matched ACKs. No retry/refresh, synthetic
event, state reset, source mutation or suppressed failure. The250ms prefix timer
doesn't prove ordering; require both real ordered ACKs. Attribute intended
malformed-HCON htmx:error/console diagnostic and418 resource diagnostic narrowly;
unexpected Window errors or failed/missing ACKs stop. Preserve raw/primary
receipts before orderly owner stop, actual stop exit, free port and unchanged
27-file inventory. Fresh profile baselines use actual prior global cutoffs.

If any new independent blocker appears, stop and report; this exception grants
no further correction. Otherwise CC proposes all eight RF rows with precise
owner/evidence/remaining-case dispositions; CRC independently reconciles exact
source/package/native bytes and produces acceptance plus routine S03 opening.
CDC closes/retrospects/commits and continues authorized Arc09 only after S2
passes. No Arc04, source integration, publication, remote CI or new source pin.
