# S05 sole independent verification — PASS

2026-12-13. Actual reviewer: `/root/arc06_composition_review`, requested OpenAI
gpt-6.1-sol/high under the authorized Autonomous reviewer convention. Implementer
is the separate Luna/high CC context. Backend identity beyond dispatch is not
inferred. CDC coordinates this record; there is no second CDC verification run.

**All three repair outcomes are independently accepted at
3627901409018217552adb5d8b664512445f427a, tree
5b1755c124f1ac63ddcf00cf4b721371c36a8d23.** No blocking finding remains in
this change. Root's authorized ff-only parent-feature merge is still the slice
closure prerequisite; this verdict does not claim that merge has occurred.

## Reviewed change and disposition

Actual checkout is clean on `codex/cli-plugin-validation-fix`. I read the complete
two-file delta from dc121515e1ee748ab0ffbc1b6da7dd982ffd2d18, the affected
registry/local/shared-validator paths and the final guide against the approved
S03 schema contract and production decoding/validation. The only source paths
changed are `crates/lykn-cli/src/plugins/package.rs` and
`docs/guides/15-lykn-cli.md`. I made no source/index repair or commit.

| Row | Independent disposition |
|---|---|
| A06-S05-01 | PASS. package.rs336 now sends the selected capability vector through the existing shared validator with canonical consumer root, before registration planning, graph preparation or activation. Ordinary error propagation and stable argument order/deduplication remain. The four read/write × preview/actual root-symlink controls reject and preserve manifest/absent lock/cache. |
| A06-S05-02 | PASS. I executed both exact native selectors at the final head: one test each, zero failures/ignored, 258 filtered each. The healthy test exercises twelve read/write × config/`.`/nonroot-symlink × preview/activation cases. Both use the production registry-add path with existing synthetic registry inputs; they do not replace the validator or claim live registry-v2 transport/runtime proof. |
| A06-S05-03 | PASS. The shipped reference now specifies source/descriptor shapes and asset defaults, strict v1/v2 presence/null/unknown/duplicate behavior, counts/units, env/net/path grammar and bounds, selectors, exact installer acknowledgment, metadata-only restrictions and build/dist/public-v1 boundaries. The final guide595 sentence describes preserved representations consistently with source-assets-optional/descriptor-assets-required. No schema, policy, dependency or command change is introduced. |

The preserved old-code discriminator was inspected, not replayed. Its one
selected root test failed with all four cases returning `Ok(())`; actual-add
cases changed the owned manifest and created lock/cache. No root-granted
provider was invoked. Earlier masked/zero-selected attempts are excluded.
The existing raw was copied unchanged to
[retained-c02-old-red.log](artifacts/retained-c02-old-red.log) for shared access.
Its original execution was at dc121515 plus test-only dirty additions before
the production fix, not at the S05 final head. Exact original command was
`cargo test -p lykn-cli registry_v2_root_symlink_capabilities_are_rejected_before_preview_or_activation`,
same source cwd, native exit101; no explicit env assignments, inherited values
unrecorded. Zero-test filtered targets in that log are exclusions.

## Personally executed checks

Both commands ran from
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`
at final HEAD 36279014, using Rust 1.97.0, Deno 2.9.6 and Mac arm64. Exact prefix:
`env DENO_DIR=/private/tmp/initial-batch-composition.3onQCg/deno XDG_CACHE_HOME=/private/tmp/initial-batch-composition.3onQCg/xdg`.
These are this review's reused owned caches, not a cold-cache claim.

| Exact argv after that prefix | Native result / raw output |
|---|---|
| `cargo test -p lykn-cli --bin lykn plugins::package::tests::registry_v2_root_symlink_capabilities_are_rejected_before_preview_or_activation -- --exact --nocapture` | exit0; 1 passed, 0 failed/ignored, 258 filtered. [Root test](artifacts/reviewer-root-test.log). |
| `cargo test -p lykn-cli --bin lykn plugins::package::tests::registry_v2_scoped_paths_remain_admitted_for_preview_and_activation -- --exact --nocapture` | exit0; 1 passed, 0 failed/ignored, 258 filtered. [Scoped test](artifacts/reviewer-scoped-test.log). |

The scenario iterations are four negatives and twelve positives inside these
two tests, not eighteen separately selected tests. Raw stdout/stderr is retained.
Final source status remained clean; `git diff --check dc121515..HEAD` exited0.
Both commit bodies have the adjacent required trailers.

## Inspected full gate and precise retention

CC's single unchanged `make check` ran at
9c569237bff73a1c7c8c06948a057d4c754061be/tree
b46be08300fbbc2b1c67d97c8fe2b40b60f15982, from the same source cwd, native
exit0. Exact invocation redirected stdout/stderr to
[make-check.log](artifacts/make-check.log). It had no explicit cache/env
assignments; inherited values were not recorded, so cache provenance is unknown.
This is inspected doer execution, not my independently rerun full suite.

I inspected build/lint results, all Rust target result summaries, the main and
documentation populations and final success footer in the 6,213-line raw.
Strict Clippy/format and source syntax passed; source lint checked 195 files
without findings. Key Rust unit populations were 109/259/1222 with zero failures.
The main Lykn/JS runner passed 1578 across 67 steps; the documentation runner
passed 482/0. That docs
footer is one population. The log ends `All checks passed (build + lint + test)`;
expected error-test names are not failed tests, and zero-selected targets are
not additional proof.

I retain that exact 9c gate for the final head: the entire 9c → 36279014 delta is
only the two-line guide lead sentence, outside code fences. Product code, tests,
dependencies, executable examples/fences and links are unchanged. The affected
guide check was a source-cited semantic reread of the corrected sentence and
complete new reference against the existing decoder/validators; it resolves the
contradiction without changing executable inputs. Under the approved
correction-review rule, no duplicate full suite or package run is warranted.
No full-gate execution is relabeled as occurring at 36279014.

## Scope and handoff

This accepts only S05's three repair outcomes. The component tests establish
installation admission and state preservation on this Mac host, not a public-v2
registry, provider-runtime root-access result, later-filesystem confinement or
Linux/Windows parity. Original 37 child/nine arc/full-feature Linux and human
gates remain separate; the historical batch HOLD record stays untouched.

Source BUILD/output lease is returned to root/CDC with no active command
sessions. Root may perform the authorized ff-only merge into
`codex/cli-plugin-onboarding` at this accepted tree, after which CDC records the
three-row closure/retrospective and updates S04's input. No release merge,
remote action or book work was performed by this reviewer.
