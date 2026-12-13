# Final independent review replay

REVIEW-C06.md and final-review-metadata.json are the final disposition. The
exact source commit is1081f5a77e42afbc927d35eca63c9f920cf09798; final/ is its
archive. C05, baseline and final files and receipts remain separate. Read
FINAL-PREPARATION.md for the fixed oracles, prior negative qualification and
original helper hashes. Those hashes still verify unchanged.

Recreate an independent scratch dependency cache from the established cache,
or point DENO_DIR to a suitable already seeded cache; the packet excludes
caches and native executables. Use the Lykn-authored helpers and their generated
launchers. No helper needs a source checkout to run the archived package.

Generate all final fixture modules with activation-replay.mjs, then run
fragment-replay.mjs, identity-replay.mjs and reentrant-replay.mjs against
./final/packages/lang and the same observed-final/ output root. Separately run
cons-replay.mjs to retain both expansion-only entrances. The final fixture
arguments and actual outputs are in logs/activation-final.ndjson and the frozen
final-runtime-oracles.json. Protected fixtures are compile-only. Never execute
their writes.

Run the frozen29 actual runtime assertions and14 compilation assertions:

```sh
deno run --cached-only --no-prompt --deny-net --config baseline/project.json \
  --allow-read="$PWD" final-runtime-replay.mjs "$PWD/observed-final" \
  final-runtime-oracles.json
deno run --cached-only --no-prompt --deny-net --config baseline/project.json \
  --allow-read="$PWD" final-compile-assert.mjs \
  logs/activation-final.ndjson logs/cons-final.ndjson logs/identity-final.ndjson
```

All29 and14 must pass. For C05 negative qualification use observed-candidate/
and the original c05 logs named in FINAL-PREPARATION.md; the expected failures
must remain visible. Runtime undefined controls also check typeof, and live
exports check before/after, so their JSON arrays alone are insufficient.

The unchanged retained68-case observer and oracle commands are documented in
retained/REPLAY.md, retained/REPLAY-C04.md and REPLAY-C05.md. Final combined
observations are logs/retained-observe-final.ndjson. The historical one-leaf
undefined assertion and two void0 byte deltas remain explicitly qualified in
REVIEW-C06.md; do not silently weaken those historical checks. All other counts
and raw runtime outcomes must match their retained expectations.

The persistent standalone final root was populated by a copy of the real
freshly built CLI under a new owned XDG path, from a cwd without packages.
Recreate that root before invoking its materialized package through the same
unchanged launchers. The proof records and emitted modules are under
logs/standalone-final-*, logs/runtime-standalone-final.*,
logs/compile-standalone-final.* and observed-standalone-final/.

For browser replay, exact artifacts and pin-final.json are already archived.
The ESM builder is bundle-browser.lykn. The classic output is produced by the
unchanged native CLI's actual `lykn build --browser` from final/; verify artifact
hashes against pin-final.json/REVIEW-C06.md. Start the existing Lykn-authored
serve.mjs only in scratch, bound to127.0.0.1:8765 with read permission only for
scratch and loopback network permission. Root owns in-app browser use:

- browser-final.html?pin=final
- browser-classic-final.html?pin=final&classic=1

Both pages must display the full exact commit/tree and COMPLETE28 observations,
zero failed, with byte-identical result DOM text. Root's saved common output is
browser-iab-final.ndjson. The server is currently stopped.

The final source/build gates ran under explicit exclusive review lease on the
actual source worktree. Commands were the repository's make check, focused
five-file Deno suite, eight-file project-config lint/cached check, targeted
coldM6 with precreated LYKN_MACRO_DEPENDENCIES_EVIDENCE_DIR and make
bundle-size-check. They used explicit inherited DENO_DIR and scratch
npm_config_cache. Actual independent results are logs/*-final.* and m6-final/.

Do not rerun shared source builds without the current owner's lease. The review
already returned it to root at clean final HEAD/tree. Root's PI-07 closing,
retrospective and BS-08/BS-09 responsibilities remain separate from replaying
these passing implementation gates.
