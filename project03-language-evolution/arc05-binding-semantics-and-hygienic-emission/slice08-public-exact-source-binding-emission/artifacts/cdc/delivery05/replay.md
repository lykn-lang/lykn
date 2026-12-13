# Independent S08 delivery replay

Read REVIEW-C05.md first for exact pin, five blockers and interpretation.
PREPARATION.md records the baseline controls and preparation attempts.

The packet excludes dependency caches, native executables and the persistent
standalone XDG payload. Recreate a scratch-only offline cache from the existing
approved dependency cache and copy a built Lykn CLI to `./lykn`. Never run these
scratch commands from the source checkout. All authored launchers have matching
Lykn sources; frozen retained launchers come from the accepted c04 packet.

Use the existing candidate and baseline archives or recreate candidate packages
from exact commit2c09b1448e5cc595c50b49862303657eff1a0e9e. Every helper takes the
actual package root explicitly. Example:

```sh
export DENO_DIR="$PWD/deno"
deno run --cached-only --no-prompt --deny-net --config baseline/project.json \
  --allow-read="$PWD" --allow-write="$PWD/observed-candidate" \
  activation-replay.mjs ./candidate/packages/lang "$PWD/observed-candidate" \
  fixtures/lexical.lykn fixtures/writer-head-call.lykn fixtures/live-export.lykn \
  fixtures/generated-undefined.lykn fixtures/private-invocation.lykn \
  fixtures/prototype-call.lykn fixtures/proto-shorthand.lykn \
  fixtures/protected-class-default.lykn fixtures/protected-switch-local.lykn \
  fixtures/dotted-chain.lykn fixtures/colon-chain.lykn fixtures/catch-shorthand.lykn
```

The driver saves code but does not execute it. Run only the selected safe
runtime modules with `runtime-activation.mjs`. Never execute a protected-write
fixture. Its function/method must remain uncalled, including locally bound
protected-root controls. Only `.lyk` fixtures are raw-mode language oracles;
raw-mode surface programs intentionally show the unexpanded physical writer.

```sh
deno run --cached-only --no-prompt --deny-net --config baseline/project.json \
  --allow-read="$PWD" runtime-activation.mjs \
  "$PWD/observed-candidate/lexical.lykn.memory.mjs" \
  "$PWD/observed-candidate/lexical.lykn.plain.mjs"
deno run --cached-only --no-prompt --deny-net --config baseline/project.json \
  --allow-read="$PWD" --allow-write="$PWD/observed-candidate" \
  identity-replay.mjs ./candidate/packages/lang "$PWD/observed-candidate"
deno run --cached-only --no-prompt --deny-net --config baseline/project.json \
  --allow-read="$PWD" cons-replay.mjs ./candidate/packages/lang
deno run --cached-only --no-prompt --deny-net --config baseline/project.json \
  --allow-read="$PWD" --allow-write="$PWD/observed-candidate" \
  fragment-replay.mjs ./candidate/packages/lang "$PWD/observed-candidate"
deno run --cached-only --no-prompt --deny-net --config baseline/project.json \
  --allow-read="$PWD" --allow-write="$PWD/observed-candidate" \
  reentrant-replay.mjs ./candidate/packages/lang "$PWD/observed-candidate"
```

The retained observer and assertion commands are unchanged from retained/REPLAY.md
and retained/REPLAY-C04.md. The new combined observation contains all68 cases;
each retained oracle file can consume that one file. Expected original count
is108/109 because void0 deliberately removes an unattributed undefined leaf;
all other retained counts are unchanged. The two raw byte deltas must remain
exactly the defended void0 corrections, not arbitrary transport differences.

Browser artifacts are already frozen in the packet. To rebuild the ESM bundle,
compile bundle-browser.lykn and run its generated launcher with candidate as
argument, cached dependencies, scratch write/read permissions, environment
access needed by esbuild's child process and the exact cached esbuild binary
execution permission. To rebuild the actual classic output, use the unmodified
built CLI's `lykn build --browser` from candidate/. The real native product
command generates candidate/dist/lykn-browser.js and its dev counterpart.

Start the Lykn-authored local server from scratch with read permission at scratch
and network permission only127.0.0.1:8765. Root owns actual in-app browser use.
Use browser.html?pin=candidate for the ESM bundle and
browser-classic-candidate.html?pin=candidate&classic=1 for window.lykn.compile.
Both candidate pages produce COMPLETE candidate15 observations, with fourteen
expected passes and the saved Cons admission failure. The baseline pages use
pin=baseline and the corresponding classic-baseline filename.

Source/build gates were independently executed on the real assigned checkout,
under exclusive review lease, with explicit inherited DENO_DIR and scratch
npm_config_cache. The full command is make check. ColdM6 is:

```sh
LYKN_MACRO_DEPENDENCIES_EVIDENCE_DIR=/ABSOLUTE/PRECREATED/EVIDENCE \
  cargo test -p lykn-cli --test macro_dependencies \
  m6_embedded_compiler_payload_matches_canonical_and_runs_from_cold_cache \
  -- --exact --nocapture
make bundle-size-check
```

Do not run source builds until the current source/build owner hands over its
lease. This packet's source/build lease has already returned to root at the
clean immutable candidate pin. Further replay of its archived files is scratch
work and must not alter that owner's checkout.
