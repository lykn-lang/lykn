# Schema correction01 verification

The exact clean source candidate is
`5af89fb9c8992387bec22dce57b3f70981d519ea`, tree
`8494919c565857d0aecac9c05b8d0f04c1605399`. Compared with the
independently reviewed `e35321d0` candidate, only
`docs/guides/18-named-options.md` changed. The guide describes future
filesystem library composition without citing an absent package path.
The corrected guide SHA-256 is
`a4fb672e8ac749311aa9d8f748a86a12187f0f34fadeb1c17527141508ecaf8b`.
The [19-path inventory](correction01-source-sha256.txt) matches the
committed source and has SHA-256
`924d350d2d8da98758089babd0097bec3c858cf66af784bc0dddc7968bcd3cb3`.

## Results

- [Cited-path gate](correction01/p15-s02-correction01-cited-paths.log)
  exited 0 for 65 documents, with 601 historical citations accepted
  by the existing census.
- [Full offline canonical gate](correction01/p15-s02-correction01-make-check.log)
  exited 0. The Lykn suite passed 1809 tests across 117 steps and
  documentation passed 491 tests.
- [Pinned ordinary build](correction01/p15-s02-correction01-build.log)
  and [targeted schema harness](correction01/p15-s02-correction01-harness.log)
  exited 0. The [cold proof](correction01/cold-fixture-proof.tar.gz)
  retains workspace `d9ca945e-d203-47a8-a7c7-05213714ccf7`,
  with 5 positive macro invocations, 4 compiled runtime paths and
  25 rejected cases per backend.
- All [receipt hashes](correction01-sha256.txt) and source hashes
  matched. The source worktree remained clean after the gates.

The earlier [CC evidence](cc-results.md) and its failed attempts remain
unchanged. The correction changes no parser, fixture, compiler or
producer source. Independent Sol disposition remains pending.

## Replay

```sh
CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check-cited-paths
CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check
"$COMPILER" build
"$COMPILER" run --no-prompt --cached-only --allow-read --allow-write --allow-run \
  tools/named-options-test.lykn -- \
  "$COMPILER" "$COMPILER_SHA256" "$ESBUILD" "$ESBUILD_SHA256"
```

Use the pinned compiler and esbuild identities in [the original
CC evidence](cc-results.md). The host was darwin/arm64.
