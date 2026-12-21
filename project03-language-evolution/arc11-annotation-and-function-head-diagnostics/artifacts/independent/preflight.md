# Arc11 independent CDC preflight

2026-12-20. Assigned Sol 6.1/high CDC context, independent of both Luna
implementers and the integrating arbiter. Scope is the two L0 corrections in
Project03 Arc11. This is preflight evidence, not an acceptance verdict. No
product edits, commits, Python, alternative authored scripting languages,
mocks or simulated substrates were used. Owned output is this CDC directory.

## Contract and source state

Read the planning and pair AGENTS.md, Arc11 plan and arc ledger, both slice
plans/ledgers/initial prompts and S02 iteration01, Project03
`artifacts/parametric-delivery.md`, and Project11 Arc03 S02/S03 release-control
records and actual Lykn drivers. Applied collaboration-framework,
project-management, work-verification, testing, source Lykn skill and relevant
function/type guidance. The pair source home is
`/private/tmp/lykn-pt-l0.Q4S4EU0f/pair`, branch
`codex/p03-l0-compiler-diagnostics`, baseline
`c2fdff160fb5e300373de03630dc3b5181bb5b9a`. Its changes are in progress and
were not built by this reviewer. Book is clean at
`c711761bd412c8b56eae98d3bad6c11a428c5488`.

The accepted contract is rejection of unsupported list-shaped return
annotations and non-atom/missing function names, before binding/emission, in
native check, native checked/stripped compile and strict Public. Preserve
ordinary keyword/named/omitted returns, anonymous and multi-clause functions,
named generators, exports, aliases, kernel escapes, macro-produced definitions,
shadowing and syntax data. No generic grammar, producer/profile switch,
library work, promotion or release approval is included.

## Original failures independently reproduced

Used the real release binary
`/private/tmp/lykn-arc10-ship.53c52XJP/release/bin/lykn`, SHA-256
`7464d75baa588913dc1ee91949fbf0566750aa2f45ee7e61b974b782e72585ab`, and its
real built Public module through its `project.json`. Environment throughout:
`PATH=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools:$PATH`,
`DENO_DIR=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/gate-deno`,
`CARGO_NET_OFFLINE=true`.

Copied the unchanged Project11 S02/S03 drivers and probes into
`original-s02/` and `original-s03/`; compiled each with the original release
and ran their emitted driver with cached-only Deno, the release config,
read permission for probes, write permission for target and run permission
only for the actual Lykn/Deno executables. Both drivers exited zero. Actual
per-route evidence, rather than driver exit alone, is preserved in each
`target/observations.json`; selected observations are in
`target/original-summary.txt`, produced by the authored Lykn `summary.lykn`.

* S02: 23 originals, 92 check/compile route observations. The 7 known invalid
  inputs reject on all four routes; the other 16 compile and produce 48 real
  executions. `return-number` prints 42 in native checked and stripped output,
  while Public throws `expected undefined, got number`. Its named counterpart
  throws `expected Option` in both checked outputs and prints 42 stripped.
  `active-named` rejects the foreign case at runtime in both checked outputs;
  changing only the annotation to the list (`active-list`) admits it on all
  three execution routes.
* S03: 17 originals, 68 check/compile route observations. `plain-name` passes
  native check, both native compilations and Public. Changing only `f` to
  `(f A)` produces native exit 101 at `binding.rs:207:14`, “binding occurrence
  is an atom”, in all three native routes. Public rejects the name. The full
  proposed generic head has the same native panic. `callable-return`
  reproduces native unchecked 42 versus Public `expected undefined`.
  All five historical Book controls compile and execute successfully.

Compiler warnings for loop-referenced bindings in the two original drivers
were preserved; they did not prevent actual route execution. Generated outputs
are in target directories. No claim here depends on a handwritten JavaScript
implementation.

## Independent migration census

`census.lykn` uses the real Public reader, `git ls-files -z` and all tracked
`.lykn` files in the pair and Book, plus every lisp/lykn-tagged fenced chunk in
Book `src/**/*.md`, including deliberate failing/skip fences. It recursively
counts syntactic candidate heads and list returns, including macro templates;
it intentionally does not pretend that raw syntax is resolved executable
syntax. Results: **795 files, 954 parsed chunks, 832 named function candidates,
552 anonymous candidates, one non-atom-head candidate, six list-return
candidates, zero reader errors**. Raw candidate forms and sources are in
`target/census.json`. Supplemental direct `rg` inspection of Rust/JS fixture
containers found the new regression negatives and an existing resolver
shadowed-name fixture; this was static inspection, not a second parsed census
or a complete dynamic expansion census.

The one non-atom head and one list-return hit in Book `src/` are the new
intentional failing examples. **Five additional existing list returns occur
in `book/tools/book-audit/fences.lykn`**, on `empty-scan`, `close-block`,
`open-block`, `append-line` and `step`: each uses `:returns (Scan)`.
These are neither valid passing consumers nor intentional regression fixtures:
the file expressly labels itself unverified and also uses stale `(Scan s)`
parameters and constructor spellings. Original release `lykn check` already
fails at 54:10, 59:10, 66:10 and 84:14 with parenthesized-receiver diagnostics.
Preserve and route that authoring debt; do not erase it from the census or
silently migrate the tool during L0. No other raw candidate list return or
non-atom named head was found in this selected population. External consumers
and arbitrary dynamically produced syntax remain outside this census.

## Required final controls and remaining gates

The nested correction must inspect resolved executable positions. Exact valid
controls include `(let (func (+ 20 22)) (console:log func))`,
`(type Example (func :number x) Missing)` and a kernel parameter named `func`.
An unqualified recursive head-string scan would misclassify those data lists.
Contrast each with malformed nested ordinary and generator definitions and
list returns, including macro pass-through expansions. Preserve source spans
on direct errors, and disclose inherited 0:0 locations from generated syntax.
Malformed atom identifiers such as `||` are a separately reported defect,
not authority to broaden this non-atom-head repair.

The terse three-item slice ledgers must be reconciled with all native/Public,
assertion mode, regression, census and Book obligations in the final row walk.
Final review awaits a pinned combined pair, actual focused tests and `make
check`, runnable Book examples and observed rejection of failing examples,
plus rendered HTML/EPUB inspection. The chapter edits are bounded to the
existing Chapter 7 function lesson and Chapter 10 ADT lesson, with complete
failing and corrected examples. No final verification or local arc closure is
asserted by this preflight.
