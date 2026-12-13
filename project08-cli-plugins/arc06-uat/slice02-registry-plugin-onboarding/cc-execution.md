# S02 author execution record

This is the author-side execution record for Arc06 S02. It supplements, and does
not change, the canonical nine-open-row ledger. CDC retains independent public
registry acceptance and final disposition authority.

## Assignment and source lease

- Source: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`, branch `codex/cli-plugin-onboarding`.
- Baseline: `6bf3831deb9915df566fc5cdbc17f96b4f73d0fe`, tree `bb1d4bf5e25560ff39ee1fb054c6396c90f36b34`.
- Prompt: the complete 268-line S02 `cc-prompt.md`; S02 correction count started at 0/5. Prior S01 correction count 3/5 remains a distinct history.
- Initial readback was source-cited and accepted before edits. CDC owns canonical planning; this author may write only this file and `closing-report.md` in the S02 artifact directory.
- Sole source/index/build lease remained with this author through the final local gate. No remote action, publication, merge, rebase, push, Linux witness, or S03 implementation was performed.

## Implementation

The public `lykn plugin add jsr:...` route now keeps dependency selection separate
from activation. It validates exact pins and selected imports, reads and verifies
published metadata and descriptor members, computes generated runtime grants
from exact declared asset files, prepares the selected package graph, writes
prepared tool state, and activates the ordered consumer manifest last. Static
inspection does not execute provider code or build the consumer. Ordinary
`lykn add` stays library-only. The local provider route retains its existing
semantics; registry-only flags are rejected there.

The implementation reuses `onboarding.rs`'s ordered manifest editor and typed
pre/post-commit outcomes, and `package_store.rs`'s metadata, descriptor,
inventory, lock, and owned-path primitives. The registry flow pins inspection
integrity through preparation and keeps the preparation guard until activation.
No dependency was added.

Named product files in the first candidate:

- `crates/lykn-cli/src/main.rs`
- `crates/lykn-cli/src/plugins/onboarding.rs`
- `crates/lykn-cli/src/plugins/package.rs`
- `crates/lykn-cli/src/plugins/package_store.rs`
- `crates/lykn-cli/tests/plugins_add.rs`
- `docs/guides/15-lykn-cli.md`
- `examples/plugins/README.md`
- `examples/plugins/package-consumer/README.md`
- `examples/plugins/package-consumer/project.json`

The maintained consumer now begins with its exact root import and no active
command, then documents public add, verified offline second-command use, and
explicit local link/unlink permissions. Its checked-in tool lock is reference
state and is not represented as a cold-install witness.

## Failed and corrected attempts

1. First ordinary cargo access to the attached source target was denied while
   opening `.cargo-build-lock` (`Operation not permitted`). The same authorized
   native commands succeeded with normal `require_escalated` substrate access.
   This was a workspace access limitation, not a product permission behavior.
2. An early native integration test tried ordinary `lykn add` for the fictional
   `jsr:@scope/library@1.2.3`; ordinary library add correctly attempted public
   resolution and the package was absent. The attempt was nonqualifying and the
   invalid test was removed. Retained fixture path:
   `/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/lykn plugin add 雪 3Fvw6U`.
   No equivalent network test was rerun. Actual public ordinary-add evidence is
   recorded separately below.
3. The first unchanged `make check` at `0f9360eff4408c136e6f01d872c920588def27cc`
   stopped at Clippy. It found `too_many_arguments` for `add_registry` (9/7)
   and `print_registry_plan` (8/7), plus `obfuscated_if_else` in prepared
   integrity selection. Raw complete output:
   `/private/tmp/s02-make-check-0f9360ef.log`. This candidate is retained as a
   real failed gate, not counted green. The follow-up groups add inputs and plan
   fields into private typed structs and uses an explicit `if` expression; the
   follow-up itself added no suppression. CDC's later immutable review found
   three `#[allow(clippy::too_many_arguments)]` attributes in the initial
   implementation at `package.rs` lines 163, 191 and 675. Those are new versus
   baseline `6bf3831`, so the overall implementation did introduce suppressions
   despite the failed candidate's visible Clippy diagnostics. This is a review
   finding, not resolved by the later green gate; product disposition is held
   for CDC's numbered correction.
4. A prior package compilation attempt found `commit_manifest_at_typed` marked
   `#[cfg(test)]` even though production activation calls it. The test-only
   gate was removed from that shared typed writer. The initial failing
   `plugins_add` compilation was followed by green focused suites and final
   Clippy/full-gate coverage.

## Focused checks and candidates

Before the first candidate commit:

- `cargo test -p lykn-cli --bin lykn plugins::package::tests::` — 13 passed,
  0 failed.
- `cargo test -p lykn-cli --test plugins_add` — after the corrected production
  writer cfg, 11 passed, 0 failed.
- `cargo test -p lykn-cli --test plugins_package` — 1 passed, 0 failed.
- `cargo fmt --all -- --check` — passed.
- `cargo check -p lykn-cli` — passed.
- Pre-candidate `cargo package -p lykn-cli --list --allow-dirty` listed the
  expected implementation/test paths; this dirty-tree observation is not the
  package payload result used for the final candidate.

Candidate `0f9360eff4408c136e6f01d872c920588def27cc`, tree
`ce8c280ba662bcb07a3c475ab5c3f14d5aaad295`, included the nine named product
files above. `git show -s --format=%B HEAD` was inspected; both co-author trailers
were adjacent in a single final paragraph. Its unchanged `make check` failed at
Clippy as described. That failure is preserved in the raw log above.

After the Clippy correction, direct focused checks passed:

- `cargo clippy -p lykn-cli --all-targets -- -D warnings` — passed.
- `cargo test -p lykn-cli --bin lykn plugins::package::tests::` — 13 passed,
  0 failed.
- `cargo test -p lykn-cli --test plugins_add` — 11 passed, 0 failed.

Final local candidate is `db9c5f45acc8ad74b7a5628a365f4cee6d3f0878`, tree
`9a4ca256352050f8e0fc1e4183746dab11c9e1ab`. The two-file follow-up commit is
limited to `onboarding.rs` and `package.rs`; the raw commit body was inspected
and has adjacent co-author trailers. The source worktree was clean immediately
after each candidate commit.

Post-commit `cargo package -p lykn-cli --list` succeeded at the clean final
candidate. Its 101 listed paths include `src/plugins/onboarding.rs`,
`src/plugins/package.rs`, `src/plugins/package_store.rs`, and
`tests/plugins_add.rs`; full output is
`/private/tmp/s02-package-list-db9c5f45.log`.

The unchanged full gate was then run at the exact final candidate:

```text
set -o pipefail; make check 2>&1 | tee /private/tmp/s02-make-check-db9c5f45.log
candidate: db9c5f45acc8ad74b7a5628a365f4cee6d3f0878
```

The command reached the repository's terminal `✓ All checks passed (build +
lint + test)` line. It included release build, Clippy, format, Lykn syntax and
source lint, full Rust tests, the Lykn/JS corpus, and documentation tests (482
passed, 0 failed). The earlier non-green candidate remains separately
identified. The complete final output is retained at the log path above.

## Public and retained-state observations

All public consumers below were outside the source checkout under
`/private/tmp/lykn-s02-public.sxOfyn`.

- A fresh `s02-cold` consumer was checked before its first plugin add: consumer
  `target/lykn` absent, `lykn.plugins.lock.json` absent, and its selected outer
  `cold-deno` directory empty. The failed ordinary DNS attempt happened in the
  distinct `s02-consumer`; it is not cold-success evidence. After that failure,
  target/tool-lock/owned graph state and empty cold directory were checked
  absent before the authorized successful first add in `s02-cold`. The
  successful substrate escalation is not a product permission-policy
  exception.
- Successful public command:
  `lykn plugin add jsr:@lykn/plugin-fixture@0.1.0 --as fixture-tool`.
  The result used actual public metadata and descriptor, selected-file grant,
  and verified tool state. The metadata file was 1894 bytes with SHA-256
  `f6e60b4ca95c770a510db716c27d4ef325313a7cff894a46c6490ca8a20da0ea`; the
  descriptor was 181 bytes with SHA-256
  `8e6f2929cc80238bdac7736199c1024da70d0d5e0d6163cfbeedf9659c52ac61`; the
  declared asset SHA-256 was
  `8238cec92f325b94d3303f87998b85c1c7c3e6d4216e5db7a6ffb1e36a862bab`.
- Public invocation `lykn fixture-tool Ada` printed `Hello, Ada!`; `inspect`
  returned actual consumer CWD, Lykn executable, command/context JSON, and
  native arguments; `exit17` returned numeric status 17. The consumer build
  output remained absent after add/invocation.
- Repeating the identical public add preserved exact `project.json` and tool
  lock bytes. An offline second command on the already prepared same consumer
  succeeded; it is warm same-consumer evidence, not a second cold install.
- Online repeat recovery after moving only the selected prepared package
  generation aside restored the same integrity generation; manifest/lock
  bytes were compared to their prior bytes and invocation succeeded. The
  generation backup was removed after recovery.
- Offline refusal controls were distinct: missing selected generation with
  lock retained; missing selected lock with no replacement lock creation; and
  missing selected Deno graph while lock and package generation remained.
  Each refused without manifest/lock activation; exact original lock/generation
  state was manually restored after the negative observation. These are
  refusal controls, not product-driven recovery evidence.
- Public local override linked the paired source provider with explicit scoped
  asset permission, invoked it, unlinked it, and invoked the pinned public
  provider again. `project.json` and tool-lock bytes matched before/after.
- In a separate new consumer, actual ordinary `lykn add
  jsr:@lykn/plugin-fixture@0.1.0` added the base and slash-prefix library
  imports. `lykn plugin list` remained empty; no plugin tool-lock or plugin
  cache was created. This public/network observation is separate from native
  tests and from package command installation.

The complete command transcripts and path/hash details were conveyed to CDC
during execution. CDC's independent public witness remains a separate open
acceptance item; this record does not promote author evidence to independent
acceptance.

## Nine-row author disposition proposal

All canonical ledger rows remain open until CDC reconciles evidence and performs
its independent work. Proposed author evidence coverage at the final local
candidate:

| Row | Author evidence and current limit |
|---|---|
| A06-S02-01 | Actual fresh public add/invoke and real package/assets recorded above; CDC public witness still pending. |
| A06-S02-02 | Native selector/conflict tests and distinct public ordinary library-add/no-command control; independent review pending. |
| A06-S02-03 | Native snapshot/concurrency and actual manifest pre-rename/post-rename outcomes; no cross-file atomicity claim. |
| A06-S02-04 | Public idempotence, warm offline second command, missing lock/generation/graph refusals, and online repeat recovery; corrupt-cache and final CDC review remain separate checks. |
| A06-S02-05 | Native generated provider marker/inspection tests plus public ordinary library-add separation; no static provider execution. |
| A06-S02-06 | Native undeclared read/env/write/net denial and bounded success, asset/invocation controls, broken consumer-build independence, native tail/context/status; CDC checks remain. |
| A06-S02-07 | Public local override/invoke/unlink/restore of exact pinned provider with manifest/lock byte comparison. |
| A06-S02-08 | Guide and maintained example update, final Mac `make check` green at db9c5f45; Linux/final-source external witness remains unavailable and unclaimed. |
| A06-S02-09 | Not done by CC: CDC's independent public witness, source review, row disposition, and canonical close are outstanding. |

## Correction01 execution at candidate 4112f7cc

The first S02 correction was accepted and executed as pass1/5. It addressed the
five scoped items in `cc-prompt-iteration01.md`; this section supplements the
earlier 0f9360ef/db9c5f45 history and supersedes its former final-candidate
status. The original prompt, readback, and earlier gate receipts remain intact.

The correction removes all three new `#[allow(clippy::too_many_arguments)]`
attributes identified by CDC. `RegistryAddRequest` now flows through typed
registry-add seams. `prepare_selected_impl` and registry add share
`prepare_package_state` and its typed intent/result. Registry add holds the
owned consumer transaction through verified generation preparation, typed
lock replacement, and final manifest activation. A lock error before rename
leaves the old lock and manifest selected. A parent sync error after rename is
reported as committed and stops before manifest activation; a command that was
already active stays active when an identical registration is repeated.

Registry add preserves the prior same-pin export union online and offline.
Offline add requires a matching selected lock, the chosen entrypoint and all
currently advertised exports recorded for that package; missing known export
coverage refuses both dry-run and mutation. A null `denoLock` remains a valid
dependency-free graph state, as confirmed by the preserved clarification
`cc-prompt-iteration01-clarification01.md`: the focused empty graph compiled,
frozen cached-only Deno graph preparation exited 0 without creating a lock,
and offline add preview/registration succeeded. Static admission does not
predict or require Deno dependency-cache availability. The expected graph
refusal with the owned Deno cache absent is recorded below.

Generated declared-asset file grants are now stored relative to the canonical
consumer root. The public A-to-B witness used the actual plugin fixture in
`/private/tmp/lykn-s02-c01-copy/consumer-a` and the copied consumer
`/private/tmp/lykn-s02-c01-copy/B space 雪`. B received only the ordinary
project manifest, plugin lock, and source package copied from A; its target
directory was absent before preparation. Public prepare/invocation succeeded
from B and printed `Hello, Ada!`. The generated exact-file grant begins
`target/lykn/plugins/packages/.../files/templates/greeting.txt`; A and B's
asset bytes had SHA-256
`8238cec92f325b94d3303f87998b85c1c7c3e6d4216e5db7a6ffb1e36a862bab`.
After preparation, B's `project.json` and `lykn.plugins.lock.json` compared
byte-for-byte with A (manifest SHA-256
`d04b43ffd5ac2a27f46060d57a6916aa2388c6e1b5604beb3477ad8f59000367`, lock
SHA-256 `c6b497989fb3412fe29eaf05a62a72058d9ebc7ca24d18a7936f5376f8b8ec96`).
This is copied-consumer portability evidence, not a cold install claim.

Retained nonqualifying attempts and final graph-cache control:

- A focused native test initially rejected `denoLock: null`; the test failed.
  This was corrected after validating the dependency-free graph directly and
  applying the preserved CDC clarification. Final focused tests prove null
  remains admitted and the offline empty-graph preview succeeds.
- The first post-correction public cache-missing probe selected `./check`, but
  the actual public fixture descriptor advertises only `./cli`; it failed
  before graph preparation with exit 2. It is not graph-cache evidence.
- With B's own `target/lykn/plugins/deno-cache` moved to
  `deno-cache-held-correction01`, public add of the existing selected `./cli`
  export as `fixture-check`, with `--dependency @lykn/plugin-fixture
  --offline`, reached Deno graph preparation and exited 2 because
  `https://jsr.io/@std/path/meta.json` was absent under `--cached-only`.
  The owned cache directory was restored immediately. Both B's manifest and
  plugin lock still byte-compared to A; no activation occurred. This shows
  missing Deno dependency material is separate from valid empty graph state,
  package generation presence, and export coverage.
- An un-escalated repeat of the focused Cargo test was denied opening
  `target/debug/.cargo-build-lock` (`Operation not permitted`). The authorized
  normal Cargo rerun below succeeded; this is substrate access, not a product
  failure.

Candidate `4112f7cca3565a0dbb8f386c49a9d5e30c7f2dbd`, tree
`8fa2319660dc2717663994fcb0a9cb9541453990`, contains the five named product,
test and guidance files. It was committed with `git commit --only --file`.
The actual `git show -s --format=%B HEAD` body was inspected; the Codex and
Billo AI co-author trailers are adjacent in one final paragraph. The source
worktree was clean at the commit. The post-commit package inventory succeeded
with 101 paths and includes `src/plugins/package.rs`,
`src/plugins/package_store.rs`, and `tests/plugins_add.rs`; complete output is
`/private/tmp/s02-package-list-4112f7cc.log`.

Focused receipts on the final source payload:

- `cargo test -p lykn-cli --bin lykn plugins::package::tests::` — 14 passed,
  0 failed; full output `/private/tmp/s02-c01-package-tests.log`.
- `cargo test -p lykn-cli --test plugins_add` — 11 passed, 0 failed; full
  output `/private/tmp/s02-c01-plugins-add.log`.
- `cargo test -p lykn-cli --test plugins_package` — 1 passed, 0 failed; full
  output `/private/tmp/s02-c01-plugins-package.log`.
- `cargo clippy -p lykn-cli --all-targets -- -D warnings` — passed; the three
  added suppressions are absent from `package.rs`.
- `cargo package -p lykn-cli --list` — passed after commit as above.
- `git diff --check` — passed before commit.

The prompt-required fresh full-gate Deno cache was prepared with
`DENO_DIR=/private/tmp/s02-c01-full-deno deno cache --check=all
--frozen-lockfile --config project.json jsr:@std/assert`; it checked
`@std/assert 1.0.19` and `@std/internal 1.0.12` from the selected lock.
Then the unchanged full gate ran at exact candidate `4112f7cc`:

```text
set -o pipefail; DENO_DIR=/private/tmp/s02-c01-full-deno make check 2>&1 | tee /private/tmp/s02-make-check-4112f7cc.log
```

It completed with `✓ All checks passed (build + lint + test)`. The gate includes
release build, Clippy, format, Lykn syntax and source lint, full Rust tests, the
Lykn/JavaScript corpus, and documentation tests (482 passed, 0 failed). Its
complete transcript is `/private/tmp/s02-make-check-4112f7cc.log`. The earlier
0f9360ef red gate and db9c5f45 prior green gate remain historical evidence,
not substitutes for this correction candidate's successful run.

CDC review and canonical disposition remain outstanding. The nine S02 ledger
rows are still open; this is author evidence, not acceptance. No Linux witness,
remote action, publication, merge, rebase, or push is claimed.

## Correction02 execution at candidate 287ad069

Correction02 was accepted and executed as S02 pass2/5. This is a test-oracle
repair only. The named-file commit changes one file,
`crates/lykn-cli/src/plugins/package.rs`; its complete delta is inside the
existing `#[cfg(test)]` module. No production behavior, default permission,
helper, dependency, public hook, documentation or product source changed.

The original multi-export/offline test no longer carries the non-discriminating
mark-only branch or marker-absent assertion; its CLI export is a plain
`first export` program, and its two-export, empty-graph, offline-preservation,
missing-selected-export, relative asset and invocation coverage remains. A
separate `registry_add_and_prepare_do_not_execute_before_same_no_tail_invocation`
fixture is compiled by `compile_source` and admitted through the actual
`FixtureRegistry`, `add_registry_with`, and shared `prepare_selected_with` code.
Its selected `./cli` module always writes `provider-evaluated` with exact text
`executed` at top level, then prints `no-tail provider sentinel`. Only this
fixture's registration supplies the explicit `--allow-write=<exact marker
file>` runtime argument. This is test-owned bounded permission provenance,
not the generated default grant. The separate
`generated_package_runtime_denies_ungranted_resources_and_accepts_scoped_grants`
policy test was not changed.

The new test asserts, in order: dry-run succeeds with unchanged project bytes,
no marker, no target/cache, and no tool lock; actual add prepares and activates
with the marker still absent and selected `./cli` recorded; normal prepare
keeps marker absent and project/lock bytes unchanged; frozen offline prepare
does the same; finally `invoke_package_command` launches that same provider
with an empty native argument tail, exits successfully, writes exact marker
contents, and prints the sentinel. The positive control is the same no-tail
execution path that the static phases forbid. Focused test passed 1/1.

Failed/corrected implementation attempt: the first compile of the new test
failed before execution because `RegistryAddRequest.explicit_runtime_args`
expects `&[String]` but the fixture initially supplied `&[OsString; 1]`
(E0308 at package.rs lines 2748 and 2768). The fixture argument was corrected
to `String`; no test result was claimed from the failed compile. The same exact
filtered test then passed.

Focused receipts at this unchanged-production candidate:

- `cargo test -p lykn-cli --bin lykn plugins::package::tests::registry_add_and_prepare_do_not_execute_before_same_no_tail_invocation -- --exact` — 1 passed, 0 failed.
- `cargo test -p lykn-cli --bin lykn plugins::package::tests::` — 15 passed, 0 failed; `/private/tmp/s02-c02-package-tests.log`.
- `cargo test -p lykn-cli --test plugins_add` — 11 passed, 0 failed; `/private/tmp/s02-c02-plugins-add.log`.
- `cargo test -p lykn-cli --test plugins_package` — 1 passed, 0 failed; `/private/tmp/s02-c02-plugins-package.log`.
- `cargo clippy -p lykn-cli --all-targets -- -D warnings` — passed.
- `cargo fmt --all -- --check` and `git diff --check` — passed before commit.

Candidate `287ad0699e953654ee1a058492b90a66269294b2`, tree
`39b0849a3827ef59af938fc7af77a75c78d83268`, was created with named-file
`git commit --only`. `git show -s --format=%B HEAD` was inspected; the Codex and
Billo AI trailers are adjacent in one final paragraph. The source worktree was
clean. Post-commit `cargo package -p lykn-cli --list` passed with 101 paths;
complete output is `/private/tmp/s02-package-list-287ad069.log`.

The unchanged full gate reused the already prepared author-owned
`/private/tmp/s02-c01-full-deno` DENO_DIR from candidate4112. This was a warm
owned gate cache, not a new public consumer or a new cold-cache claim. Exact
command:

```text
set -o pipefail; DENO_DIR=/private/tmp/s02-c01-full-deno make check 2>&1 | tee /private/tmp/s02-make-check-287ad069.log
```

It exited0 with `✓ All checks passed (build + lint + test)`, including release
build, Clippy, formatting, Lykn syntax/source lint, Rust populations CLI
library104, CLI binary250 and language1222, the Lykn/JavaScript corpus, and
documentation tests482/482. Full output is
`/private/tmp/s02-make-check-287ad069.log`. Correction01's independent public
and full-gate receipts are reused only for reviewed unchanged production
behavior; no public installs were repeated for this test-only correction.

### Dated record clarification — 2026-12-12

The correction01 paragraph above said offline add requires “all currently
advertised exports recorded”. That wording is too strong. The exact static
coverage rule is: the selected export must be present in the chosen package's
lock record, and every export already in that record must remain advertised by
the descriptor. It does not require every descriptor export to be in the lock.
The two-export fixture exercises preserving a previously prepared export when
the descriptor still advertises it.

The null-graph chronology is also clarified without erasing the earlier
attestation: the first correction01 attempt added a non-null `denoLock`
requirement, the focused dependency-free empty-graph test failed, and the
non-null check was then removed; the corrected test passed with `denoLock: null`
and offline preview. An earlier in-progress attestation that described the
removal as preceding the failed test was inaccurate and remains historical.

The original mark-only negative assertion and CDC's same-no-tail counterexample
remain historical. The new fixture supersedes that weak proof; it does not
retroactively turn the old assertion into qualifying evidence. All nine S02
canonical ledger rows remain open for CDC review and disposition. No Linux
witness, external action, publication, merge, rebase or push is claimed.
