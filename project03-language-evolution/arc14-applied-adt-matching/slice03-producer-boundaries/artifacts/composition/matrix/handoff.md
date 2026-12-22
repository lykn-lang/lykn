# S03 iteration 08 · composition replay

The primary matrix has 23 sources, two producer profiles and six routes.
Build and dist each passed the 276-row verifier, including the same 46
classic-bundle observations. Each run has 132 compile rejections, 22
successful native checks, 19 expected runtime errors and 103 successful
executions. These are observed outcomes. A green verifier includes recorded
limitations and does not establish acceptance of the typed Result match join.

## Findings

- The direct typed Result match join rejects on every route. Native reports
  `typed bind expects Result<:number, :string>, but its initializer has no checked construction evidence`.
  Public, browser and classic report that the typed bind requires a direct
  constructor call or a proven local value. The conflict fixture fails at
  the same gate, so the intended conflicting arm is unverified. Binding the
  two results first also fails at the match initializer. The separate
  conditional join prints `7 missing` on every route. The direct wrong-sink
  control rejects at the numeric use with a string payload.
- A failed mutating guard reads `changed` for the ordinary Option and
  `7` for frozen Option. With Box selected, its child remains writable and
  both profiles read `changed`. The typed child use after the failed guard
  rejects on every route. The retained ordinary Option guard also rejects
  the typed use in v1 and returns 7 in v2.
- The shared child opaque callback under frozen Box is rejected by native
  checking. Public, browser and classic accept it and the emitted numeric
  argument assertion throws. The independent-child control prints 7 on
  JavaScript routes. Native rejects its typed argument conservatively.
- Native v1 retains the guarded-formal proof limitation. The wrong-sink
  control can compile and throw in checked output, or print 7 stripped.
  Native v2 rejects the wrong payload. The JavaScript routes compile and
  throw in both profiles. These observations are not static rejection.
- Monomorphic conditional patterns, authentic versus copied fallback,
  known-positive and direct-pure controls pass. Stale applied argument and
  nested unproved controls reject. Dynamic guard reads are independent of
  typed consumers.

## Evidence and limits

`verify.lykn` checks unique identities, exact exit codes, exact runtime
stdout, empty successful runtime stderr, exact runtime error first lines,
and exact first compiler diagnostic messages after removing source
locations. It checks known native emission warnings separately. Full
diagnostics and stacks remain in the JSON observations. Additional
diagnostics and stack frames are retained without asserting their complete
text. Native successful check messages are checked for the file and status
format. `compare.lykn` compares 52 successful Public/browser generated
files byte for byte across build and dist, plus their diagnostic and runtime
observations.

- `target/build-observations.json` and `target/observations.json` retain
  the primary build and dist results. `target/classic-observations.json`
  retains classic results. `build-verify.log`, `dist-verify-final.log`,
  `verify.log`, `compare.log` and `counts.log` retain summaries.
- Three retained Slice 02 sources are the opaque failed guard and the two
  guarded-formal controls. The original complete 31-input replay was
  unavailable to this lane. Other primary cases are retained Slice 03
  witnesses or newly authored controls. They do not replace historical
  Slice 02 observations.
- Six additional representative nested, product and recursive fixtures
  were adapted from `test/forms/parametric-type-construction.test.js`.
  Their 29-case runs are supplemental, with raw results in
  `target/supplemental-{build,dist,classic}-29.json` and logs
  `build-replay-29.log`, `dist-replay-29.log`, `classic-29.log`.
  They were observed without a separate oracle verifier. They are excluded
  from the primary denominator.
- Initial replay used a wrong config path and unsupported v2 `-o`.
  Initial Result examples omitted the local owner or used an unsupported
  function body. The corrected examples expose the remaining join limit.
  Intermediate logs, source snapshots and failed verifier attempts remain
  in this directory. A verifier draft used unsupported regex syntax and
  produced invalid JavaScript. The final verifier removes that syntax.
- No compiler edits, shared builds, commits or publication. The classic
  bundle ran under Deno, without browser UI navigation.

## Reproduction

Run from the assigned compiler worktree. The coordinator supplies the
existing release executable, build, dist and classic bundle. Use Deno
2.9.6 and the original cache. Keep the scratch directory and its evidence
when replaying. Commands below write only inside the matrix directory.

```sh
R="$PWD"
M="$R/target/iteration08/matrix"
N="$R/target/release/lykn"
export DENO_DIR="${DENO_DIR:-$HOME/Library/Caches/deno}"
export XDG_CACHE_HOME="$M/cache"
cd "$M"
mkdir -p target/build-generated
"$N" compile fixtures/compile-public.lykn -o target/compile-public.js
"$N" compile build-config.lykn -o target/build-config.js
deno run --no-config --allow-write=target target/build-config.js "$R"
"$N" compile replay.lykn -o target/replay.js
"$N" compile classic.lykn -o target/classic-driver.js
"$N" compile verify.lykn -o target/verify.js
"$N" compile compare.lykn -o target/compare.js
deno run --no-config --cached-only --allow-read=. --allow-write=target \
  --allow-run="$(command -v deno),$N" target/replay.js "$N" "$M/target/build-config.json"
cp target/observations.json target/build-observations.json
cp target/*-public.mjs target/*-browser.mjs target/build-generated/
deno run --no-config --cached-only --allow-read=. --allow-write=target \
  --allow-run="$(command -v deno),$N" target/replay.js "$N" "$R/target/lykn/dist/project.json"
cat "$R/dist/lykn-browser.js" target/classic-driver.js > target/classic-combined.js
deno run --no-config --no-lock --cached-only --allow-read=. --allow-write=target \
  --allow-run="$(command -v deno)" target/classic-combined.js
deno run --no-config --cached-only --allow-read=target target/verify.js
deno run --no-config --allow-read=target target/compare.js
```

Compiler HEAD `11a59fa83cea03d60e07dd8558fad03ae348f8cf`.
Release executable SHA-256
`6ac67cc960b3dba210a64f5b0e0b863b320b65fd41d402365beeb53f35e80646`.
Build and dist expander SHA-256
`a51a411403ff599cd4ece58e8e111c55c7c294bf3facdd15f11e0667941bc106`.
Classic bundle SHA-256
`6473712fa639fc573f1b978ac846069accf22d66f28c1610bfb1d260eae2d05a`.
