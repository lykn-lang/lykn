# Correction01 clarification01 — preserve valid empty graphs

2026-12-12; preserved dated clarification during active correction01, executed
1/5 unchanged. Original147-line prompt/readback remain history. No returned
candidate/review pass or reset occurred. Root explicitly agrees with this
compatibility preservation; no new Operator decision or architecture.

CC readback proposed non-null graph pre-admission, and CDC accepted that too
quickly. That is stronger than the original contract. Current required-nullable
denoLock schema and prepare_graph's Option<Option<Value>> intentionally admit
a committed dependency-free graph as null. Do not equate that with a missing or
invalid graph. Static selected-export membership and required field/type checks
remain; actual offline frozen graph reproduction is authoritative. Dry-run
still does not execute graph preflight or guarantee cached dependency readiness.

Immutable db9c package.rs1570–1700: normal Deno graph output missing lock file
becomes None; frozen/offline compares produced value with prior_lock.flatten().
The schema requires the denoLock field but accepts null or object. Existing
null-empty semantics must remain in add/prepare, not a static graph-inference
engine or a new rule requiring a fabricated empty object lock.

CDC allowed native control under owned `/private/tmp/arc06-cdc-s02.oEi9XA`:

```text
empty-graph.lykn: (console:log "empty graph")
pinned db9c lykn compile empty-graph.lykn -o empty-graph.js: exit0
DENO_DIR=<owned>/empty-graph-deno deno install --entrypoint --no-config
  --no-prompt --node-modules-dir=none --lock=<owned>/empty-graph.lock
  --frozen=false <owned>/empty-graph.js: exit0
ls -l <owned>/empty-graph.lock: exit1, No such file or directory
same Deno install with --frozen-lockfile --cached-only instead of --frozen=false:
  exit0; subsequent ls still exit1/no lock file
```

Product host SHA256 remains0950ab600580965018503fc292175a43831b277307fde843bb0b609e3430af29.
Only the input Lykn was authored; JavaScript was emitted by actual pinned CLI,
not handwritten eval/helper. This proves the actual Deno empty-graph boundary,
not an end-to-end package add/prepare result or new candidate acceptance.

Within existing two-export harmless native RegistrySource fixture, assert actual
normal prepared denoLock:null, offline preview0 and actual offline add0 through
the shared add/prepare lane with complete export union/healthy commands retained.
Also retain missing selected-export preview/add refusal. No extra framework,
helper language exception, public fixture, inferred offline graph or platform claim.

CC acknowledged and removed the non-null check before its local fixture test;
the fixture is already dependency-free and will explicitly assert null plus
preview/add success. Keep actual results in author record at returned candidate.
