# S04 final exact-source gate

2026-12-18. Actual final `make check` completed with numeric exit 0 from owned
exec session 21029. Source HEAD `2ab251bfe6dae0bb24b2401edfd5d96bd8cf1b76`,
tree `63458c19e69209ab53d9730fe287a49d91c9ceff`, clean before and after. This
includes the final reviewed two-doc prose and all previously frozen product/
fixture source. No source change occurred during the recipe.

Cwd was the assigned `codex/project09-arc09-core` worktree:
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`.
Actual command:

```text
env PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s03-cc/deno-dir ESBUILD_BINARY_PATH=/private/tmp/lykn-p09-s03-cc/deno-dir/dl/esbuild-0.25.5-1/esbuild-darwin-arm64 make check > /private/tmp/lykn-p09-s04-make-2ab2/stdout.log 2> /private/tmp/lykn-p09-s04-make-2ab2/stderr.log
```

The recipe ran the committed citation check, build, source lint, Cargo and
JS/Lykn tests and documentation tests. It reported 1,784 tests (94 steps),
0 failures, 486 doc examples, 0 failures and 15 doc skips. The skip count
appears on stderr line 211. The complete stderr file is 18,007 bytes of
recipe/compiler/test output. The citation check passed 64 documents with
601 historical census entries accepted
by the existing repository mechanism. No census was changed. Full logs retain
all diagnostics. The documentation suite is included and was not run separately.

Both Cargo.lock and deno.lock compare byte-identical with their saved preimages.
The pinned release compiler remains
ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5.
The pre-gate record includes exact Deno/esbuild/lock hashes. Post-status is an
empty file. Product `8ed`, served module graph, true IIFE and all native source
inputs remain unchanged by the two documentation commits.

`make-2ab2-evidence.tar.gz` SHA256
5a2320f66c1a388196b93813594111f1e83aa5d00fc148f3324c92ac76dbc51c
retains the original gate directory with source identities, pre/post status,
pre-lock copies, pins and actual stdout/stderr. stdout SHA256
51e2f0d1efeca1041a94083e3fd0eb06354202902c7a4216310c5d5ca08facae.
stderr SHA256
93f4516068c44aa9120d29f1ebcaa6cf491e3a19d106d57fa47fbf03cbef60a9.

Earlier exact82 and cf3b full gates remain their own historical successful
inputs. This final receipt establishes the required final source/docs bar.
Whole-row acceptance and local ledger close are the distinct review steps.
