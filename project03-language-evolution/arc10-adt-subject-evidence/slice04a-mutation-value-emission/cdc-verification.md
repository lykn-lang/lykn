# S04a independent verification

2026-12-20. **Accepted locally; MV-01–05 satisfied.** Final compiler
e699e8ee9a0e5be8172a03d84b235eef80494849, tree
a227e954327e3305c7d2e4614c8fed5ea156236d; paired Book
845371499f840e74e993f9c99a499bdc4a5ef2db. Predecessor pair a38dcf43/c084a66e.
Canonical closure and resuming S05 remain arbiter-owned. No push/promotion.

I fetched the commits into clean warm independent clones. The isolated locked,
offline build started at884579d3; the subsequent amendment changed trailers
only. Native Git verifies both full trees are exactly a227e954 (retained in
target/tree-equivalence.txt). The main source checkout was moved to final
e699e8ee before final tests; both final commits' trailers are Git-parsed.
Own accepted CLI SHA256 is
15a789f656e76cfd237aff1e32f2f3b73736bc52d668c6158500e99a11042635.

| Independently reproduced evidence | Final result |
| --- | --- |
| Frozen14-program dispatch set | 42/42 executions pass |
| New mutation challenge | 69 cases, zero failures |
| Retained S04/S03/S02/S01a controls | 256 cases, zero failures |
| Retained Book controls | 6 cases, zero failures |
| Exact new Book/default, all-flipped, four single-flag variants | 6 cases, zero failures |
| Focused emitter unit / real native integration | 1 /2 Rust tests pass |
| Actual chapter13 / Guide00 wrappers | 2 /106 blocks pass |
| Independently built HTML/EPUB | Content, navigation and archive checks pass |
| Isolated final-S04a plus held-S05-patch witness | Checked/stripped/Public output17 then41 |

The original14-program driver's predecessor TSV matches the committed record
byte-for-byte. The69-case predecessor oracles also pass:63 profiles expose bad
native emission and six working contexts/grouped controls remain valid. Strict
Public executes all69 correctly. One conditional Symbol receiver manifests as
an erroneous destructuring assignment and TypeError, rather than SyntaxError;
its exact failure is preserved. The repaired compiler passes every native
checked/stripped runtime and exact expected output, with actual Deno2.9.6.

Controls cover all4 single forms, true/false choices, do/let/nesting/shadows,
already-value contexts, selected/skipped throws, ESM and async-callable await,
rejection and skipped rejection. Actual object descriptors expose receiver,
computed-key and updater/current-value/extra-argument ordering and once-only
evaluation. Throwing values skip later operands and writes. Grouped controls
preserve completed earlier writes and stop later clauses. No functional or
diff-review blocker remains.

The implementation routes assigned values, Symbol receiver/key/value, and
Swap updater/extra arguments through the existing value-context emitter.
Context restoration is checked. Ordinary target syntax and resolve_cell_target
are unchanged; grouped behavior, ADT analysis and general kernel behavior are
unchanged. No alternate lowering/classifier or new dependency was introduced.
D-2612-RSET non-symbol targets and D-2612-LTHR remain separate.

The exact frozen Book listing was supplied by the repository's real extractor,
then compiled/executed independently. Four single-flag exercises and the full
opposite choice verify each message and stored state, including swap's sum
rather than merely its extra operand. Review corrected misleading skipped-
branch labels, swap exercise wording and the local overclaim about bang-free
forms being pure. Both rendered editions contain the final lesson/output;
the EPUB navigation points to the actual chapter page and unzip integrity
passes. Existing Mermaid-version warning is nonblocking. This is content and
link verification, not a visual-design audit.

## MV-05 composed handoff

With explicit arbiter authorization I cloned a separate disposable checkout
at final e699e8ee into composed-source. Only the existing held compiler patch
was applied after git apply --check succeeded; reverse --check also succeeds.
Patch SHA256 is
7dfc266e923d5433f3ae1dffa1d455c40a3efeaebd7b505a052b4dda8a12699a.
The exact dirty files are the held match_subject.rs and native_semantic_preparation.rs
changes. There is no new implementation/authorship or S05 acceptance here.

An isolated Cargo target/cache build produces own composed CLI SHA256
6549835eb373a89850013d965f86e057d62c27947f7409014dfbe37f59cff056.
The original S05 runtime-mixed-reset-direct witness now checks/compiles and
prints17 then41 in checked and stripped execution. Real strict Public matches.
Clean S04a still rejects its missing Missing case, preserving the old analysis
boundary. Complete source/commands/exits/stdout/stderr are in
target/composed-witness.json; reproduction driver is replay-composed-witness.lykn.
Main independent source/Book clones remain clean. Only the disposable composed
checkout is intentionally dirty with the authorized existing patch.

## Reconciliation and retention

The arbiter owns the cold migration/package/staged/full gates. I read the final
s02/target/s04a-01-check.log ending All checks passed (1818 tests,121 steps,
491 docs), frozen-census/changes.json empty, and paired-final/delta.json retaining
all981 prior examples and adding one successful run example, giving982. These
are reconciled arbiter artifacts, not duplicate CDC cold-corpus execution.

Retain this report, retrospective, baseline.md, all Lykn drivers/request sources,
target/accepted-mutations.json, accepted-suite.json and retained reports,
accepted-dispatch/observations.tsv and its verification, accepted-mutation-book.json,
focused build/test/gate/render logs, and composed-witness.json/provenance.
Bulk clones, caches, binaries and generated output can remain scratch.
Research/orchestration/validation is Lykn only. No Python/Node execution, mocks,
substitute implementations, generated-JS edits, identity changes or shared
production/planning writes occurred. S05 must resume on this exact pair and
repeat the complete held analysis/reader gates; S06 remains subsequent work.
