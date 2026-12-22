# Composition checks

[CC handoff](handoff.md) documents the observations and limits.
Extract `cc-attempts.tar.gz` separately for the original runs, including
the comparison driver, the 52 identical Public/browser outputs check
and the supplemental 29-case run. Only the 23 cases enumerated by
`replay.lykn` count. The helper and exploratory direct throw are excluded.

`comparison.tar.gz` contains the coordinator's repeat. Each stage has
230 records (23 sources × two profiles × five routes). Both use the
same 46 classic records. Baseline has five routes only. The descriptive
verifier reproduces every expected current outcome, including errors.
The separate [acceptance check](accept.lykn) requires both correctly
typed match results, a localized error for the conflicting arm and a
successful conditional control. Only the 12 conditional rows pass.
[Build](accept-build.log) and [dist](accept-dist.log) each fail 24/36.

To verify captured results, extract `comparison.tar.gz` into a scratch
copy and compile the two verifiers below. The initial archive omitted
`target/cases.json` and stopped before verification. The corrected
archive includes it. Copy `classic.json` to `target/classic-observations.json`
and the desired stage JSON to `target/observations.json`. Running
`verify.mjs` and the corresponding `accept.mjs` command from that
directory reproduced both stage summaries and failure lists.

## Replay

Use a scratch copy of this directory, with `compiler` set to the absolute
candidate root after staging both packages and building the pinned
classic bundle. Use Deno 2.9.6 with a populated cache. For capture of
baseline records substitute the promoted CLI and dist configuration
in the replay command, saving observations as base.json.

```sh
cli="$compiler/target/release/lykn"
mkdir -p target
"$cli" compile fixtures/compile-public.lykn -o target/compile-public.js
"$cli" compile replay.lykn -o target/replay.mjs
"$cli" compile classic.lykn -o target/classic.mjs
"$cli" compile verify.lykn -o target/verify.mjs
"$cli" compile accept.lykn -o target/accept.mjs
cat "$compiler/dist/lykn-browser.js" target/classic.mjs > target/bundle.js
deno run --no-config --allow-read=. --allow-write=target --allow-run="$(command -v deno)" target/bundle.js
cp target/classic-observations.json classic.json
deno run --no-config --allow-read=. --allow-write=target --allow-run="$cli,$(command -v deno)" target/replay.mjs "$cli" "$compiler/project.json"
cp target/observations.json build.json
deno run --no-config --allow-read=target target/verify.mjs
deno run --no-config --allow-read=. --allow-write=target --allow-run="$cli,$(command -v deno)" target/replay.mjs "$cli" "$compiler/target/lykn/dist/project.json"
cp target/observations.json dist.json
deno run --no-config --allow-read=target target/verify.mjs
```

Run each separately. Exit 1 is the recorded failure on this candidate.

```sh
deno run --no-config --allow-read=. target/accept.mjs build
deno run --no-config --allow-read=. target/accept.mjs dist
```
