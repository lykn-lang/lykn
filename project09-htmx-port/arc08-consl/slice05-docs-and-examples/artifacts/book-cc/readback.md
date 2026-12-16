# Book CC intake and readback

## Assignment identity and boundaries

Read the complete durable assignment `cc-prompt-iteration05.md`, sibling `slice-plan.md`, `ledger.md`, and `artifacts/book-batch-recipe.md` at planning worktree `/Users/oubiwann/lab/lykn/lang/.worktrees/planning/project09-htmx-port/arc08-consl/slice05-docs-and-examples`. The Book checkout is `/Users/oubiwann/lab/cnbb/lykn-project09-arc08-slice05`, branch `codex/project09-arc08-slice05-consl-docs`, HEAD `c76ab7102edd63fbdada648d5b9f1687f030c7dd`. Book `AGENTS.md` and language `AGENTS.md` were read in full. The Book checkout has exactly six unrelated dirty paths, all owned by the main CC: `src/part0/chapter1/1-installing.md`, `src/part0/chapter1/2-first-program.md`, `src/part6/chapter27/1-running-in-browser.md`, `src/part6/chapter27/2-dom-selection.md`, `src/part6/chapter27/4-events.md`, and `src/part7/chapter34/1-how-it-works.md`. Each of the sixteen assigned paths was clean in the initial status and was read in full (789 total source lines) before editing; their pre-edit SHA-256 values are recorded below.

## Required source and method inputs

At immutable language pin `946f61ab31b5a37150b95239f9683890fe0fdc3d`, read `skills/lykn/SKILL.md` sections `Before You Do Anything` (lines 34–79), `Document Selection Guide` (80–112), `Colon Syntax & Member Access` (418–437), and `Modules` (440–468); read all of `docs/guides/09-anti-patterns.md` and `docs/philosophy.md` (including its three principles). Required assigned-workflow sections of installed `collaboration-framework` and `testing` were read, including process-rigour, evidence-strength, and validation-gates guidance. The working rules retained are: exact path ownership, preserve original teaching boundaries and comments, direct one-call `consl:log` within distinct loops/callbacks/functions, maintain variadic key/value/index calls as a single call, and do not extract away the loop pedagogy. Each independent runnable fence using console receives one explicit `(import "@lykn/consl" consl)`; no star/namespace import, global injection, or fake logger. Paired emitted JavaScript is refreshed from actual CLI output or explicitly labeled abridged if it shows only a generator factory. This worker owns no index, commit, shared build, language source, or final acceptance.

## Concrete file/fence readback

The sixteen complete Book files were read in this order before edits: `src/part4/chapter18/3-object-methods.md`; `src/part4/chapter18/4-prototypes.md`; `src/part4/chapter19/5-iteration.md`; `src/part4/chapter21/1-iteration-protocol.md`; `src/part4/chapter21/4-genfn.md`; `src/part4/chapter22/1-map.md`; `src/part4/chapter22/2-set.md`; `src/part5/chapter24/6-lookaround.md`; `src/part5/chapter24/7-common-patterns.md`; `src/part5/chapter25/1-dates.md`; `src/part5/chapter25/2-json.md`; `src/part5/chapter26/1-what-is-proxy.md`; `src/part5/chapter26/2-traps.md`; `src/part5/chapter26/4-patterns.md`; `src/part8/chapter36/5-cli.md`; `src/part8/chapter37/6-server.md`.

Recipe readback: add imports to the object-entry/has-own fences, prototype fence, each independent iteration fence, iteration-protocol fence, each generator module fence, Map/Set iteration fences, combined lookaround and pattern fences, both date-formatting fences, JSON error-handling fence, proxy and trap fences, both reactive/logging-wrapper fences, CLI entrypoint fence, and server routing fence. Rename only console sites to `consl:*`; preserve native variadic call shape in entry/key-value/index logs and all loop, callback, trap, receiver, branch, async, I/O, and error boundaries. The two JavaScript displays in `4-genfn.md` currently omit their consumer loops, so either refresh via the actual compiler and include complete consumer output or label each displayed fragment as abridged generator-factory output. The paired JS display in `1-what-is-proxy.md` must match the actual default-import/helper emitted form.

## Pre-edit SHA-256, in assignment order

```
8700e2f9dd31c2eab5734af553e615275982783e24314b324f8962e41b28d24b  src/part4/chapter18/3-object-methods.md
71a11ef8456786311176a57e3e5723bd5f3f9fbb5b5f04342671bc64f293befe  src/part4/chapter18/4-prototypes.md
6afe9900892e908cbb003470e85bd03f2049d697d7e0098de29195567388050d  src/part4/chapter19/5-iteration.md
aeb38caaa15b8f6032898efe2f7f1e8df23822c04b617634d035d2e581f03314  src/part4/chapter21/1-iteration-protocol.md
f7d5290e23d410e6b57c09e96ceed7585c0fdbc862861b9fc2e680b6d3929df7  src/part4/chapter21/4-genfn.md
c7035b1a5e1f30cfe275c9a815f591c073498a948ec4dc666d6b8ecc7823f3be  src/part4/chapter22/1-map.md
e5eeb2eeb2937b2fd100937c5b2936338c737b05905f0412a6f84513c61144a5  src/part4/chapter22/2-set.md
6f3545f8e14c426699a7617590c23082f494ddcf61d5052a1dcfd7c8ed7581a0  src/part5/chapter24/6-lookaround.md
756d29b4c6e1fab3dcff02f9eb9040543b6cca2d8f846bc3ab0b029edeee8f6f  src/part5/chapter24/7-common-patterns.md
5fd7f3176146dfad0b3c43564f114b8712f8d717ff14937080ef5582e3b3e3c9  src/part5/chapter25/1-dates.md
3a895535085733ee944123f2a73b87ee445566b95f1526b28fb26dcef5890d3c  src/part5/chapter25/2-json.md
349ba72e04837ba3c58239b5b1b9094ef699effbfc333d837359df48c219cb26  src/part5/chapter26/1-what-is-proxy.md
fff538af8d8826eeb71a28d7544e7ad31d8e0d9f5a4977093c00a0bae54d9fbe  src/part5/chapter26/2-traps.md
082c51e0b6684ba100bb825cf3e05cdf44820f8c2a5fcd20844e153fbfcc5db1  src/part5/chapter26/4-patterns.md
cd3c22c4babcba11fcaaaadd78c05dc61f7665f289855826bd57fe9193eb3c9d  src/part8/chapter36/5-cli.md
6329d934cd899a997d96bee04d482a5d545b9607bed153bdab113215434b6e27  src/part8/chapter37/6-server.md
```

## Focused verification route and limitations

Use an owned `/private/tmp` working directory; invoke only the actual already-built CLI `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc08-slice05/bin/lykn`, with PATH prefixed by `/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime`. Verify the actual missing-local-`project.json` fallback route on an early owned fence, then run the actual CLI `lykn test --docs <absolute-owned-file> --fence lisp` across all sixteen, capturing complete output. Do not run from either shared checkout. No standalone examples will be run by injecting globals; any standalone run must be a real module with a copied staged `consl` root and metadata-derived map. Compile-only results do not prove runtime, full Book build, rendering, package installation, or final acceptance. Producer results remain attested for the separate reviewer to replay.
