# Book CC producer result

## Work returned

Producer work is complete and attested. The only source paths edited are the sixteen authorized files below, all in Book worktree `/Users/oubiwann/lab/cnbb/lykn-project09-arc08-slice05`, branch `codex/project09-arc08-slice05-consl-docs`, based on `c76ab7102edd63fbdada648d5b9f1687f030c7dd`. The six unrelated pre-existing main-CC edits remain present. No index, commit, shared build, source language file, or config was changed. Diff summary: 16 files changed, 85 insertions, 39 deletions; `git diff --check` exited 0.

Each affected independent runnable Lykn fence has one explicit `(import "@lykn/consl" consl)`; ordinary calls now use `consl:log`/`consl:error`. Loop, generator, callback, trap, receiver, branch, variadic argument, and evaluation boundaries remain intact. The Map entry and indexed loop calls preserve their multi-argument native call shape. JavaScript displays in the generator chapter and proxy chapter were compared with actual emitted code from the exact real CLI. The generator JavaScript includes its consumer loops and typed guard output.

## Focused CLI verification

Used the actual CLI at `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc08-slice05/bin/lykn` with PATH prefixed by `/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime`, with cwd `/private/tmp/lykn-book-cc-iteration05`. The actual CLI doctest route was first exercised on an owned file from a cwd without a local `project.json`: 6 blocks passed. Then the actual repeatable-`--docs` command ran all sixteen assigned files, 45 blocks passed, 0 failed, 0 skipped, exit 0. Complete transcript: `artifacts/book-cc/doctest-final.log`.

The doctest route is compile-oriented and goes through the CLI's documented missing-local-project fallback; it is not runtime acceptance for static ESM imports. Standalone runtime execution was not attempted. The only standalone Lykn inputs were actual snippet copies in `/private/tmp` used with `lykn compile` to inspect compiler output. Exact outputs, including unused-binding warnings, are in `proxy-compile.log`, `genfn-zero-compile.log`, and `genfn-range-compile.log`. The emitted JS matches the refreshed Book displays. These checks do not establish full-book build, rendered output, actual runtime behavior against an installed package, or independent acceptance; the assigned reviewer must replay those gates.

## Exact owned file set and final SHA-256

```
6ed4bfbe13c67d7466498571013af687dea2343f7d7a7b4560d9f5e4432fe4c9  src/part4/chapter18/3-object-methods.md
86d0e2a3b56db494aa93788f219a73aec143460be9dfe213d9e5d2911664fca2  src/part4/chapter18/4-prototypes.md
8793aee4ac88b38a793a6bcdb130dd07dc703e82c0a782f20310731865dc2c1a  src/part4/chapter19/5-iteration.md
5d7a883285fe715066f5c9807e5cd6c4fd8bbf4d72cabe15b7df5f95b5fac59e  src/part4/chapter21/1-iteration-protocol.md
ed5d3efcbfd43ab1b0c33689be92f16470c182561452145cecb79813b5fad0b2  src/part4/chapter21/4-genfn.md
3592f8b8939203b9b0ddd9e183787d61f559b79da7a15c1ab8e71aa34581bb1b  src/part4/chapter22/1-map.md
11e002d385e31143b1e580d95facd206ac7d3b6c54e7f2bbc604e972a9912dde  src/part4/chapter22/2-set.md
3805e9c23bf671fe2662cbccb08f598b77a7ee126a3d636bc585dd639b6874c5  src/part5/chapter24/6-lookaround.md
798458840778160291d89a7c863728a8378c29f380b2ac4ba9c3f4359cf2b3bf  src/part5/chapter24/7-common-patterns.md
6ecdb65969d568b7cbbcf1e9016b3a61718bc59574d7ceb1563b28825538ae93  src/part5/chapter25/1-dates.md
5cc49d188aa3f73d76b0a78e141197f93238c9c325a89dc122e264b461606663  src/part5/chapter25/2-json.md
6ea32aae1c0096f066ec3974245d5f669dfc32bed0b18d21bec44fd8e4dce3f8  src/part5/chapter26/1-what-is-proxy.md
97f2175da6f4b5a49686aafc9a042dde65cf7dd9e049d4e6cdcb7299ad318baf  src/part5/chapter26/2-traps.md
1ee756438ac022fafe76d881a66d69cc752b53441d61c9c41b27f5c09076892b  src/part5/chapter26/4-patterns.md
0411b05ed500848573681c03c67af16d9031f2417e872e3ee8b92133422a5c76  src/part8/chapter36/5-cli.md
c486e7632a3304fd3fb794df7f7d4f027ef9ed5f2a1b484069f44279b67e5783  src/part8/chapter37/6-server.md
```

Ownership is returned to the main CC for Book consolidation and full build. These are producer attestations, not independent acceptance.
