# S02b independent verification — bounded acceptance

Sol 6.1 High CDC, 2026-12-25; Luna 6 High CC implemented. **All six S02b rows
are met at source 48c6660e and Book bce682b9. Parent S02 and RF-02 stay open.**
This verdict covers the local-slot, ordinary-result, original host-operand and
teaching contract. It does not promote the newly found native module-call gap
to accepted behavior. No product repair was implemented by CDC.

## Candidate and contract

Current assignment is [cc-prompt-ls06.md](cc-prompt-ls06.md), issued after lead
confirmed exact d1c82ab8 release CI run 51864595664, six green jobs. Both role
models/settings were explicitly selected by Duncan. Source is exclusively
`lang/.worktrees/p21-a01-callbacks`, branch `codex/p21-a01-callbacks`, commit
`48c6660eb73dc6b3134e1c3124115dc7ea485945`; Book is exclusively
`.worktrees/p21-a01-book`, branch `codex/p21-a01-book`, commit
`bce682b97c6cbb2419fbc21693ec37aa82d0eeb7`. Read-only Git confirms exact
three/two-file commit scope and clean worktrees. Planning commit is pending
lead's closure-record commit. Lead owns all Git and parent/higher records.

The final product hashes were checked before and after lead's commits:

| File | SHA-256 |
| --- | --- |
| Source lesson `examples/surface/stored-functions.lykn` | `cf6f85ef3c531bf10d60d95d5857641adf917dd81becdc57eb2bb5846cadd65d` |
| Guide `docs/guides/06-functions-closures.md` | `f95c086f694aee974b0c19ef4b17aa845da919b927003074977fbe3f9c7ca222` |
| Source skill `skills/lykn/SKILL.md` | `5271c3e0be6046b8631edaf8a55363316fc9188bc4513a11610e78b4f1b9f436` |
| Book `src/part2/chapter7/4-closures.md` | `86edbb5e998772de941b6f18c4ae1426791bad7fa0f55e04219df3a4cedebade` |
| Book `src/part2/chapter7/8-functions-as-values.md` | `7f88cafb249e705aae97ff7d9c88747c6bc3fedcf2af4af684a1dd1a99c55148` |

The compiler and existing consumer test are unchanged from accepted d1c82ab8:
native checker `06220220a3483eeb6fae3ec3e0e4c5aecf5fecfa9302613be2e8f1c0bb0ac7bf`,
raw/embedded expander `d67e1fbdecf897bc923d30e772e862eb87edabe5a5cd3160a6416b151193309f`,
regression test `a786287648f07b6b98094e839a0ac88aca001e3ff2a77b1ae3ac7c1446c696d8`.
All native targeted checks use the absolute release CLI, SHA-256
`b1c59ace63c606965ce7f4b9bfffeafad68e216783c6781eb89136964d4eb734`.
Staged routes use CDC's byte-identical copied immutable release export, verified
in the earlier release phase. No shared build, staging or binary was changed.

## Independent checks and evidence strength

CDC raw evidence and Lykn helpers live under ignored source
`target/p21-cdc/s02b-ls06`; CC evidence is separately under
`target/p21-cc/s02b-ls06`. Lead's `../artifacts/ls06-composition.tar.gz` captures
both without caches. [CC's report](artifacts/cc-ls06.md) supplies its own intake,
topic audit and 44/44 controls; those are doer attestation, not the independent
counts below. CDC inspected the full final five-file diffs and checked the
readback against the actual assignment and source. No unsupported compiler
guarantee or missing named deliverable was found.

* **68/68 teaching assertions, four routes:** `observe-teaching.lykn`,
  `teaching.json`, `teaching.log`, `teaching-failures.json` (empty), exit 0.
  Seventeen cases execute actual output or require relevant source diagnostics.
  They include the real lesson's JSON output and final eval array on every
  route, named generic direct calls/fixed wrong input, input/arity/result errors,
  strict skipped callback output, ordinary result contradiction/conversion,
  opaque/factory narrowing, broad factory callability, erasure, string/infinite
  capture rejection, Any result and safe TDZ invocation order.
* **128 cumulative local observations, 120/120 assertions:** adapted existing
  LS-04 `observe.lykn`/`check-all.lykn` under `cumulative/`, `current.json`,
  `current.log`, `current-score.log`; both commands exit 0. The eight prior
  precise ordinary-formal observations remain explicitly outside the scorer,
  not silently counted as successful programs. All fifteen scored families
  have plain/generic-neighbour variants and native checked/stripped plus staged
  Public/browser. Outputs and relevant input/arity/signature/finite diagnostics
  are checked, not just exits.
* **63/63 focused tests, five existing files:** `focused.log`, exit 0, no
  filtered/ignored tests. Selected parametric-callables, higher-order-calls,
  argument-origin-effects, contextual-callback-throw and binding-walker-parity.
  Public routes use the immutable import map; the parity subprocess uses the
  explicit release `LYKN_BIN`, own TMPDIR and required narrow permissions.
  The separately filtered original lesson consumer also passes 1/1, 14 filtered
  (`existing-consumer.log`); it overlaps the 63 and preserves the final array.
* **59 changed-file documentation fences:** the copied Guide passes 41/41;
  copied Book closures/values pass 2/2 and 3/3 (`docs.log`, individual results).
  Skill passes 13/13 with its existing FS/named-options assets and documented
  skill-relative cwd (`skill-proper-context.log`), exit 0. Zero skipped.
  The Guide and Book's new source shape is the independently executed lesson;
  CC additionally extracts/evaluates both new fences and the source (6/6).
* **Retained current compiler evidence:** the immediately preceding independent
  release pass reproduced 212 native and 212 staged LS-05 expectations on the
  same compiler/binary digests. The LS-06 delta changes only source examples
  and prose, so that proof remains pinned release evidence, not a fresh LS-06
  424-row run. Earlier [LS-04](artifacts/cdc-local-signatures.md),
  [LS-05](artifacts/cdc-ls05.md) and prerequisite review records remain historical.

Native calls use own absolute XDG and explicit normal
`DENO_DIR=/Users/oubiwann/Library/Caches/deno`. Observer runtime is Deno 2.9.6;
this is distinct from the lead's Deno 2.7.7 pinned size toolchain. All authored
helpers and scoring logic are Lykn; only compiler-generated JS is executed.
Raw observation JSON retains actual exits, output and compiler warnings.

## Review and limits

The lesson prioritizes a useful ordinary call: capture finite 2, establish
one exact callback, retain an unannotated alias and apply it. It prints JSON
while leaving the original three-element eval value available. Guide ID-12 now
states the TDZ truth; ID-13's heading agrees with its define-before-use advice.
The skill is concise and points to the source lesson/Guide. Book Chapter 7 adds
the same lesson and distinguishes broad returned callability, with `.html`
links. Named generic identity in `1-func.md` is unchanged; direct and fixed-use
controls still work. CDC independently searched all Book `src/` for exact/stored
callable terms, `:function` and identity, reviewed the relevant contexts and
compared CC's path/disposition table. This is a topic audit, not whole-Book
acceptance or an unrelated scope/interop rewrite.

Current source review/identity checks retain the existing finite-literal
arithmetic rule and lexical invalidation; an arbitrary number may be infinite.
Bare `:function` does not establish an exact relationship, and native does not
universally accept widening an exact local slot directly to bare `:function`.
The prose promises no such widening. Any/unknown/non-slot results, broad factory
returns and immutable names versus mutable referents remain separate. No new
factory inference, general return inference, language feature or API is claimed.

**New parent blocker:** `observe-boundary.lykn`, `boundary.json`/`.log` freshly
reproduce sixteen bare-versus-host, plain/generic-neighbour observations. Four
bare native checked/stripped observations accept and eval to 42 despite skipped
`(step "tea")`; corresponding four Public/browser rows reject. All eight
host-operand observations reject. The lead independently found worse selected
bad-call and typed-bind cases. D-2612-MCAL and lead-owned S02e retain this as
unmet parent ST-02/RF-02 work. It is not a new accepted exception or proof that
all module contexts were covered. The LS-05 original host-operand and ordinary
local witnesses remain correct; LS-06 prose makes no blanket skipped-call claim.

## Retained attempts

CDC's initial setup helper used an unsupported parenthesized method receiver;
its compilation and absent-dependent-file failures counted as no observations.
After binding the receiver, the first cumulative launch failed closed because
new XDG changed the default Deno cache (`cumulative/cache-failure.log`). Explicit
normal DENO_DIR repaired the setup. No dependency was fetched or policy bypassed.

The first teaching score was 64/68 because two JS arity rejects used `expects
1 argument(s)` and two JS top-level erasure rejects used `cannot escape without
an exact function type`; expected predicates were too specific. Original JSON,
log and failures are retained as `teaching-initial*`; actual rejections were
never counted as acceptances. Corrected predicates require the actual relevant
diagnostic and all 68 pass. The first focused run passed 32 tests then failed
module loading on denied LYKN_BIN env access (`focused-env-denied.log`); retry
uses the explicit pinned binary and minimal permission, yielding 63/63. A status
message prematurely transcribed 64; it was corrected after reading the 63 log.

An initial multi-path docs command selected Guide only; `docs-guide-only.log`
retains 41 passes, not four-file coverage. The corrected repeatable --docs run
selected 59, passed 58 and failed unchanged skill FS import in the copied root.
Baseline skill reproduced 12/13 with the same missing fixture. Correct directory
layout and copied existing assets then gave 13/13. CC separately retains its
source-cwd cache failure (which wrote ignored default doctest output), helper
receiver failure and initial 42/44 skipped-call probe. The latter's original
failure JSON was overwritten by CC; its source/outcome are honestly recorded,
and CDC's independent sixteen-row reproduction supplies fresh raw evidence.

## Reconciled lead gates and row walk

The [lead receipt](../artifacts/ls06-composition.md) records exact-patch full
`make check` and its second clean postcommit repetition: 2,468 Rust across 70 groups, none
ignored/filtered; 1,978 JS/Lykn with 121 steps; 502 docs. Independent lead replay
has 1,560 records; pinned DD-37 remains 115,242 gzip, 7,638 below 122,880.
Postcommit citation check passes 66 docs. Whole Book final is 545/545 with the
release import map; standalone 544/545 retains baseline BK29 import failure,
owned separately by lead. Lead verified both new links in HTML/EPUB and owns
mdbook gates. These lead runs are reconciled attestation here, not mislabeled
as CDC execution. Populations overlap.

| Row | Independent disposition |
| --- | --- |
| LS-01 | Met; retained pinned pattern-shadow checked/stripped rejections and red history. No compiler delta since LS-05. |
| LS-02 | Met; retained canonical binding-site/alias/rest/key/discard scope proof; fresh 120 local assertions and binding-walker tests preserve it. |
| LS-03 | Met; retained rejected scope/effect candidates and final restoration review; fresh flow/effect/Any controls and current unchanged compiler identity support applicability. |
| LS-04 | Met at its local-slot boundary; fresh 120 assertions and generic/alias/input/result controls agree. Eight ordinary precise-formal legacy observations remain separate. |
| LS-05 | Met for actual Any/scalar/local ordinary-return and original skipped host-operand obligations; pinned 424 plus fresh targeted evidence. Wider module-call inference is explicitly not accepted. |
| LS-06 | Met; observable original results, Guide/skill/Book delivery, independent targeted proof and reconciled full/citation/replay/size gates at the exact committed hashes. |

## Bubble-up check

[Closing report](closing-report.md) accounts for all six rows and preserved
prompts, reports and failed attempts. S02b delivers the assigned local-signature
and teaching increment without compiler expansion. Scope-as-specified versus
delivered has no silent teaching omission. The new module-call gap changes the
parent completion assessment: ST-02/RF-02 must remain open, with lead-owned S02e
recorded before next affected work. Parent independent disposition is in
`../slice02-stored-function-signatures/cdc-verification.md`. Lead owns that
parent plan/ledger/close and arc-plan amendment; CDC does not write them here.
S02b acceptance does not close S02/Arc01, authorize S03 or integrate releases.
Explicit Duncan readability/arc acceptance, release integration and external
publication remain separate. [Retrospective](cdc-retrospective.md) completes the
Autonomous Mode slice duty.
