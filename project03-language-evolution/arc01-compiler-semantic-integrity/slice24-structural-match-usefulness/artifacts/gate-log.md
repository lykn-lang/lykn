# S24 CC gate log

Date: 2026-12-14. Doer-attested observations only. The final independent CDC
gate at corrected source commit `4725ad292fa201ba3919df007c2ee4cc6af0b1a4`
was still running when this CC log was prepared; it is intentionally not
reported here as passed or failed. Source results below were run at commit
`6bf5a08343d4aa9517c796fbc320337ebb17ba65`; the authorized metadata correction
to `4725ad2…` retained identical tree and parent. Book results were run at
`56d29084e911f6e5f821d505c7be3f628ba8cd91`; metadata correction to `6461a26…`
also retained its tree and parent. The corrected raw messages have adjacent
required co-author trailer lines. Original hashes are preserved in
[`cc-execution.md`](cc-execution.md).

## Focused native tests and red/green history

- Before full required intake, two regressions were added. Old production
  selected 21 tests: 19 passed and the two new top-level and nested false
  warning tests failed. The private recursive exclusion was then added and
  that selection passed 21/21. This chronology is disclosed in
  [`cc-execution.md`](cc-execution.md); these were doer observations.
- After the complete intake, expanded test controls included retained exact
  warning spans, structural-only analyzer acceptance, later-constructor-field
  structural exclusion and guard controls. An intermediate run selected 24
  tests: 22 passed and 2 failed. The warning span end columns were wrong, and the expected warning
  collection included an unrelated unused-`Envelope` warning. The expected
  spans/filter were corrected; no product behavior was weakened.
- Final focused command:
  `cargo +1.97.0 test -p lykn-lang analysis::match_check::tests -- --nocapture`.
  Exit 0, 24 passed, 0 failed, 1281 filtered out. Raw logs are at
  `/private/tmp/lykn-p03-a01-s24-source/target/s24-logs/focused-iteration01-final.log`
  and earlier chronology logs `focused-iteration01.log` and
  `focused-iteration01-green.log`.

## Structural program and retained guard controls

All seven pinned structural programs passed actual candidate `lykn check` and
`lykn compile`, each 7/7. Complete generated JavaScript compared equal with the
fresh 7a5 baseline, 7/7; generated output was manually read. Real Deno 2.9.6
replay, in baseline order:

| Program | Candidate runtime observation |
| --- | --- |
| `structural-wildcard` | exit 0; stdout `other` |
| `structural-only` | exit 1; `match: no matching pattern` (the expected unmatched throw) |
| `structural-matching` | exit 0; stdout `7` |
| `structural-null` | exit 0; stdout `other` |
| `wildcard-before-structural` | exit 0; stdout `first` |
| `nested-structural-prior` | exit 0; stdout `fallback` |
| `nested-structural-current` | exit 0; stdout `first` |

Thus six programs have successful stdout values and structural-only is the
separate expected runtime throw. The false prior-structural warnings disappear
for `structural-wildcard` and the nested-prior case; the current structural
warnings remain after an earlier wildcard or unrestricted constructor row.
The unrelated `Envelope` warning is retained. Per-program logs and comparison
results are under `/private/tmp/lykn-p03-a01-s24-source/target/s24-logs/`.

The three frozen S23 guard controls were replayed against actual baseline and
candidate CLIs. Guard fallback and duplicate remained accepted; candidate Deno
stdout was `fallback` and `first`. Guard-only retained its exact non-exhaustive
diagnostic and suggestion. Accepted generated JS compared byte-for-byte, and
guard-only diagnostic output compared byte-for-byte. Receipts are the
`guard-baseline-*`, `guard-candidate-*`, and `guard-runtime-*` logs in the same
source `target/s24-logs/` directory.

## Full canonical source gate

Command was the exact `make check` with prepared absolute cache variables and
real Deno 2.9.6 from the issued prompt. The first attempt passed build and
Clippy but stopped at formatting: two expected `SourceLoc` struct literals
needed rustfmt. They were formatted in the sole allowed source file. The next
sandboxed attempt reached Rust tests but exited 2 because sandbox policy denied
the real `127.0.0.1` listener in
`generated_package_runtime_denies_ungranted_resources_and_accepts_scoped_grants`:
Rust result 261 passed, 1 failed.

The exact canonical command was retried through normal host approval, without
changing test permissions or the gate. It exited 0: build and Clippy passed;
CLI tests 262/262 and language tests 1305/1305; Deno JS/Lykn corpus 1730
passed, 0 failed across 76 steps;
documentation tests 485 passed, 0 failed; final output was
`All checks passed (build + lint + test)`. The successful full log is
`/private/tmp/lykn-p03-a01-s24-source/target/s24-logs/make-check-elevated.log`;
the initial blocked run is preserved at
`/private/tmp/lykn-p03-a01-s24-source/target/s24-logs/make-check.log`.
The first formatting-attempt log was overwritten when the same `make-check.log`
path was reused for the subsequent sandboxed attempt; the rustfmt findings and
correction were observed in the tool result, but that first raw log is not
available.
No separate `make test-docs` was run because `make check` already includes it.

## Book source, native modules, and rendering

On the final §5 source, the exact fence route was run with the pinned real Deno:

```text
target/debug/lykn test --docs /private/tmp/lykn-p03-a01-s24-book/src/part2/chapter10/5-structural.md --fence lisp
```

It generated one test file with 4 blocks, 0 skipped; all 4 passed. Inspection of
the generated assertions showed compile-string checks. This establishes those
checks only, not imported module runtime behavior. The first fence invocation
failed immediately because the prepared Deno directory was absent from PATH;
the corrected command and log are at source
`target/s24-logs/book-fences-final.log`.

The actual candidate CLI built the real local `consl` package and used the
repository `project.json` mapping. Exact imported examples were separately
run as native modules: matching logged `7`; missing-key and null logged
`other`; the genuine warning example retained `warning: unreachable match
clause` and logged `first`; nested array output was `[ "Ada", "Grace" ]`.
The full structural-only example passed `lykn check` and `lykn compile`; its
missing-key and null variants each exited 1 at runtime with
`match: no matching pattern`. Logs are named `book-*` in source
`target/s24-logs/`. These executions use the real package and CLI, not the
compile-string fence as a substitute.

Configured `mdbook build --dest-dir target/s24-book` first failed because the
sandbox blocked the repository's existing EPUB Creative Commons badge fetch.
The unchanged configured build was retried with normal network access and
passed, producing EPUB and HTML. Mermaid emitted its existing compatibility
warning (preprocessor built against mdBook 0.5.0, renderer 0.5.4); rendering
completed. Logs are in Book worktree
`/private/tmp/lykn-p03-a01-s24-book/target/s24-logs/`. The served page URL was
`http://127.0.0.1:38124/part2/chapter10/5-structural.html`. Root reports its
actual in-app read passed, including setup/navigation, table, nested output,
genuine warning, throw-as-action and structural-only runtime limit. The root
stopped preview session 82522 after that read. This agent observation is not
human or edition-wide acceptance.

## Limits and unrun independent work

`make check`, native program replay and Book examples above are CC doer runs
on the original product commit messages. Trees are identical to corrected
metadata candidates, but there was no new CC software test after metadata-only
correction. CDC previously reported its independent full gate passed at the
old source candidate; root requested a fresh gate at corrected `4725ad2…`,
which was in progress when this record was first written. CDC subsequently
reported its corrected-candidate run passed: Rust tests 2073 passed across 53
Rust result reports (0 failed, ignored or filtered); Deno 1730 passed over 76
steps; docs 485 passed. CDC also independently replayed all seven native
structural controls and S23 guard controls; accepted nine generated JS outputs
were byte-identical to the fresh 7a5 baseline. Its seven native Book variants
all compiled (7/7), with five positive runtimes and two expected unmatched
runtime negatives. Final fences were 4/4 with zero skipped, and generated
assertions remained compile-string checks. These are CDC-reported results, not
new CC reruns; CDC owns its raw log and review record. No source/Book
integration, push, publication, hosted CI or next-slice work occurred.
