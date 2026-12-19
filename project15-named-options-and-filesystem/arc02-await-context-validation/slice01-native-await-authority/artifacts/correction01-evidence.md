# Native S01 correction01 author evidence

Base 05aeddae4f161a54469449d1d8da30ba30538f0f, tree
7e1a06e5c4d3d2f206186938f3ee7fa9aef4cda6. Source changes are uncommitted
for root to freeze. The adjacent source SHA-256 inventory covers all changed
and new source/fixture paths. The receipt archive includes the exact patch,
source inventory, original and corrected fixture inputs, and raw gate logs.
No source Git commit or push was made.

## Correction

Shared pattern paths carry Default or ComputedKey roles. Raw computed keys
are selected before their nested target and defaults. Static and typed
keys remain data. Function/class region consumers use the same projection
for expansion, resolution, binding/shadow walks and await checks. Raw
single/grouped/scoped bindings and loop/catch patterns now project only
executable slots. Analysis retains raw-pattern lowering policy and uses
distinct computed-key/default locators where needed. Existing default
traversal order and writer lowering were preserved.

The eight original CDC witnesses are retained in
`test/fixtures/await-computed-key/`. Six prohibited awaits reject across
check, checked, stripped, kernel and lax routes, with seeded outputs
preserved. The bound-callable and numeric-key macro witnesses each compile
and execute to 41. Additional tests cover direct macro-produced keys,
static await keys, nested defaults, scoped/grouped bindings, async-body
keys and package build/dist rejection. Raw .lyk and the previously
unsupported catch witness reject the illegal await in all five routes.
The catch check now rejects earlier for the prohibited expression. This
does not extend catch emission grammar.

## Gate walk

- Targeted await suite 5/5 and lexical projection unit tests 3/3 pass.
- Final canonical `make check` exit 0, Rust suites including the existing
  typed guard and binding/macro regressions, 1809 JS/Lykn tests plus 117
  steps and 491 documentation tests. Existing registry/dry-run checks
  remain part of the canonical recipe.
- `make bundle-size-check` exit 0, 84960 gzip bytes under 92160.
  `make build-dist` exit 0, five packages; actual staged testing consumer
  printed `staged testing passed`.
- Copied release CLI SHA-256
  d2c7f068ffe5d438c33a84f0ada3653891a763ec0c76e52c37296f4e3abbe549.
  Fresh XDG run printed 42 and the alias example passed. Canonical,
  staged and cold loader bytes match SHA-256
  bedb1f8691eb2515bb8876b9f24d07c21aab4be6478037446c6cca9a66a401aa.

## Attempt history and limits

The initial targeted test had a mismatched parenthesis. The first canonical
attempt stopped at Clippy's identical-branches diagnostic. The next
canonical attempt passed Rust tests then detected a stale binary because
source tests were edited during that run. The source was frozen for
`make-check-final.log`, which passed. All earlier logs remain in the
archive. The first cold replay used a nonexistent example name and the
retry used the actual await-context example. Raw-staged setup initially
omitted the catch fixture, then assumed its historical check result still
applied. The final raw-staged replay verifies the corrected rejection.
The separately routed typed yield/await, ungrouped class base and quote
emission findings remain unchanged. No code-generator repair is claimed.
