# Independent current-graph review · 2026-12-23

Sol 6.1 High independently exercised the Luna 6 High CC trial and
the coordinator's additional compiler and package controls. See the
[review packet](artifacts/independent.tar.gz), especially cdc/summary.json,
replay.json, stage-escalated.log, final.json and docs.json.

- Preparation passed 13 observations. The native graph replay passed
  40. Four filesystem configurations passed the caller and invalid
  mode checks, and all three manually staged missing-helper controls
  detected the removal.
- The first 16-invocation replay recorded three discrepancies. One was
  an OS permission failure during nested compilation. Approved replay
  allowed the local builds. Two expected a whitespace-only edit to fail
  despite unchanged installed products. The corrected checks change
  the transitive program's meaning. Both native modes reject the stale
  products. Keep the first run to document the difference.
- The final 39 observations matched, including strict TypeScript
  workspace clients, callback composition and the cost cross-check.
  Current installed producers gave `2 3`. Owner confusion, readonly
  writes and invalid type applications failed. The imported numeric
  result passed the generic callback in checked and stripped native,
  Public and browser, yielding `42 g`. The wrong callback failed in
  all four. See also the [measurement review](../slice02-costs-and-teaching/cdc-verification.md).

## Captured replay

From the arc, check `shasum -a 256 -c sha256.txt`. Extract the
[trial](artifacts/current-graph.tar.gz) and review packet together
in an empty directory. From there use Deno 2.9.6.

```sh
deno run --no-config --cached-only lead/roles1/roles.js
deno run --no-config --cached-only lead/n2/checked/pipe-ok.js
deno check --no-config --no-npm --cached-only lead/n2/checked/current.ts
deno check --no-config --no-npm --cached-only lead/n2/checked/negative.ts
```

The coordinator repeated these after extraction. Inspect the shared
array and parser flags, expect `42 g`, a clean check, then four errors
in the deliberate negative. Fresh compilation needs the recorded
checkout and tool paths in cc/cc.md and the per-command receipts.
Do not run recorded absolute paths against a shared checkout.

PK-01–04 cover the current tested graph only. A direct JS loader can
still run arbitrary previously emitted files. Ordinary build activation,
general open-subject behaviour and registry distribution remain outside
this acceptance.
