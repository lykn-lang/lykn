# Return-only void increment accepted locally

On 2026-12-15 the CDC independently accepted the contextual rule approved by
Duncan. Recognized value annotations reject `:void` in checked and stripped
builds with `:void is only supported in :returns`. Return annotations keep their
existing behavior. Implicit and bare returns produce undefined, while explicit
ordinary, async and generator completion values remain as written.

This closes TB-03 locally. S10 remains active. Generator and iterator production
remain at the [recorded design boundary](evidence-phase-checkpoint.md), and the
wider TB-04, TB-05, nominal and S11 obligations remain open. There was no
integration, push, release or remote CI action.

## Pins and ownership

Sol 6.1 High served as CDC and independent reviewer. The selected Luna 6 High
Rust CC implemented [D17](../cc-prompt-iteration17.md). The separately selected
Luna 6 High Book CC delivered [D18](../cc-prompt-iteration18.md). Root supplied
distinct independent entry-point, runtime and in-app observations.

| Item | Exact local pin |
| --- | --- |
| Verified release base | `425d4c2df79e53575da2cf8b1f9bf7b359b9fb95` |
| Accepted D08 composition before this increment | `70db112d703b360a7735f8223c42ad25c674974b` |
| D17 implementation and guidance | `893c7f9082804bb5b4d5705abf31e44f132713f3` |
| Test-only Clippy repair and final source | `4b951146cb860281796fa32fe4de1b3da548fc21` |
| Preserved early Book leg | `dad3b23de9066f2bf95367a5f3331dd454597ee3` |
| Final paired Book | `7f1def67d441393cd534ecd30a971ab1ea5fcdfc` |

Source is on `codex/adt-typed-boundaries-11` in the assigned
`.worktrees/contract-predicate-lowering` home. Book is on
`codex/p03-a04-s10-typed-boundaries-book` in its dedicated temporary worktree.
Both tracked worktrees are clean. All three new commits have both required
contiguous co-author trailers. The source implementation changes the 15
reviewed paths. The later repair changes only `classifier/forms.rs`.

The final optimized CLI is sealed at
`/private/tmp/lykn-s10-cdc/target/lykn-void-final-release`, SHA256
`0330f462df5f6cd4a367f386ef3d619158bb2521e019361489291a449571ffe0`.
Verification uses real Rust 1.97, Deno 2.9.6, the actual local consl package and
fresh revision-specific XDG caches. No research dependencies, fake substrate or
Python execution were used. The framework, Rust, JavaScript/Deno, testing and
source-owned Lykn reads from the issued assignments remain applicable.

## Compiler acceptance

The classifier checks parsed annotation roles after shape validation. A shared
post-resolve validation group reaches ordinary nested forms under `lykn check`.
This was necessary because macro-free expansion skips pass 2. The macro route
retains its source-owned check. Unrelated classifier errors keep their owners
and established non-void validation priority. Invalid owned headers are not
mined for apparent executable annotations.

Root authorized the small shared validation caller extension and the matching
one-line correction in `docs/guides/05-type-discipline.md`. The source guide and
Lykn skill now distinguish implicit results from explicit returns. No emitter,
runtime predicate, generator lowering or iterator implementation changed.

| Evidence | Contributor and result |
| --- | --- |
| Canonical `make check` at final source | CDC, exit 0. Rust workspace checks pass, 1,752 JS and Lykn tests with 89 steps pass, and 486 source documentation tests pass |
| Active native admission matrix | CDC, 81 of 81 actual check, checked compile and stripped compile observations pass |
| Preserved return behavior | CDC, six of six compile/runtime legs pass across native checked, native stripped and public compilation. All six complete emitted outputs equal the sealed baseline byte for byte |
| Focused integration tests | CC, five of five native tests and four of four public whole, fragment and browser tests pass |
| Final entry and contextual controls | Root, 21 of 21 native rejection and shape observations and 17 of 17 built public, browser and fragment compile oracles pass |
| Cold embedded compiler | Root, copied final CLI outside checkout with fresh XDG runs the preserved-return test, one of one, and rejects the macro-expanded legacy value annotation during compilation |
| Runtime and representation controls | Root, 20 of 20 comparisons pass. The three extracted and built JS files equal committed source |

The matrix covers direct and nested bindings, local let, constructor fields,
plain/default/rest/destructured formals, parent aliases and generator yields.
It preserves the uppercase user type `:Void`, property keywords, kernel void,
real ignored macro syntax and shadowed calls. A bound function named `quote`
still exposes its executable function argument to the new rule. Direct
diagnostics locate the keyword, including the Book specimen at `2:10`.
Expanded macro diagnostics retain the existing generated `0:0` span.

The original 84-observation oracle included an unresolved bare quote specimen.
Actual output showed unsupported residual code rather than runnable inert data.
That specimen was excluded from the final preservation oracle, and its source
and observations remain in the ignored CDC evidence. The final 81-observation
baseline has 66 failures against the new-policy oracle and zero positive
failures. That count includes the old literal-bind diagnostic, which is now
deliberately replaced. It does not mean all negative programs formerly compiled.

The exact executed [native matrix](void-admission/void-native-cases.lykn) and
[return helper](void-admission/void-return-runtime.lykn) are preserved with both
return fixtures. The return helper records the actual scratch input locations.
Their input copies are preserved beside it. Generated JSON, JS, binaries and
logs remain under ignored `target/` homes.

## Paired Book acceptance

Only sections 5.2 and 7.1 changed in D18. The accepted sections 10.2 and 14.3
were preserved and re-pinned to final source. The three complete modules compile
and run in native checked, native stripped and public modes. The new module
prints `undefined 42`. CDC separately compiled and ran that exact module and
reproduced the negative `2:10` check. Root independently reproduced both native
modes and the public/browser results.

The four-page fence gate passes 14 of 14 blocks with zero skipped. The per-page
counts are two for 5.2, four for 7.1, three for 10.2 and five for 14.3. This gate
proves the existing doctest compilation contract, while actual runtime and
negative diagnostic checks above prove the teaching claims. Book
`make test-build` passes format, Clippy and all 15 real protocol tests.

Configured HTML and EPUB build successfully without configuration changes.
Root read both pages in-app at the actual loopback preview. A later prose-only
correction distinguished runtime output from compiler stdout. Root then checked
that sentence in the final HTML and EPUB and verified archive integrity. The
in-app observation predates only that prose correction. The task-owned preview
is stopped.

Final Markdown hashes are `9b0196036c7182e064d2bc62987f89b5f73f64bce3e621739351062582454e10`
for 5.2 and `af6e06963325fb99c598bc7736ce4823cf7c55a88364451a0a3f1cae2be4414f`
for 7.1. Final EPUB SHA256 is
`4e5722c82dc4feb82a2e2f0ef3ca4b333b188a7726b51578bc92c7d100e56282`.
The per-path outputs and render hashes remain in the Book's ignored
`target/d18-void-book/progress.md` receipt.

## Retained failures and disposition

The first canonical gate exited 2 on Clippy's `cloned_ref_to_slice_refs` in a
new test. The one-line borrowed-slice repair preserved the assertion. The failed
log SHA256 is `253d544a0b5d76f3236538eddd9738dbec56fa0a03263e9ffdb327b81682930e`.
The passing rerun log SHA256 is
`dba2aa388ef157eabddf1ab1bdb6f5d8a4ace89c632270d4516018f24e1399e3`.

Interim native evidence retained the macro-free check gap. A premature browser
test reached stale built packages and was rerun after the real build. The CC's
initial wrong Cargo package selection failed before the corrected build passed.
Book attempts retained the wrong working directory for the import map, sandbox
badge-fetch failure and sandbox loopback failure. Corrected real runs passed.
The existing mdbook-mermaid version warning remains recorded.

The useful process correction was to distinguish source admission, actual
writer behavior and package provenance before selecting an oracle. This avoided
turning an unsupported quote artifact into a new language promise. The
[earlier Book acceptance](book-lessons-acceptance.md), paused prompts and held
generator/iterator questions remain intact. Further implementation or promotion
requires its own authority.
