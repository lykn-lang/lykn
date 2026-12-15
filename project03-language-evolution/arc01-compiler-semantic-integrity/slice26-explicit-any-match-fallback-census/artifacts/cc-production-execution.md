# S26 production iteration01 — CC execution

## Intake and authority readback

Read the complete issued iteration prompt, current slice plan and ledger,
source/Book `AGENTS.md`, census result and checkpoint report, and refreshed the
required source references at the exact assigned pins. The new production
authority supersedes the earlier census-only mutation boundary for the exact
source paths, 25 measured migrations and six named Book paths. CDC accepted
this intake before product edits. No product edits had been made at intake.

| Home | Branch | Intake pin | Initial status |
| --- | --- | --- | --- |
| Source | `codex/p03-a01-s26-native-fallback` | `5718221306e695cb4cc4d126e5c3e570d6d1f2a7` | clean |
| Book | `codex/p03-a01-s26-fallback-book` | `2c90f1a8df4e7d0c03d03c0ff33f1fd4841decd5` | clean |
| Planning | `planning` | `f1a6e094b8e3e5b7748fb12ab009ae63b0a8638f` | CDC-owned concurrent receipt present; preserved |

### Contract readback

The checker applies only to a retained native match whose whole target is a
symbol reference to the actual lexical binding of a simple explicit `:any`
formal. A capture of that formal qualifies; an alias does not. Defaults, rest
and destructured formals, raw/non-retained match spellings, other annotations,
members, calls, literals and shadowed bindings remain outside this boundary.

The required source fallback is an unguarded wildcard or unconstrained binding.
A guard makes either clause partial, including a literal `true` guard; an
unguarded binding also handles `null`. Missing fallback must yield exactly one
primary Error at the match span with message `non-exhaustive match: an explicit
`:any` subject requires an unguarded fallback` and suggestion `add an
unguarded wildcard `_` or binding clause`.

This is an open-input rule independent of S25 closed-family proof. Closed-proof
invalidation by mutation, opaque evaluation, guard effects or observed getter
behavior cannot clear the open requirement. The rule must not infer a closed
domain from the match arms or newly run legacy pattern deconstruction,
constructor validation or reachability across these nested `:any` sites;
unknown/imported constructor contexts with an explicit fallback must retain
their current acceptance. Existing validation and authentic unreachable
warnings remain on their existing paths. No emitter, runtime, macro or
representation change is in scope.

Source-grounded routing: `analysis::analyze` consumes the root-ordered visitor
observations and uses the legacy `form.check` path when a root has no proved
direct-root observation. `check_match_with_owner_lookup` currently infers a
match domain from row spellings, deconstructs every row and applies shared
reachability, so it is not the implementation for this open rule. The existing
visitor carries actual `ParamShape`/`TypedParam` information, lexical shadow
events and executable versus raw-default retention. The selected implementation
will add a minimal eligibility fact to those existing scopes and check source
patterns/guards separately, while preserving the current observation order and
single-publication behavior.

### Scope, evidence and held boundaries

The authorized migration population is 25 candidate sites in 20 baseline-valid
compiler inputs across five source callers, four source guides and four Book
caller pages. The exact occurrence IDs and intended caller decisions are in
`census-result.md`; all 25 must be migrated, with descriptive Error behavior
where the prompt specifies it. `data-types.lykn` remains compile-validated only
for the five migrations: its known `Some` runtime failure is separately tracked
as D-2612-SOME and will not be repaired here.

The six Book files are exactly Chapter 10 §§5/7 and the four measured caller
pages listed in the prompt. The complete §10 modules need real `consl` setup,
positive output and missing/guarded fallback evidence. Book `lisp` fences,
native CLI behavior, configured HTML/EPUB output and EPUB integrity are
separate checks; fences alone do not establish native runtime or diagnostics.

Other held boundaries include Boolean finite-domain proof, aliases/wider flow,
default/rest/destructured/raw parameters, all-unproved subjects, nested payload
or nominal/imported/ABI/prelude proof, public JS/browser/staged parity, the
conditional `else`/`skip` path, and any change to the emitter/runtime. Root owns
the isolated warm package fixtures and later in-app Book read; those artifacts
will not be touched. No push, integration, promotion, hosted CI or next-slice
work is authorized. No Python or alternate scripting language is permitted;
new research orchestration remains Lykn-only.

## Execution log

- Intake: prompt, plan, ledger, source/Book instructions and required evidence
  read; CDC accepted the source-cited readback. Source and Book were clean at
  their exact assigned pins. No product edits before acceptance.
- Further commands, tests, migrations, Book checks, commits and independent
  results will be appended with their actual paths, exits and denominators.

## Production execution, final candidate

The product work is locally committed on the two assigned task branches.
Source is clean at 425d4c2df79e53575da2cf8b1f9bf7b359b9fb95, parent
5718221306e695cb4cc4d126e5c3e570d6d1f2a7, with exactly 12 authorized paths.
Book is clean at 72fd7b4bc17d4e20dd3f64506e1175c0ae128fd7, parent
2c90f1a8df4e7d0c03d03c0ff33f1fd4841decd5, with exactly six authorized
paths. Both messages have adjacent required Co-authored-by trailers. No product
changes were pushed, integrated or promoted.

### Native behavior and migrations

CDC replayed the 20 original candidate inputs through the sealed live CLI.
They produced exactly 25 expected fallback diagnostics across those 20 inputs.
After migration, all 20 refreshed inputs compile with exit 0 across the same 25
sites. Actual extraction and compilation receipts are held under ignored
/private/tmp/lykn-s26-cdc/target/migration-gate/; no generated JSON was copied
into planning.

| Receipt | SHA-256 |
| --- | --- |
| Original 20 inputs / 25 diagnostics | e5f19b10800c9223b8d79c4a1bed2e591408aeb256d95adb743ca6573f702f63 |
| Failed pre-Book37 repair, 19/20 | 163a87ce55c0d49b4a943083211f0a15a7e750e652c5401edbb8f7fe3a32d422 |
| Corrected 20 migrated inputs, all compile 0 | d2e0295fb0cfdeaa6a753dfceb7e8b9e2551240bf7b346c4c169dcee66cae4e3 |
| Final extractor request | e7c998d0b7209889e5540eb1e37629c5812befbdd2f650072e9947a507359190 |
| Final extractor report | 7e195bda84ad4a0b3bea3846b4877d7b78996da3fd3663b14e5c0d77d72147b8 |

The executed migration helper was Lykn source
/private/tmp/lykn-s26-cdc/target/cdc-production-migrations.lykn,
SHA-256 777a51c872e689ea406dc079d2d4f3786aa392945cba2cdf17cf36e685fb4efe.
Its generated module was
d6c71573fb5e655dd6f93627e218febbbb0e27a660aeac2b8e52028a34958c91.
The extractor was the unchanged sealed binary with prefix 4e915041.
CDC preserved the 19/20 Book37 failure before correcting the fallback into a
sibling match arm. The final actual native compile is 20/20 exit 0.

With committed source bin/lykn (SHA-256
96302d7f2237a5bca0aab3ad9b71c03e0a8ca245d249c79676fec8915f6ccf95,
built by make check), the constructor-only direct-any control fails ordinary
check, compile and stripped compile with the same message and suggestion at
3:9. The guarded-only control fails check at 12:9. The named binding fallback
accepts null. The explicit macro witness reports the same required diagnostic
at expansion span 0:0. CDC and root separately replayed shadow, alias,
default/rest/destructured/raw, quote/bound-head, producer/eval, guard,
retained-region and unknown-constructor-with-fallback controls. The unknown-
constructor named-fallback control is analysis/acceptance evidence; its payload
remains unresolved when metadata is absent, in both baseline and candidate.

The focused Rust tests passed 4/4 for direct constructor-only rejection,
guarded catchall, lexical capture versus shadow/alias, and the open diagnostic
surviving closed-proof invalidation. The existing S25
canonical_retained_region_suite_has_only_proven_complete_occurrences passed
1/1. The full source gate includes all S23/S24/S25 compatibility and corpus
tests.

### Runtime and route evidence

The complete Chapter 10 §10.5 response module ran through committed bin/lykn
and the actual source project import map. It exited 0 and printed data=7,
other, other. The complete §10.7 named-binding example exited 0 and printed
null, 7. Guide05's complete area module exited 0 with
78.53981633974483, 12, 30. The snippets were copied into ignored source
target inputs for direct native invocation; no helper or mock was used. The
four edited source guides passed 145 real generated fence tests with four
documented skips. The six Book files passed 17 lisp fence tests with no skips.
These fence tests assert public compiler/string behavior; native execution
claims above are separate.

The new explicit-any negatives return the same error through check, compile
and compile --strip-assertions; assertions do not control this semantic rule.
The source project built the local @lykn/consl package and provided the real
import map for examples. The complete showcase.lykn run reaches the same
pre-existing Point is not a function error as baseline after Circle and Rect
output. data-types.lykn compiles all five migrated sites but still reaches the
separately tracked Some is not defined runtime failure. No Point or Option
runtime repair is claimed. Book §37 storage compiles with a sibling fallback;
it was not run against a fake KV service.

Root's separate warm package checks verified the positive build/dist/run and
the missing-fallback build/dist rejection with unchanged cached outputs and no
failed dist files. These were performed under root's isolated package target,
not this worktree. Public/browser/staged parity remains held.

### Full source gate

CC ran canonical make check. The first sandbox run passed build, Clippy,
format, syntax/lint and reached Rust tests; one real scoped-loopback test failed
when Deno received PermissionDenied creating a 127.0.0.1 listener, after 265
CLI-bin tests. The exact command was rerun unchanged with the authorized
loopback escalation and exited 0. It passed complete build, Clippy, format,
syntax/lint, Rust, corpus and documentation gates. Documentation reported 486
passed and 0 failed.

CDC independently ran the same canonical gate on committed source 425d4c2d.
Its raw log is
/private/tmp/lykn-p03-a01-s26-source/target/s26-cdc-make-check.log,
SHA-256 58b1459a10d035ae6bac2c300d5db5437ed440532b2178939af5b89c51ec0c4a.
CDC reports 1,334 lykn-lang tests, 116 CLI library tests, 266 CLI binary tests,
the integration groups, 105 Lykn files, 1,748 public/Lykn tests (89 steps),
and 486 documentation tests. All passed. The CC terminal output was not saved
as a raw file; the independent CDC log is the durable canonical receipt.

### Book gates and output

The six exact Book paths passed git diff --check, the final 17/17 lisp fence
gate, and Book make test-build; its 15 EPUB protocol integration tests passed.
The configured mdBook HTML and EPUB build completed with the approved existing
toolchain at
/private/tmp/lykn-arc08-book-baseline.snbNbOvZ/toolchain/bin. The EPUB archive
passed unzip -t. Final EPUB SHA-256 is
79a00b77de51edf061d1b5e10b65fb6e65fd78f5d31fa71be475330be47b3aa0.
The mdbook-mermaid binary warned it was built against mdBook 0.5.0 while the
installed renderer was mdBook 0.5.4.

The first Book build without that toolchain on PATH failed because mdbook-epub
was not found. A temporary optional-renderer preview attempt then failed
because the Font Awesome helper was unavailable. With the exact toolchain, the
initial configured build reached the existing Creative Commons badge fetch
and failed sandbox DNS. The unchanged build passed after authorized network
escalation. The same sequence was preserved for the final render after the
Book37 correction. The real server ran at http://127.0.0.1:5102/ for root's
in-app review and was stopped after root completed its reading duties. No
unrelated preview was stopped.

Final Book file identities are recorded in production-result.md. Root
read all six pages in-app on the first snapshot. After the storage arm repair,
root separately verified native compilation and actual Markdown, HTML and EPUB
arm structure. Copy-only changes were checked against final rendered text.
This is attributed root evidence, not CC's browser observation.

## Evidence inventory and limits

Durable planning files are cc-execution.md, this execution receipt,
production-result.md, cdc-production-verification.md, cdc-verification.md,
census-result.md and checkpoint-report.md; eight source controls under
artifacts/fixtures/; the S26 research patch under artifacts/receipts/; and the
nine Lykn helpers under artifacts/tooling/. Generated migration JSON, native
reports, JS, binaries, Book outputs and raw gate logs remain in ignored target
locations. No generated JSON or JS was copied into planning.

The proposed eight-row disposition and remaining cross-project facts are in
production-result.md. CDC owns final acceptance, ledger closure, retrospective
and any planning commit. Until that handoff, PE-01…08 remain formally open. No
push, integration, promotion, hosted CI or follow-on implementation occurred.

## Close packet preparation

Created the proposed production result and closing report after source 425d4c2d
and Book 72fd7b4b were clean. The result distinguishes CC commands, CDC's
independent reproductions, root's package and in-app evidence, failed attempts,
and held behavior. It records 25 diagnostic occurrences across 20 original
inputs, not 20 errors. Raw generated data remains under ignored target paths.
CDC retains final acceptance, ledger closure, retrospective and planning-commit
ownership. CC did not update the ledger or commit planning.
