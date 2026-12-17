# Exact inputs returned by core refinements01 and02

2026-12-17. CDC copied and hash-checked these actual source/kernel/JS inputs
before the next corrective handoffs. They are uncommitted development source
atop HCON d3d4be70, not accepted S2 candidates.

[Archive](refinement-core-inputs01-02.tar.gz), SHA-256
`fe34e4f53941c674ac7d5a4996998b313154940039e8e01d20f9d7bf2b6421ea`.
Native archive creation and canonical copy `cmp` exited0. It retains:

- `lykn-p09-s02-refinement02-input.sOCC1C/`: returned pass01 source, runtime JS
  and kernel below, before pass02 edits.
- `lykn-p09-s02-refinement03-input.yRWhwS/`: returned pass02 source, runtime JS,
  kernel and current frontend index/observer, before pass03 runtime edits.
- `target/lykn/arc09-s02/attempt05/` selected kernel/build/cold-import logs and
  its exact five emitted modules; analogous attempt06 selected check/lint/
  kernel/build/cold-import logs and emitted modules. Moving observer compile
  output and tool caches are not represented as frozen full-chain proof.

| Returned input | Source SHA-256 | Runtime JS SHA-256 | Kernel SHA-256 |
| --- | --- | --- | --- |
| pass01 | `09994780c58874f0ccb256dc277eff68ef2c40566502ff48fbcb51622eb4fefe` | `63e7f6d0a4520a4f9ca6137b495d5d39597e313dad918af12c43c451c9e225b5` | `bc4c9fc00b5b26f1e0c69e39c88965c7a5aee1fc66db8b4c358995c521d021d8` |
| pass02 | `432e7095b6175d7779c6837ad7e0afbe7980891d6951a6c674e443c1aa08fda4` | `e0c435f7bde4f37c85a4416939baf8e1bd5c4e6c9f1046756339caa190c8fe24` | `da665617aa21c910fac9d16ca18232f503d1c8b7afb02c7792350f69777fcec5` |

Included current frontend index SHA
`4ad7c1d6bc2e2707a78f7d43a0cd72eb5a4897fa489547a249f2a0426025668f`;
observer SHA
`e3916810dff91c011eb8a51db436790961db975129aaa135caa1a3aaa9ec64f2`.
These already contain the outside sibling placement, before pass03's required
live-identity/actual-context-target predicate completion. Earlier mutable
frontend bb10554c/60fab2c1 hashes are not silently equated with this snapshot.

Root reviewed exact pass01 scope/result/ShadowRoot repairs and then exact pass02
grouped/global selector/flag/root repairs. Those are source/emission reviews,
not an independent full product acceptance. Their author-run focused build and
cold-import checks exited0; no full make or product/browser behavior follows.

Pass01 initially used owned DENO_DIR esbuild0.27.4 instead of prescribed0.25.5.
The author reported that deviation, then reran only the prescribed0.25.5 parser
on the same five immutable modules, without repeating build/import. The actual
wrong-tool path/version was reported; this archive does not invent a missing
complete original parser argv/log/hash record. Pass02 reports actual prescribed
0.25.5 parsing of five modules and one rebuilt cold-import1/1, with full gates
still pending. Preserve intermediate malformed correction-probe outcomes at
their actual terminal-record strength; missing source states are not rebuilt.

One later claim that e0c435f7 was stale was withdrawn: CDC's native disk hashes
matched the current built file and attempt06 snapshot exactly. Known collector
semantics still require [refinement03](../cc-prompt-iteration03.md). All eight
RFs remain open; these observations do not replace final immutable composition,
full source/package gates, independent CRC or root's native IAB checks.
