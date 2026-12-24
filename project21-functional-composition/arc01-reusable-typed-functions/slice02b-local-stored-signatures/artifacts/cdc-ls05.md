# LS-05 CDC verification — accepted

This record preserves execution history and the final acceptance below.
Sol 6.1 High CDC directs the same
Luna 6 High CC. Source is `codex/p21-a01-callbacks`, initially clean at
`0c440763d76f9b30ee3fcd09e886cb8749bd74fb`. Lead verified all six hosted CI jobs
in run 51542455111 before authorizing LS-05. The slice plan and
[bounded prompt](../cc-prompt-ls05.md) preceded CC edits; lead agreed the design
readback. No factory, teaching, emitter, role or release work is authorized.

## Independent baseline and design

CDC ran 64 observations from eight sources, each with and without a generic
neighbour, through native checked/stripped and Public/browser. Evidence is in
the assigned source worktree under `target/p21-cdc/s02b-ls05/`: `baseline.json`,
`baseline.log`, `observe-baseline.lykn` and generated output. The observer uses
the immutable accepted staged JS compiler and copied release CLI, avoiding the
concurrent CC edits. JSON retains actual compile/run exits and diagnostics;
empty printed stdout alone is not success evidence.

The witnesses distinguish known slot contradictions from non-slot literal
returns with the same existing runtime guards. They also cover unknown host
returns, scalar let proof, erased `:any` let proof, a skipped bad slot use,
module alias and literal-selected safe result. All 64 are baseline evidence,
not a claim that all outcomes are correct. Native currently misses the known
contradiction and skipped use; native also loses scalar let result proof.
Public/browser reject the plain module alias as an escape. Non-slot and unknown
ordinary returns and literal-selected result inference are preservation controls.

Source review identifies the native ordinary stored-use visitor as the bounded
static checking path. Its lexical facts already distinguish exact callables;
ordinary named call results deliberately remain unknown. `infer_let` currently
discards its result after canonical lexical/effect restoration. JS already
infers let tails, while its ordinary function value-tree visitor ignores return
metadata. Reuse these paths; compare only proved stored-slot results, retain
unknown and broad returns, and do not promote ordinary result annotations into
construction evidence. Scope restoration must retain real effects.

Lead supplied five/edges/flow controls. An implicit-false `if` arm must count as
fallthrough, while an unconditional return/throw must not supply a later normal
tail. Strict callback all-branch checking and literal-selected result inference
remain separate policies. Typed terminal explicit return emits invalid JS on all
four routes at baseline (Project03 NE-C05); its positive remains a legacy emitter
control. Wrong proved explicit returns still require static diagnosis.

## First candidate checkpoint — CC report, not independently accepted

CC reported first meaningful JS size 842,419 raw / 388,737 minified / 115,053
gzip, exit 0 under the unchanged temporary 122,880-byte cap (+318 from 114,735).
The short expander hash was `1e6c6247`, with matching embedded mirror. Red tests
first demonstrated two native and one JS unexpected acceptances. CC logs are
under `target/p21-cc/s02b-ls05-red-rust`, `s02b-ls05-red-js` and
`s02b-ls05-size-first`; exact files and frozen hashes remain to be checked.

Lead preview found a module-slot registration/shadow lookup gap and supplied
erased-alias witnesses under its `widen/inputs`. CDC forwarded these, including
explicit `:any` and broad `:function` erasure, to CC. No freeze or acceptance is
claimed. Independent candidate replay, source review and lead full gates remain
open. Initial mistyped baseline paths were corrected before the actual replay;
truncated directory output was not treated as complete semantic intake.

## Independent WIP review and corrections

CDC ran raw source JS only (no staged Public/browser or native claim): 72
flow/widen/module observations in `preview2-raw.json`/`.log`, then 78 including
three own reachability controls in `preview3-raw.json`/`.log`. Each fixture has
plain and generic-neighbour forms. The preview2 end hash was `7ced330e`; these
were changing-tree observations, not a frozen hash receipt. Explicit erasure
negatives reject and local plain aliases return 42. Module plain aliases still
reject due to wrapper/signature normalization; full and literal-true abrupt
prefixes still incorrectly compare an unreachable later tail. Sent to CC.
The module ordered-value rejection remains a separate baseline gap.

Own dead explicit return prints `safe`; dead bad slot argument rejects with the
intended incompatible-input diagnostic. A later explicit return after an early
return compiles but reaches the legacy emitter syntax defect. No emitter work
is inferred from that observation. A helper first failed because `set!` permits
one target/value pair; `raw-helper.log` retains that failure and the corrected
helper uses separate writes.

CDC and lead rejected the draft end-of-module replay seeded only with slot
facts: it loses declaration order/scalar evidence and risks repeated checking.
CC was directed to reuse incoming state at the original call site, preserve
effects under a saved snapshot, and avoid duplicate ordinary diagnostics.

CDC also supplied a nested named-function context control at
`flow-own/named-closure.lykn`: an inner numeric explicit return must not inherit
its outer function's string return context. Accepted baseline compile and
runtime print `safe` (`named-closure-base-v2.*`). The initial terminal-return
version reproduced NE-C05 and is retained separately. CC must verify all real
callable boundaries reset the owning return context and preserve lexical masks.

## Staged JS checkpoint and native correction 01

CDC independently ran 192 Public/browser observations in
`staged1-staged.json`/`.log`. Raw and staged expander SHA-256 both remained
`db2e2c28b24a69e9dbba9aa2c7a5dfc696ea571c6d6a487a41399cc4be24e0e9`
before and after execution. The two routes agree on each fixture/activation
pair. Known contradictions and skipped invalid uses reject; scalar let and
plain aliases return 42; erased proof rejects; unknown returns retain 42;
non-slot literal mismatch remains a runtime guard; selected result and named
closure controls print `safe`. The two recorded baseline boundaries (ordered
module value and later explicit-return emitter) remain separate. This is scoped
JS evidence, not native/full acceptance.

The native draft moved to incoming module state but still replayed the whole
expression and filtered diagnostics afterward. CDC raised that source concern;
lead agreed to require targeted skipped-use traversal and no post hoc filtering.
[Correction 01](../cc-prompt-iteration04.md) records the bounded change. Lead's
pre-review CLI is diagnostic-only; no stable native checkpoint is accepted.

Helper extension attempts with an invalid expression `cond` shape are retained
in `raw-helper-v3.log`/`raw-helper-v4.log`; the corrected nested conditional
compiled before the 96 raw and 192 staged observations. An empty generated
script from a failed compile was not counted as verification.

The Lykn validator `score-staged.lykn` independently checked intended compile
diagnostic substrings and actual runtime codes/values: `staged1-score.log`
reports 192/192 met, exit 0. The denominator includes the two explicitly
retained baseline boundaries; it is not a claim they are repaired.

Before the native correction freeze, CDC added `flow-own/let-prefix.lykn`:
an early return inside a scoped let followed by a numeric slot tail in a string
ordinary function. Accepted native and both immutable JS routes print `safe`,
with and without generic activation. Candidate JS `db2e2c28` instead diagnoses
the unreachable numeric tail (`preview6-raw.log`). This is a demonstrated
ordinary reachability regression within LS-05, sent to CC for repair. The
expanded immutable JS baseline has 196 records in
`baseline-expanded-staged.json`/`.log`; those baseline outcomes are preserved,
not all endorsed. Native baseline output is `let-prefix-base.js`/`.log`.

## Final independent disposition — accepted LS-05

Source commit `d1c82ab8bf8f2d17a83a4b333f92df01949434d2` contains exactly the
reviewed patch
`e03732917d8cdb7fd0cf53a03d0151096ba5c6ee717b4e3113535d3f0076c90d`.
Lead reports postcommit cited paths green (66 documents / 601 historical entries).
CDC independently reread exact HEAD and clean status and verified the committed
patch SHA-256 equals the frozen review patch. Its final isolated export is under assigned source
`target/p21-cdc/s02b-ls05/independent-final`; the package build and checks ran
there without changing shared source, bin or staging.

| Verified item | SHA-256 |
| --- | --- |
| Native checker | `06220220a3483eeb6fae3ec3e0e4c5aecf5fecfa9302613be2e8f1c0bb0ac7bf` |
| Raw/embedded/staged expander | `d67e1fbdecf897bc923d30e772e862eb87edabe5a5cd3160a6416b151193309f` |
| JS regression file | `a786287648f07b6b98094e839a0ac88aca001e3ff2a77b1ae3ac7c1446c696d8` |
| Copied final lead CLI | `b1c59ace63c606965ce7f4b9bfffeafad68e216783c6781eb89136964d4eb734` |

* Native checked/stripped: 212/212 asserted outcomes, with generic-neighbour
  variants (`final-complete-native.json`, runtime and score logs). Compiler
  warnings are retained separately in each row's `compileStderr`.
* Staged Public/browser: 212/212 asserted outcomes (`final-staged.json`, runtime
  and score logs). The Lykn scorer checks intended diagnostic substrings, actual
  compile/run exits and values. These 424 records include explicit retained
  baseline boundaries; they are not all successful programs.
* Five focused existing JS test files: 137 passed, zero failed
  (`independent-focused.log`). Actual S01 testing macros compile and execute:
  two sync/async tests passed (`independent-macro-*`). Fresh absolute XDG with
  normal DENO_DIR extracts the final compiler; full embedded-tree comparison is
  empty (`embedded-cache.diff`).
* Official pinned DD-37: 843,930 raw / 389,502 minified / 115,242 gzip, exit 0,
  historical baseline 27,906, Deno 2.7.7. The Make wrapper resolves the enclosing
  callbacks Git root; this provenance is explicit. Direct measurement of the
  copied source gives identical minified/gzip sizes and 843,942 raw bytes due to
  path comments, exit 0. Logs: `independent-size.log` and
  `independent-export-size.log`. Margin is 7,638 under 122,880; policy, baseline,
  comparator and tools are unchanged.

Source review confirms no module replay or diagnostic filtering remains. The
existing literal-if path checks only its skipped arm under saved incoming flow,
retains selected outgoing effects and preserves source diagnostic order. Ordinary
return context belongs to each callable and reaches possible normal tails or
explicit exits. Specific stored results are compared; actual Any is unknown.
Scalar let proof is filtered before canonical scope restoration, retaining real
effects. Aliases reuse signature facts and broad erasure removes precise callable
evidence. No definition/unresolved call authority or ordinary/factory result
annotation inference was added.

Final native wording is verified: `stored function result :number does not match
expected :string`. Existing constructor diagnostics elsewhere remain. Earlier
CLI `416038a2`, native `80d8a203`, and diagnostic-only `d87f3b00` are superseded.
Lead Any and typed-Any-formal controls exposed the last false contradiction;
final dynamic controls return 42 on all routes. Earlier JS exact-signature and
parameter limits remain rejected. Module ordered-value JS, NE-C05 emitter,
non-slot runtime guards and unproved arithmetic retain explicit dispositions.

[Lead final gate](../../artifacts/ls05-composition.md): 2,468 Rust / 70 groups,
none ignored or filtered; 1,978 suite / 121 steps; 501 docs. Historical, local,
extra, dynamic and packet replay pass, and pinned gzip agrees. These populations
overlap. LS-05 is met; LS-06, parent S02 and arc obligations remain open. No
additional release integration is authorized or claimed.

## Retrospective and retained failures

Positive preservation controls were as important as negative proof. Whole-
expression static replay passed many examples but regressed valid lexical
evidence; checking at the existing literal-selection boundary removed duplicate
work instead of filtering symptoms. Any controls caught a different mistake:
a known slot declaration does not make its broad result proved contradiction
evidence. Keep both witnesses when reviewing flow changes.

Reachability follows real statement semantics. The let-prefix control showed
that a return in the compiler's lexical blocks exits the owning function. The
first named-function control merely reproduced terminal-return NE-C05; adding
a following expression yielded a valid context-boundary test without assigning
emitter work. Literal-selected and non-slot controls prevented a blanket ordinary
return checker. The two formal corrections remain issued history in
[iteration 04](../cc-prompt-iteration04.md) and
[iteration 05](../cc-prompt-iteration05.md).

CC's first Cargo attempt hit a stale embedded mirror; refresh/retry is retained.
A focused Cargo test was later launched during lead's no-Cargo window after
misreading the instruction. It finished before the stop reached CC. Lead marked
the overlapping full run superseded and reopened the window explicitly; this
is an execution deviation, not a waived gate. Final focused/clippy/full receipts
use the corrected freeze. A first JS Any positive used a concrete argument
outside the preexisting exact-input limit; the typed-Any-formal witness repaired
the test without widening product policy. Lead separately retains its full-run
freshness failure and local-scope launch failure/retry.

CDC's first native observer accidentally authored `if` with extra operands.
Compile statuses existed but runtime fields were absent; those 212 rows are
preserved as `final-native-helper-failure.*` and count as no runtime evidence.
The corrected generated helper was inspected and rerun, then extended to retain
compiler warnings separately. Final native rows contain actual execution and
strict scoring. Earlier helper syntax/path failures are retained above. Several
incoming messages aborted tool calls before dispatch; only confirmed completed
writes/checks are credited. All helpers/scorers are Lykn; generated JS is ignored
scratch. No further size refactor, policy increase, teaching, factory or external
integration was performed. LS-06 remains open.
