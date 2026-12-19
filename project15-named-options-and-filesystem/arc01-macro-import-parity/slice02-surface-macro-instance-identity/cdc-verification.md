# S02 independent CDC verification

Independent Sol 6.1 High CDC review of Luna 6 High CC's candidate under
collaboration-framework 3.2.0. Root retains planning and Git authority.

## Exact candidate and disposition

Worktree `lang/.worktrees/named-options-fs`, branch `codex/named-options-fs`:

- source `ee3ee6e42f984605b121e0e45bed2694ef76b463`;
- tree `a81db06b1356f214bf349f5aae9f204943a27069`;
- accepted comparison base `26d9863974cbff9b4b46657039aac437018636c6`.

HEAD/tree and clean source status were checked before and after review.
All 23 source-hash entries match the committed candidate. Every changed
source/test/fixture was inspected, including both copies of the public
loader and the affected unchanged cache/registration contracts.

**ACCEPT S02. No blocking production defect found.**

| Row | Disposition | Independent evidence |
| --- | --- | --- |
| SI-01 | ACCEPT | Original S01 and reverse witnesses produce `Hello, A` then `Other, B` in native checked/stripped and public Source. Same-directory distinct modules, including counters, retain independent identities. |
| SI-02 | ACCEPT | Caller helper collision does not replace owning-module lookup; callbacks see local/private and imported compiled bindings; multiple directives retain one module map and observe replacement; native warm relative/file-URL imports share state; public persistent cache preserves state across expansions and failed-load recovery; unknown handle/name protocol diagnoses and recovers. |
| SI-03 | ACCEPT | Unchanged full canonical gate, targeted gates, staged consumers, source/embedded/staged/cold loader bytes, browser boundary, S01 regressions and source example pass. Rust API compatibility change is explicitly retained below. Initial failed public setup receipt was recovered and verified rather than silently omitted. |

This is bounded slice acceptance, not automatic Arc01/project closure,
release integration or publication. Root must perform the arc composition
and ledger disposition. General ordinary macro helper interpretation is
not established by the companion API's supported callback lookups.

## Implementation and API assessment

Native `MacroImplementation::{Lykn,Surface}` replaces string-prefix dispatch.
Each macro module with surface directives receives a subprocess-scoped
`SurfaceModuleId`; the actual canonical module cache retains that ID.
The evaluator stores module-owned registration maps, and aliases retain
the original registered name and owner. Same-directory modules allocate
distinct handles; multiple directives within one module reuse one map.
Missing handle/name dispatch has no global-name fallback.

Imported compiled bindings seed the module map before companions load.
Local ordinary/private definitions populate it after compilation, so
callbacks can look them up when invoked. Public companions likewise
capture a module-owned map, including imported/local functions, rather
than the caller map that is cleared/restored. Function references and
their owned maps remain in the existing public module cache.

The public Rust `CompiledMacro.js_body` field is replaced by
`implementation: MacroImplementation`; surface protocol methods also
accept a handle. All repository constructors/consumers were accounted
for and compiled. This **is a source compatibility break for external
Rust consumers**, despite unchanged Lykn syntax. CC reports it correctly;
accepting this source candidate does not authorize silently publishing it
as a compatible release. Host permission recipes remain unchanged.

## Independent executable evidence

Owned scratch `/private/tmp/p15-cdc-review-ee3ee6e`, with a new XDG cache
for the exact candidate and separate cold materialization. Existing owned
Deno dependency inputs from the S01 independent review were reused at
`/private/tmp/p15-cdc-review-26d9863/deno`. No release build was reused.
The native executable is the dedicated candidate's `target/release/lykn`.

Lykn-authored `replay.lykn` invokes actual checked/stripped native and
public strict Source compilation, then runs successful emitted outputs.
Public caller bindings/gensyms reset between source units while the real
module cache persists. Native cache controls use multiple imports inside
one expansion. No Python, new dependency, authored JS research helper,
manual generated-code repair or product/source edit was introduced.

- `replay.log`: ten inputs x three modes = 30 records. Original/reverse
  and caller-helper-collision outputs are exactly `Hello, A` / `Other, B`.
  Same-directory composite prints those lines, `1 1 41 42`, then `Other, B`
  from an earlier callback observing a later directive replacement.
- Native relative/file-URL imports of one counter share one instance and
  print `1 2`; public preserves its existing duplicate-module-path rejection.
- After the composite, public cached counter calls print 2 then 3 across
  expansions, with a partially loaded/missing-companion failure and private
  name rejection between them. Independent native processes print 1 each
  time, reflecting their intentionally different cache lifetime. A successful
  original witness also runs again after these failures.
- `s01-replay.log`: twelve inputs x three modes = 36 records. Both rename
  spellings, explicit exports, private/imported privacy, malformed and
  duplicate rejection, distinct ordinary owners, portable filesystem probe
  and legacy native behavior remain correct. The legacy module remains
  rejected by public Source; portable output includes byte count 8.
- `staged.log`: three successful compile/runtime records for the actual
  staged testing package, each printing `staged testing passed`.
- Targeted native macro suite: 15/15. Targeted public suite: 6/6.
  Direct protocol control: 1/1, unknown owner, unknown registration and
  successful lookup after both errors. The native suite retains the actual
  encoded-file-URL legacy witness.
- Existing surface alias example through `lykn run`: exit 0,
  `The guard passed.` Browser file-backed import: expected exit 1,
  `import-macros not available in browser`.

Successful runtime records have exact expected stdout and empty stderr;
negative records preserve actual diagnostics. The reused replay harness
passes its original owned JSON input path for filesystem controls; that
input is retained byte-identically in this evidence packet for relocation.
The harness compile retains its existing unused-decoder warning rather
than suppressing it. This warning does not replace runtime observations.

## Canonical and delivery gates

With the authorized local-listener/process permission required by existing
tests, unchanged `make check` exited 0. Cargo remained offline; Deno inputs
were cached. The canonical gate itself contains its existing registry and
publishing dry-run checks, so this is not a network-free gate claim.

Full Rust suite denominators remain in `make-check.log`, with zero failed
tests. JS/Lykn: 1809 passed, 117 steps, zero failed. Docs: 491 passed,
zero failed, with the existing 17 skipped source fences during extraction.
Committed cited-path check: 64 documents and 601 historical citations.
Canonical build/Clippy/fmt/lint/source, full corpus and docs all ran.

`make bundle-size-check`: exit 0, gzip 84960 / 92160 bytes, historical
baseline 27630 and delta +57330; existing astring warnings retained.
`make build-dist`: exit 0, five packages staged. Source testing entry and
staged entry are byte-identical. Canonical, embedded, staged and fresh
cold-materialized loader all hash to
`bedb1f8691eb2515bb8876b9f24d07c21aab4be6478037446c6cca9a66a401aa`.
Actual staged consumer compilation and execution passed in all three modes.
Existing S01 guide, skill and example text is unchanged by this private
implementation repair; Arc04 retains its Book census obligations.

## Receipt completeness and retained failures

CC archive matches declared SHA-256
`60f01c9225b6d11e34ddb0f53db15e555772f15ae0cc3db39a2695226a91af82`.
Its initial native/public baseline failures and stale-built/caller-reset
failures remain historical evidence, not candidate failures or successes.

Initial review found the esbuild-cache setup failure described in CC's
report absent from that archive. CC subsequently recovered the original
tool response and completion event as the append-only
[tool receipt](artifacts/initial-public-failure-tool-receipt.jsonl), with
[provenance](artifacts/initial-public-failure-provenance.md). The reviewer
independently extracted original session lines 1075 and 1079 and confirmed
byte equality and SHA-256
`60e49e451d519cac2fa0b5d25e394e80e54b1ed604718f328011b9df46316d42`.
This resolves the archival gap without a reconstructed rerun. The original
archive remains untouched; the recovered receipt is a separate addendum.

The recovered public compile exited 1 because esbuild was unavailable in
that cache. The subsequent run of empty redirected output exited 0 and
**is not valid public compilation/runtime evidence**. The enclosing shell's
0 exit likewise does not make that attempt pass. Later genuine successful
CC retries and this independent source/runtime replay provide the positive
evidence. Exact timestamps, original command and aggregated output remain
in the recovered receipt.

Independent [raw evidence](artifacts/cdc-receipts.tar.gz) contains owned
Lykn probes/harness, emitted outputs, full canonical and targeted logs,
original recovered failure records, delivery/browser/example logs and the
reviewed patch; dependency/materialization caches are excluded.
Archive SHA-256:
`d37c263d027dad26644f45e90fac08cef3fe9fa404bcfa755d431c336e65cbb9`.

No source/Git mutation, integration or publishing was performed. The
exclusive source/build/runtime lease is released at this handoff.
