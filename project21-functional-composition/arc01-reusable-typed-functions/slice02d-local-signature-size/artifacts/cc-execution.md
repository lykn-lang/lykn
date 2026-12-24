# S02d CC execution

## Input and readback

Loaded the full S02d prompt, plan, ledger, source AGENTS, functional receipt,
S02b ledger and CDC record. Consulted the installed JavaScript/Deno, testing,
collaboration and verification guidance and repository Lykn reference.
The functional pin is preserved in `target/p21-cc/s02d/input` in the callbacks
worktree. It includes the patch, official pinned output and source/CLI hashes.
The [functional receipt](../../artifacts/ls04-functional.md) identifies the
immutable export and 920-entry packet. Patch fdcb5e5c, CLI 5c936c31.

At expander-core.js:3694, :3979, :4574 and :5757 two weak sets distinguish
checked function lowering from generic-owner erasure. A single private map
can retain the distinction. At :4547 local classification already uses one
name-node map and normalizes only recognized annotations. At :5547 fixed
registration maintains the module catalog and removes stale local facts;
local proof must remain separate. At :4580 exact generic specialization
uses synthetic argument facts. Binding.js:52–75 observes executable slots
through the canonical walker. Preserve its private observation, public
results, keyword checks, lexical scope, and quote/kernel handling.
Share only equivalent preparation and lowering. Preserve effects, finite
literal provenance, diagnostics and the four-route behavior.

Baseline pinned 843,202 raw / 389,119 minified / 114,941 gzip, exit 2.
Cap 114,688, 253 bytes over. Functional receipt records 464 local outcomes,
548 earlier records and 16 private controls. CDC recorded 120 four-route
observations and 67 focused JS tests. No native edits or CLI replacement
are authorized for this slice.

## Initial sharing trials

| Trial | Raw / minified / gzip | Exit | Disposition |
| --- | --- | --- | --- |
| Private annotation lowering map, expander 0c6e3b89 | 843,078 / 389,047 / 114,867 | 2 | Retained, saves 74 gzip |
| Shared parameter preparation, expander d9f4aace | 843,105 / 389,050 / 114,875 | 2 | Reverted, 8 bytes worse than preceding trial |
| Shared local annotation kind, expander 78c56c40 | 842,970 / 388,995 / 114,862 | 2 | Retained, saves 5 gzip |

Full pinned outputs are `target/p21-cc/s02d/step1-size.log`,
`step2-size.log` and `step3-size.log` in the callbacks worktree.
The binding source remains baaeea11. The last trial is 174 bytes over
the cap. Each trial refreshed the embedded compiler. No native source changed.

## Classifier extension readback

Iteration 01 authorizes classifier.js and its mirror only for parameter
preparation and, if still needed, discard-pattern recursion. At :852–880 Fn
captures parameter requests before preparing anonymous parameters and wrapping
its tail. At :1004–1040 GenFn validates yields and captures both parameter and
yield owner requests before the same preparation. Share preparation at those
exact points, retaining owner context and generator instrumentation. The
capture helper at :590 recursively visits parameter slots and must remain in
place. At :1510–1543 discard normalization recurses through array entries,
the first default/rest/spread operand, and object alias targets only. Its
alias-key check and metadata copying must remain unchanged. Relevant controls
include generator.test.js, generator-formal-boundaries.test.js,
default-params.test.js and remaining-discard-bindings.test.js. Measure each
change separately; do not open catch projection or other classifier work.

## Classifier measurements and freeze

| Trial | Raw / minified / gzip | Exit | Disposition |
| --- | --- | --- | --- |
| Shared Fn/GenFn anonymous preparation | 842,905 / 388,930 / 114,890 | 2 | Reverted, 28 bytes worse than 114,862. Yield-owner capture remained before preparation. |
| Shared discard recursion | 842,943 / 388,993 / 114,860 | 2 | Retained, 2 bytes smaller than 114,862. Array entries recurse; default/rest/spread recurse only at index zero. Object handling is unchanged. |

Final gzip is 172 bytes above the fixed 114,688 cap. The bounded areas are
exhausted. No catch projection work was dispatched or performed. The final
size and test logs are `target/p21-cc/s02d/classifier-discard-size.log` and
`classifier-discard-tests.log` in the callbacks worktree. The first classifier
trial was measured directly in the terminal before reversion.

`make refresh-embedded-compiler` completed and the full
`diff -qr packages/lang crates/lykn-lang/embedded/packages/lang` was empty.
`bin/lykn build` staged the packages. Raw, embedded and staged classifier
SHA-256 is `1dff6924a3abc7fb78ddc664392a5d99e3f01efad7438a1deff63ab353f22c92`.
The matching expander SHA-256 is
`78c56c40ef75956de849f2cdffdd94289fc97ac9f8f4019a9009031dfe8dfb5a`.
Binding remains `baaeea1197e8653e73310bde5ab30ba9b95a229604543ec7732a8cc25afd372e`.

The focused `deno test --config project.json -A` run covered
`test/forms/parametric-callables.test.js`,
`test/expander/binding-walker-parity.test.js`,
`test/forms/generator.test.js`,
`test/forms/generator-formal-boundaries.test.js`,
`test/forms/default-params.test.js`, `test/forms/discard-bindings.test.js`,
`test/forms/remaining-discard-bindings.test.js` and
`test/forms/public-generated-names.test.js`. Result 89 passed, 14 steps,
0 failed. These are staged Public/browser checks. No native build, full gate,
Git mutation or further source edits were performed. Lead owns independent
replay and the decision on the conditional next scope.

## Catch projection readback

Iteration 02 authorizes binding-projection.js and its mirror only. At
:568–613 declaration traversal records identifiers except data/label origins,
static object keys and unknown-node walk fallback. At :615–641 expression
traversal visits default RHS and computed keys in order, without unknown
fallback. At :643–646 visitCatch completes declarations before expressions
and creates the body region afterward. The shared traversal must keep that
two-pass ordering and the property/array/assignment/rest path distinctions.
The ordinary narrower visitor at :519–535 stays unchanged. `addBinding` and
`recordOrigin` at :119–174 preserve occurrence identity and ordering; `walk`
supplies the declaration fallback. Compare all fields for both option sets
using the lead's 48-case projection oracle, then focused behavioral tests
and the unchanged pinned size gate. No label-search or surface-helper work
has been dispatched.

## Catch projection result

Shared two-pass catch traversal and property handling measures 841,437 raw /
388,237 minified / 114,829 gzip, exit 2. This saves 31 bytes against
114,860 and leaves 141 bytes over cap. The full log is
`target/p21-cc/s02d/catch-size.log`. Binding projection SHA-256 is
`bda18a3570c12d3c3dd83e1f78fc5a940d0ff1c951badaed1d0ada86a55cc79d`.
Raw, embedded and staged copies match. The full compiler mirror diff is empty.

Copied the lead's generated projection-equivalence.js to ignored scratch,
with a package symlink to the current raw compiler. Running it with
`deno run --config project.json -A` produced
`target/p21-cc/s02d/catch-projection.log`, byte-identical by `cmp`
to `target/p21-lead/ls-functional-projection.log`. All 48 cases include
both option sets and every snapshot field. After `bin/lykn build`, the
same eight focused files listed above passed 89 tests / 14 steps, zero
failures. The log is `target/p21-cc/s02d/catch-focused.log`.
The classifier trial is retained pending an under-cap candidate, when
the prompt calls for remeasurement without it. No other scope opened.

## Label search result

Removing the unreachable declaration-leaf containment search measures
841,059 raw / 388,067 minified / 114,783 gzip, exit 2. It saves 46 gzip
bytes, leaving 95 above cap. The pinned output is
`target/p21-cc/s02d/label-size.log`. Binding projection SHA-256 is
`c929cbb4a42b0b457213941e5125a12cb4a71529a35139e8d2ccfb7abaaa1bbb`.
Raw, embedded and staged bytes match and the full mirror diff is empty.

The lead's generated label oracle, run against raw source from ignored
scratch, produced `label-projection.log`, byte-identical to
`target/p21-lead/ls-functional-labels.log` for all 30 snapshots. The
48 catch snapshots still compare byte-identical. After `bin/lykn build`,
the eight earlier focused files plus binding-projection.test.js,
writer-origins.test.js, label.test.js and break-continue.test.js passed
163 tests / 14 steps, zero failures. See `label-focused.log` in the same
scratch directory. Structural invalid-label cases do not imply runtime
success. The classifier rollback remains conditional on passing the cap.

## Callable projection lookup readback

Iteration 04 authorizes surface-helpers.js and its mirror. At :199–216
settleClauseIterator projects an expression probe and gates overlap on owner
and body. At :261–271 bodyVarCopies returns null for missing owner/body.
At :319–325 and :532 ownBodyHoistPlan uses the same owner/body and parameter
region for its seed plan. At :636–652 iteratorProjectionSafe requires an
owner and checks the parameter region. At :743–780 callableBodyOverlaps
consumes the original projection and parameter order. At :810–855 and
:995–1007 the generator and ordinary staging paths differ in projection
position and early-return conditions. Share lookup without replacing missing
regions with empty usable facts. Preserve the same projection object, all
parameter binding identities, and existing order of effects and allocation.

## Label search readback

Iteration 03 authorizes removing only the unreachable search in
binding-projection.js:818–838. The label creation sites at :372–385 and
:727–781 copy origin.astPath. Writer-origin-projection.js:85–169 assigns
that path at the Identifier/PrivateIdentifier leaf. A declaration leaf
cannot contain a distinct use leaf. visitLabelUse resolves lexical targets
through the active stack and stops at a callable boundary. The postwalk
search therefore cannot find a declaration. Keep normalization of unbound
uses, including those recorded by generic visitIdentifier, and retain the
bound skip and duplicateExact calculation. Allocation at :1059–1100
still depends on ownerPath and overlap helpers, which remain unchanged.
Compare the 30 complete label snapshots and 48 catch snapshots, then
test actual valid-label and formal behavior. Invalid-label controls are
structural only.

## Final projection result

The combined role/label allocation pass measures 840,202 raw / 387,755
minified / 114,734 gzip, exit 2. It saves 49 gzip bytes against the label
checkpoint and remains 46 bytes over the fixed cap. The pinned output is
`target/p21-cc/s02d/final-projection-size.log`. No further variants were
run. The classifier's 2-byte trial remains because the candidate is over.

Binding projection SHA-256 is
`fa0bb81f0a87488ca64421978c2cbcc583e2ecdd9f8baa0d78140caa2ab75015`.
Raw, embedded and staged bytes match, and the full compiler mirror diff is
empty. Expander remains 78c56c40, classifier 1dff6924, and surface helpers
59ef700d (identical to functional input).

The generated label and catch oracles produced byte-identical complete
30 and 48 snapshots against the functional baseline. See
`final-label-projection.log` and `final-catch-projection.log` under
`target/p21-cc/s02d`. After staging, the 15 focused files in
`final-projection-focused.log` passed 182 tests / 24 steps, zero failures.
The population extends the previous 12 files with ordinary-formal-boundaries,
async-formal-boundaries and destructuring-params. Freeze for independent
review. The fixed size gate still fails, so no acceptance is claimed.

## Surface lookup result

The shared owner/body/parameter lookup and staging option setup measured
840,387 raw / 387,673 minified / 114,832 gzip, exit 2. Despite the
smaller raw output, this is 49 gzip bytes worse than 114,783. The trial
SHA-256 was `97deab88f20ab7dcf7d49846682c7c5dd4957d477347500b6c16ec91024d4ab7`.
Its staged focused run passed 182 tests / 24 steps, zero failures
(`target/p21-cc/s02d/surface-focused.log`). The size output is
`surface-size.log` in the same directory. The unhelpful trial was reverted.
The raw surface helper again matches the functional input byte for byte,
SHA-256 `59ef700d6b7b23c1374dae5c9aabe39e355878a286530e650b30ea939b0cdfb2`.
The embedded compiler was refreshed and the complete mirror diff is empty.
The retained label checkpoint remains 114,783 gzip, 95 bytes over cap.

## Final projection pass readback

Iteration 05 permits one combined pass. VALUE_ROLES at :10 contains only
value/write/auto, so the extra resolveValues conditions at :834–836 cannot
exclude an admitted row. The three label creation sites at :372–385 and
:727–781 initialize declaration physical names from the normalized name.
The postwalk :790–795 sequence resolves values and allocates bindings
before labels, with no intervening duplicateExact consumer. Its only read
is in allocateLabels at :1061. All declarations allocate in filtered walk
order and each physical name is written only at :1085 after initialization.
Thus an earlier index is assigned and a later index still has its preferred
physical name. The original inner suffix loop checks preferred blockers only
after the first suffix. Preserve that distinction, exact-name/callable/
overlap guards, and unbound normalization at :818–825 before blockers.
Keep field insertion and occurrence order. Compare all 30 label and 48
catch snapshots and run focused behavior tests before freezing.

## Temporary budget amendment readback

The budget-policy prompt authorizes two phases. The script at :105–120
compares gzip length against budgetKiB multiplied by 1024, preserving the
historical baseline and reporting. The docs at :14–21 describe the previous
112 KiB policy and historical measurements. First change only the constant
and policy documentation to the explicitly approved temporary 120 KiB
(122,880 bytes), with review at Arc01 closing or before another increase.
Preserve the 112 KiB failure and historical numbers. Capture the exact
policy-only diff and pinned measurement while compiler bytes remain fixed
at fa0bb81f / 78c56c40 / 1dff6924 / c929cbb4. Then restore classifier
and its mirror verbatim from 4d6dcb27 and measure separately.

## Budget amendment phase A

Changed only the script's budgetKiB and the policy documentation. The old
112 KiB failure remains recorded above. The pinned run now reports
840,202 raw / 387,755 minified / 114,734 gzip, exit 0 within 120 KiB
(122,880 bytes). Compiler bytes remain unchanged. Before classifier
restoration, captured `policy-only.patch` (SHA-256
`a16cbc38085066441d4ffa780277f5ecabb125dfcf412fd892758de5549de9d3`),
`policy-only-size.log` and `policy-only.sha256` under
`target/p21-cc/s02d`. Paused for CDC's independent phase A check.

## Budget amendment phase B

Correction to the readback above. The c929cbb4 projection hash was an
earlier checkpoint. At phase A the projection was fa0bb81f, expander
78c56c40, binding baaeea11 and classifier 1dff6924. The surface helper
59ef700d matched the functional input.

Restored classifier.js and its embedded mirror verbatim from 4d6dcb27.
Both historical git-show comparisons passed. The full compiler mirror
diff is empty. The pinned run reports 840,229 raw / 387,757 minified /
114,735 gzip, exit 0 under 120 KiB. Restoration increased gzip by one
byte relative to phase A. The earlier 112 KiB failure remains above.

The final named-path hash table is
`target/p21-cc/s02d/restored-classifier.sha256`. The distinct full
measurement is `restored-classifier-size.log` in that directory.
The table records both raw and embedded compiler paths and the two policy
files. Classifier SHA-256 is
`a602c4b1a48fb9750147b0599057c711cabc0fd65441343edcc69aaacf985a6e`.

The initial focused staging command could not find bin/lykn during the
lead's gate lifecycle. The immutable functional CLI
`target/p21-lead/ls-functional/bin/lykn` (5c936c31) staged the packages
successfully. The first focused test then had 152 passes and 30 failures
from the missing default CLI path. A retry using a fresh XDG_CACHE_HOME
also failed before tests because Deno's cache path changed. With DENO_DIR
preserved and LYKN_BIN set to the immutable CLI, the focused run passed
182 tests / 24 steps, zero failures. See the three
`restored-classifier-focused*.log` files. The staged classifier matches
the restored raw hash. This is focused Public/browser behavior with an
archived native CLI, not final native acceptance. Lead owns the final
full gate and parity replay.
