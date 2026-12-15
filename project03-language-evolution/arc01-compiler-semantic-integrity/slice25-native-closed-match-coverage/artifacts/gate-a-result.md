# Gate A result — CC proposal

**Prompt:** the issued S25 `cc-prompt.md` on planning HEAD `596f1685` (prompt
content was read from disk). **Status:** CC proposes Gate A for independent
CDC review; Gate A is not accepted here, Gate B is held, and this is not slice
closure.

## Candidate and scope

Source branch `codex/p03-a01-s25-native-coverage`, worktree
`/private/tmp/lykn-p03-a01-s25-source`, is clean at
`ad8281de716d80f6c6b4ddfce88092e3db11d773`, based on exact pinned e4
`e4d431b7612c785ee624df5e69434d41926de7db`. The commit has exactly these paths
and contiguous required trailers (`Codex`, then `Billo AI`):

- `crates/lykn-lang/src/analysis/mod.rs`
- `crates/lykn-lang/src/analysis/match_subject.rs`
- `crates/lykn-cli/src/doctest.rs`

No Book change was made; its assigned worktree remains read-only at
`6461a26dfd4dca82125de40a8637c9a8397e626d`. No diagnostic switch is live.
The private proof/traversal and observation seam remain test-only; production
analysis only reuses declaration collection. The visitor preserves source
producer/owner identity and queries coverage against the complete owner family
through the existing Maranget machinery. Observation safety does not award
coverage. Unproved producer/effect/guard/read/representation cases remain
unproved. `doctest.rs` factors the generator's real section accumulation and
adds a test-only extraction observation seam.

The source commit is proposed for Gate A review only. It was not integrated,
rebased, pushed, or published.

## Verification

Final local commands and outcomes:

- `cargo test -p lykn-lang analysis::match_subject --locked --offline` —
  17 passed.
- `cargo test -p lykn-lang analysis:: --locked --offline` — final correctly
  configured run passed 173/173. The first run without prompt Deno on `PATH`
  failed 2 real-macro tests (171 passed); an escalated retry still lacked
  Deno. The successful retry used real Deno 2.9.6 at
  `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` on `PATH`,
  `DENO_DIR=/private/tmp/lykn-p03-a01-s25-source/target/s25-cache/deno`, and
  `XDG_CACHE_HOME=/private/tmp/lykn-p03-a01-s25-source/target/s25-cache/xdg`.
  No test was skipped or substituted.
- `cargo test -p lykn-cli doctest::tests --locked --offline` — 59 passed.
- `cargo fmt --check` — exit 0.
- `cargo clippy -p lykn-lang -p lykn-cli --all-targets --locked --offline --
  -D warnings` — exit 0.
- Canonical `make check` was not run in Gate A; it remains a later gate.

The private recursive visitor has exactly five local
`#[allow(clippy::too_many_arguments)]` annotations. These are style-only, do
not suppress correctness/safety checks, and are disclosed in the execution
receipt. No broader lint suppression was introduced.

## Native region and boundary evidence

The canonical complete retained-region suite contains 17 unique proven
`Shape`/`Filled` occurrences. Source SHA256 is
`58dea16d3e69177aac7678c68266a7d4702a116877c917e06c23ab893da8e3fa`; complete
generated JS SHA256 is
`9191ece66e650099257d3ccfff92b7b791d501b7179ab368ee39ab8b66e020aa`. The
actual Deno output is `85`, exit 0. The source and full JS were independently
read by CDC; CDC also ran checked and assertion-stripped forms successfully.
The fixed native test selector is
`analysis::match_subject::tests::canonical_retained_region_suite_has_only_proven_complete_occurrences`.
The paired partial source SHA256 is
`f5b2d4faef11d6634b77b11ac5c0e7b9f1087bcf440e28d4b953268da9e0d4d4`. CDC
independently reports sealed check/compile/strip compile exit 0, runtime `85`
in both modes, and 17 unique observer facts, each missing `Empty`, verified
by its real Lykn metadata assertion. This paired partial result is CDC-owned
evidence, not a CC reproduction.

Other actual sealed-baseline controls include direct partial (`7`), literal
true-guard partial (`7`), and the nested match in an opaque guard (`true`).
The outer opaque-guard occurrence remains unproved while the nested occurrence
is independently proven and incomplete. The real macro partial remains a
legacy top-level diagnostic control. The root statement-class field is
retained for static native traversal, but its pre-existing emitted statement
block is malformed in a field-value position; CDC reproduced its Deno syntax
error. Working value-context `class` and `class-expr` field controls execute
successfully. No emitter repair is claimed. A typed raw parameter-default
`match` is a separate unretained writer boundary and is not counted as a
surface redispatch occurrence.

## Frozen census and tool provenance

The accepted raw census snapshot is `target/s25-census-run3`, not a rerun of
the final helper. The final corrected helper is preserved at
[`tooling/s25-census.lykn`](tooling/s25-census.lykn), SHA256
`2e6cb0dd97ac8e11bbcfe6bae08dc76645dcff12a9a361d97374adfa0097aa2d`. It
corrects the observed run4 hash-path argument error and separates source-root
effective imports, document context directories, strict `.lykn` versus lax
`.lyk` classification, and final documentation CLI result partitions. This
final helper was **not executed**; no result is attributed to it.

Its executable Lykn CLI invocation shape is retained here for CDC. The following
is a reproduction recipe only, **not an executed run**; the output path is the
never-started run5 directory. Permissions are scoped to declared roots and
pinned tools; there is no `--allow-all` or added permission in any claimed
check.

```sh
/private/tmp/lykn-p03-a01-s25-source/target/s25-baseline/lykn run \
  --allow-read=/private/tmp/lykn-p03-a01-s25-source,/private/tmp/lykn-p03-a01-s25-book,/private/tmp/lykn-p03-a01-s25-source/target/s25-cache \
  --allow-write=/private/tmp/lykn-p03-a01-s25-source/target/s25-census-run5 \
  --allow-run=/usr/bin/git,/opt/homebrew/bin/shasum,/private/tmp/lykn-p03-a01-s25-source/target/s25-baseline/lykn,/private/tmp/lykn-p03-a01-s25-source/target/debug/deps/lykn_lang-acd79b76ebf8b533,/private/tmp/lykn-p03-a01-s25-source/target/debug/deps/lykn-0ce8fb108640f0c2,/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno \
  /Users/oubiwann/lab/lykn/lang/.worktrees/planning/project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/artifacts/tooling/s25-census.lykn \
  /private/tmp/lykn-p03-a01-s25-source \
  /private/tmp/lykn-p03-a01-s25-book \
  /private/tmp/lykn-p03-a01-s25-source/target/s25-baseline/lykn \
  /private/tmp/lykn-p03-a01-s25-source/target/debug/deps/lykn_lang-acd79b76ebf8b533 \
  /private/tmp/lykn-p03-a01-s25-source/target/debug/deps/lykn-0ce8fb108640f0c2 \
  /private/tmp/lykn-p03-a01-s25-source/target/s25-census-run5 \
  /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno \
  /Users/oubiwann/.cargo/bin \
  /private/tmp/lykn-p03-a01-s25-source/target/s25-cache/deno \
  /private/tmp/lykn-p03-a01-s25-source/target/s25-cache/xdg
```

The run3 raw census JSON SHA256 is
`da098f147557dc4e345e839f46ca7721abf6ddd50fcd4e1a593e9a756ff934f0`.
Its native source/doc report hashes are respectively
`79f0e34f5bb26a85deb1c3dea20197e495f63eeb5f25203d0ab7b49f9a64126c` and
`44ffd49a2cf36c26b6876f6bea055f62b43dbce0d082c8674ce7cf14eebcf515`; the
doctest extraction report hash is
`fb80e62ee81c06945c780fcaf93d833092ba4925d031fd8a0dfc62db7bc804b8`. Parent's
independent Lykn query output is retained by CDC at
`/private/tmp/lykn-s25-cdc/target/census-query-run3.json`, SHA256
`9bcebd5f1703f74ab02cbbe321deafc0de04f7e97b71b404facd6a7aae39d1de`.
It reconciles unique IDs and equal unit populations, counts no accepted
stage-failure rows or accepted legacy rejects misclassified, and finds no
projected newly invalid source/doc units.

Run3 request files are retained at
`target/s25-census-run3/native-request-source.json` (SHA256
`00100bf6ed5c33c4490b039d4fcd6c72b9599246e16ea73a53f907a5418d4922`),
`native-request-docs.json` (SHA256
`a2c8774c862eb37f63c8b6ffa436576b721608b0d5bb0e8eb2cf31942207cc46`), and
`doctest-request.json` (SHA256
`0349af5206f45e57ea045c545494b6511d110e467fc2c8adac445aa9b06321eb`). Their
paired raw outputs are the report paths/hashes listed above.

Run3 selected 265 tracked source `.lykn`/`.lyk` files; source docs selected
31 tracked Markdown files; Book `src/` selected 376 tracked Markdown files.
These 407 documents yielded 962 extracted blocks: 910 ordinary, 2 continue,
16 compile-fail annotated, 31 skip, and 3 fragment. The actual CLI was run for
the 928 non-skipped/non-fragment compiler-source blocks. Run3 native facts
partition as follows:

| Population | Units | Stage failures | Sites | Proven complete | Proven incomplete | Wrong owner | Unproved | Actual CLI accepted / rejected | Accepted stage failures / accepted legacy rejects | Prospective new invalid |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Source files | 265 | 4 | 77 | 7 | 0 | 0 | 70 | 259 / 6 | 0 / 0 | 0 |
| Documentation compiler units | 928 | 4 | 61 | 0 | 0 | 0 | 61 | 897 / 31 | 0 / 0 | 0 |

The doc CLI raw report retains every unit's actual status and annotation.
CDC's separate executed Lykn metadata query against the retained run3 data
provides the actual CLI partition: source 259 accepted/6 rejected; docs 895
ordinary/continue successes and 17 rejects, plus 2 successful and 14 rejected
compile-fail-annotated blocks. Its raw result is
`/private/tmp/lykn-s25-cdc/target/cli-partitions-run3.json`; query source is
`/private/tmp/lykn-s25-cdc/target/cli-partitions.lykn`. This is attributed
CDC metadata evidence over existing reports, not a census rerun.
The final helper's categories are ordinary success, compile-fail annotation
succeeded, compile-fail annotation failed, and unannotated baseline reject;
the run3 JSON used an earlier category shape and included 17 unannotated
baseline rejects under its former “unexpected” label. The CDC query cross-check
confirmed they were baseline CLI rejects, not new candidate regressions. Do
not read those historical labels as a result from the final helper.

Run4 is retained but failed at the late hash step: `shasum` received the source
directory and `/project.json` as separate operands (`Is a directory`; `No such
file or directory`). The path construction was corrected in the final helper.
Run5 was never started; the 928-unit census was not rerun. The original run3
helper source and its exact native/doctest observer test-binary snapshots were
not retained or identifiable. The sealed e4 CLI binary is retained at
`target/s25-baseline/lykn`, SHA256
`011761c8b12953b84c126c9a06538fc1bb0a12b065871b97e80a7ff7bdc2b557`. Do not
retroactively attribute current seam binaries or the corrected helper to
run3.

The current candidate native test seam binary is
`target/debug/deps/lykn_lang-acd79b76ebf8b533`, SHA256
`dc92e18c6d9fd1a985c8b7a28dfd344a06e4575c50faf62626909a77971c24e3`;
selector: `analysis::match_subject::tests::s25_native_observation_request_report
--exact`, request/report:
`/private/tmp/lykn-p03-a01-s25-source/target/s25-observer-input/region-suite-request.json` (SHA256
`dc66bb37755979f47ea3e8c6793e37cd29fee867e611cbc832dfd75fd34d9009`) and
`/private/tmp/lykn-p03-a01-s25-source/target/s25-observer-input/region-suite-native-report.json` (SHA256
`0fe1f1a5dc2a0abf016134205f5f4411a1daf5a72053c5cb7ec2c6e8a973a770`). The
current doctest extraction seam binary is
`target/debug/deps/lykn-0ce8fb108640f0c2`, SHA256
`d312bb763713419c260a12758ca66ae23bd28f4a4853986237c92ccf1c2c8659`;
selector `doctest::tests::s25_extraction_request_report --exact`, request
`/private/tmp/lykn-p03-a01-s25-source/target/s25-observer-input/doctest-request.json`
(SHA256 `6a9b1b124709de2f6c4b50806818cb3c7238c2cfed1dcd73d62b4444924d2092`) and
report
`/private/tmp/lykn-p03-a01-s25-source/target/s25-observer-input/doctest-report.json`
(SHA256 `b3870480b2eed33eb90eea2caa88a85612dabcca2859cf2b7cf62dcfbba24619`). These
current binaries/reports establish the final seam observations only; they are
not run3 provenance.

The helper runs with source root as CWD so its `project.json` import map is
effective for source, Book observer, and actual CLI route. The e4 `project.json`
SHA256 is `6c87aae5329749ae2011dff30a0952f4766575b898e14ca56c406fc0ae2ad3fb`;
`project.local.json` was checked at that root and absent. The observer uses strict classifier
options for saved `.lykn` and in-memory Lykn units, lax only for actual `.lyk`.
For extracted blocks, CLI `--source-context-path` receives the original
document's **parent directory** (the CLI appends its temporary filename); the
observer retains the original Markdown file path as source identity. The
current corrected helper constructs this route, but was not executed as a
full-census replacement for run3.

## Handoff and remaining gates

CC has handed the clean source branch back to CDC at the exact commit above.
CDC must make the independent Gate A decision and determine whether the
attributed frozen-census evidence satisfies its review. Book remains unchanged
until that decision. Gate B still requires live diagnostic activation,
independent native enforcement, canonical `make check`, final configured Book
gates, and the separate human acceptance process. None is claimed complete.
