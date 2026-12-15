# S26 production result — CC proposal

CDC accepted this proposal after independent verification. The authoritative
final disposition is in the [local closing report](../closing-report.md).
The candidate table below retains CC's handoff context.

**Proposed outcome:** the scoped direct plain-any fallback implementation and
the 25 measured migrations are ready for CDC's independent local closure. This
is a candidate result, not an Operator release decision. CDC owns final ledger,
retrospective and planning commit. PE-01…08 remain open until that record is
accepted.

## Candidate identities

| Home | Branch | Commit | Parent | Scoped status |
| --- | --- | --- | --- | --- |
| Source | codex/p03-a01-s26-native-fallback | 425d4c2df79e53575da2cf8b1f9bf7b359b9fb95 | 5718221306e695cb4cc4d126e5c3e570d6d1f2a7 | clean, exactly 12 authorized paths |
| Book | codex/p03-a01-s26-fallback-book | 72fd7b4bc17d4e20dd3f64506e1175c0ae128fd7 | 2c90f1a8df4e7d0c03d03c0ff33f1fd4841decd5 | clean, exactly six authorized paths |

Both commits use adjacent required trailers. No product changes were pushed,
integrated or promoted.

## Proposed PE-01…08 dispositions

| PE | Candidate disposition | Result |
| --- | --- | --- |
| PE-01 — direct formal identity | Met for authorized selector | Existing native visitor tracks simple explicit-any formals and lexical shadows. Direct reference and capture qualify. Aliases, other annotations, default/rest/destructured/raw formals and unproved subjects stay outside. Focused tests and real CLI controls cover these distinctions. |
| PE-02 — fallback and diagnostic | Met | Unguarded wildcard or unconstrained binding satisfies the source rule. Guarded-only, including literal true, fails. Binding fallback accepts null. Exact error and suggestion are at the match span. Constructor names do not satisfy the catchall check. Unknown constructor plus fallback stays accepted without new legacy deconstruction/reachability. |
| PE-03 — retained native routes | Met | Existing S25 retained-region test passed 1/1; actual macro and prior retained-region controls remain covered. |
| PE-04 — closed proof and prior behavior | Met, pending CDC's final disposition | Root/CDC replayed S23/S24/S25 behavior, accepted outputs, closed-proof invalidation and byte parity. Existing runtime failures remain explicit. |
| PE-05 — 25 migrations | Met | CDC's native replay reports 25 diagnostics across 20 original inputs and compile exit 0 for all 20 refreshed migrated inputs. Scope is nine source sites and 16 documentation sites across 13 files. The initial Book37 arm-placement failure is preserved; the corrected native result is 20/20. |
| PE-06 — native CLI/build routes | Met within assigned scope | Check, ordinary compile and stripped compile reject the same missing fallback. Root's isolated warm build/dist/run positive and negative routes passed. Public JS/browser/staged parity is not claimed. |
| PE-07 — Book and teaching | Met for candidate review | Six Book sections passed 17/17 generated fence tests. Complete Chapter 10 modules and Guide05 area ran with real consl. Root read six pages in-app on the first rendered snapshot. After the storage arm correction, actual native compilation and fresh HTML and EPUB structure were verified separately. Fifteen protocol tests and EPUB integrity pass. No KV service was faked. |
| PE-08 — source gates and local close | CC and CDC source gates pass; final planning close pending | CC canonical make check passed on unchanged escalated retry. CDC independently passed on commit 425d4c2d; raw log and hash are in the execution receipt. Both product worktrees are clean and locally committed. CDC owns final acceptance, ledger update and retrospective. |

## Actual candidate gate facts

The frozen original route had 20 compiler inputs and 25 candidate sites. All
25 original sites produced their expected diagnostics. All 20 migrated
compiler inputs compiled with exit 0. The final native migration receipt is
/private/tmp/lykn-s26-cdc/target/migration-gate/migrated-results.json,
SHA-256 d2e0295fb0cfdeaa6a753dfceb7e8b9e2551240bf7b346c4c169dcee66cae4e3.
The original report is
/private/tmp/lykn-s26-cdc/target/migration-gate/original-results.json,
SHA-256 e5f19b10800c9223b8d79c4a1bed2e591408aeb256d95adb743ca6573f702f63.
A pre-repair attempt at the Book37 input failed at 19/20. That report remains
available at
/private/tmp/lykn-s26-cdc/target/migration-gate/migrated-results-before-book37-fix.json,
SHA-256 163a87ce55c0d49b4a943083211f0a15a7e750e652c5401edbb8f7fe3a32d422.

The focused explicit-any Rust selection passed 4/4, and
canonical_retained_region_suite_has_only_proven_complete_occurrences passed
1/1. Source guide fences passed 145/145 with four documented skips. Book fences
passed 17/17 with no skips. Real native runs printed:

- Chapter 10 §10.5 response label: data=7, other, other.
- Chapter 10 §10.7 binding fallback: null, 7.
- Guide05 area: 78.53981633974483, 12, 30.

Ordinary check, compile and stripped compile of the constructor-only missing
fallback input all exited 1 with the same diagnostic and suggestion at 3:9.
The guarded-only input failed check at 12:9. These are compiler outcomes, not
runtime simulations.

Canonical source make check passed both in CC's unchanged escalated retry and
CDC's independent run. The first CC sandbox attempt failed only when its real
scoped-loopback test tried to bind 127.0.0.1. CDC's final canonical log is
/private/tmp/lykn-p03-a01-s26-source/target/s26-cdc-make-check.log, SHA-256
58b1459a10d035ae6bac2c300d5db5437ed440532b2178939af5b89c51ec0c4a. CDC
reports 1,334 lykn-lang, 116 CLI library and 266 CLI binary tests,
integration groups, 105 Lykn files, 1,748 public/Lykn tests across 89 steps,
and 486 documentation tests, all passing.

The canonical release CLI is
/private/tmp/lykn-p03-a01-s26-source/bin/lykn, SHA-256
96302d7f2237a5bca0aab3ad9b71c03e0a8ca245d249c79676fec8915f6ccf95.
The separate early candidate binary and all prior attempts remain in the
execution chronology and are not substituted for this final commit.

## Final Book snapshot

| File | SHA-256 |
| --- | --- |
| src/part2/chapter10/5-structural.md | 8cac67ddc2ceb3d05b560c4cfee897138b3e86f5bc7f2a1cbeee6d7788bd8db8 |
| src/part2/chapter10/7-exhaustiveness.md | b9f00c37cca9d41e558c76a6719afb069dd4772a71dad3b45c441c070141b31c |
| src/part1/chapter2/3-the-surface.md | 1f3febebad00f7b5058cea05555a170988a112bf7b712d42b6c8bdbfc0aff415 |
| src/part4/chapter20/6-functional-alternative.md | 6297e64d4039232ce9d4717a1e844aba614827b95a5f08c1aef1c74ee2e5e847 |
| src/part8/chapter36/4-renderer.md | a715ba5be30c837188054ebc6b562c7cd9bdb0407f40cbdf76188282f89ed8b0 |
| src/part8/chapter37/3-storage.md | cc9098882cb156b32f2a8fb2115e679012af3fe746d593400c5d024c1ce563de |

Configured mdBook HTML and EPUB rendering succeeded with the existing toolchain.
The EPUB passed ZIP integrity and has SHA-256
79a00b77de51edf061d1b5e10b65fb6e65fd78f5d31fa71be475330be47b3aa0.
The mdbook-mermaid 0.5.0 versus mdBook 0.5.4 warning remains disclosed. Root
read six pages in-app on the first rendered snapshot. That observation covers
layout and navigation. After the storage arm correction, root separately
checked native compilation and distinct arm lines in final HTML and EPUB.
Final copy-only changes were verified against source and rendered text.
The task-owned preview at http://127.0.0.1:5102/ was then stopped.

## Runtime facts and held boundaries

The complete showcase.lykn reaches Circle/Rect output and then the same
pre-existing Point is not a function failure as baseline. data-types.lykn
compiles its five migrations but fails at the first Some use with the
separately tracked Some is not defined runtime limitation. The Some issue
belongs to [D-2612-SOME](../../../../backlog/discoveries.md#d-2612-some--adt-example-calls-an-unbound-some-constructor)
and Project11 ownership. No Option runtime repair was made. The value-position
throw workaround is recorded under [D-2609-JSCF](../../../../backlog/discoveries.md#d-2609-jscf--composed-controlconstructor-forms-compile-successfully-to-invalid-js).
This slice made no emitter change. Book storage was compile-
validated, not run against a fake KV service.

Aliases, other annotations, default/rest/destructured/raw formals, all-unproved
matches, Boolean domain proof, nominal/payload/imported/ABI/prelude/public-JS/
browser/staged parity, and the conditional else/skip path remain outside the
accepted selector. No scope extension, push, merge, release or hosted CI is
proposed.
