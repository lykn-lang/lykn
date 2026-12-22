# Retaining nested matching behavior

The earlier 31-source, 310-observation packet was unavailable. The
refreshed Lykn refs (including the S02 working and publication branches),
planning paths, local worktrees and temporary evidence did not yield
the complete original set. Keep its historical result separate. Recover
the packet from the original machine or agree on a replacement before
claiming full historical retention.

This comparison uses [28 sources](fixtures/) including 16 extracted from
promoted product tests, the earlier applied-result witness and additional
controls. The first extraction picked up another test's `source` and
placed an inline constructor outside the supported native form. Its
inputs and results remain under `attempt1` in [the archive](observations.tar.gz).
The corrected [driver](retain.lykn) scopes the extraction and tests
once-only evaluation with a local value.

| Input | Preserved | Outcome |
| --- | ---: | --- |
| Promoted `36da0b14` staged dist | 280/280 | [Reference](base-check.log) |
| Candidate `11a59fa8` build | 271/280 | [Nine native failures](build-check.log) |
| Candidate staged dist | 271/280 | [Same nine](current-check.log) |
| Candidate classic bundle | 56/56 | [Pass](classic-check.log) |

The two stages share the native CLI. Each compares 28 inputs × two
profiles × five routes against the same oracle. The oracle records
the historical applied-result rejection and inherited shadowed-match
behavior. See the [separate forward requirement](../matrix/README.md).
The native depth-32 frontier accepts the complete case and reports
the missing Cons for the gap. Both generated inputs and logs are archived.

## Isolation

The [original](fixtures/recursive.lykn) fails native check, checked emit
and stripped emit for frozen List. The [named tail](fixtures/recursive-named.lykn)
fails those routes under both profiles. Both programs should print 2.
In the [32-check comparison](isolation.log), both variants pass at
`36da0b14` and `725bccc4`. The first failing checkpoint is the native
frozen-wrapper repair `ade5f1bc`. The same three check failures remain
at `11a59fa8`. Replacing just the first body's call with its argument
restores acceptance throughout. [Independent review](../cdc/review.md)
also varies the later call. The branches are mutually exclusive.

## Reproduction

In a scratch copy, set `base` and `compiler` to absolute worktree roots
with release binaries and staged dist outputs. Use Deno 2.9.6. The
promoted CLI built here hashes to
`3beda2337eefbdaa5f989aa70151d320eaafa6fa7bf20ed4c260e04de6019822`.
Run the failing comparison commands individually.

```sh
mkdir -p target
git -C "$base" show 36da0b14:test/forms/parametric-type-construction.test.js > promoted.txt
cli="$compiler/target/release/lykn"
old="$base/target/release/lykn"
"$cli" compile compile-public.lykn -o target/compile-public.js
"$cli" compile retain.lykn -o target/retain.mjs
"$cli" compile classic.lykn -o target/classic.mjs
"$cli" compile compare.lykn -o target/compare.mjs
deno run --no-config --cached-only --allow-read=. --allow-write=. --allow-run="$old,$(command -v deno)" target/retain.mjs "$old" "$base/target/lykn/dist/project.json" base
deno run --no-config --cached-only --allow-read=. --allow-write=. --allow-run="$cli,$(command -v deno)" target/retain.mjs "$cli" "$compiler/project.json" build
deno run --no-config --cached-only --allow-read=. --allow-write=. --allow-run="$cli,$(command -v deno)" target/retain.mjs "$cli" "$compiler/target/lykn/dist/project.json" current
cat "$compiler/dist/lykn-browser.js" target/classic.mjs > target/bundle.js
deno run --no-config --allow-read=. --allow-write=target --allow-run="$(command -v deno)" target/bundle.js
cp target/classic-observations.json classic.json
deno run --no-config --allow-read=base.json target/compare.mjs base
deno run --no-config --allow-read=classic.json target/compare.mjs classic
deno run --no-config --allow-read=build.json target/compare.mjs build
deno run --no-config --allow-read=current.json target/compare.mjs current
```

For isolation, point `early` and `middle` at the release binaries for
`725bccc4` and `ade5f1bc`, respectively.

```sh
"$cli" compile isolate.lykn -o target/isolate.mjs
deno run --no-config --allow-read=fixtures --allow-write=. --allow-run="$old,$early,$middle,$cli" target/isolate.mjs "$old" "$early" "$middle" "$cli"
```
