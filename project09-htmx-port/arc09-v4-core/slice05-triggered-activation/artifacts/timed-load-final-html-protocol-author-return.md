# Committed-HTML backend protocol follow-up

This is a validation-only companion to the unchanged author receipt at
`/private/tmp/lykn-p09-s05-timed-cc16/author-return.md` (SHA-256
`0225985dee898e8212d407141477b8e2a6b169b7be9fa5acd14ad6ea8888e888`). No
source was edited. The committed tree is `3c1bd9c1d904c55d940bf955ea144652cb0ca9f4`,
branch `codex/project09-arc09-core`.

## Frozen inputs

The run used the committed HTML SHA-256
`e9a79d595da2de789989ed04660386be1d804a6d7d53f323e0f5eda7a8d8d566`. The
earlier successful backend run had used the precommit HTML snapshot beginning
`ac73213b`; the parent identified the only delta as the cleanup-statement
`hx-on` addition of the actual `tt-statement-diagnostic` after its dataset
assignment. The earlier unchanged-input applicability claim is superseded by
this run.

The following pre/post lists compare byte-for-byte (their `cmp` exited 0):

```text
80c6c193a7e3681b22ac297a5a7fde90f88cc9b976ea0e02ae16837675bc5ab7  fixture/trigger-timed-server.lykn
4c017c4fecd4f3e5422a46be38bf576119471f9c7c7abe128c96535edb0c58d9  fixture/trigger-timed-protocol.lykn
e9a79d595da2de789989ed04660386be1d804a6d7d53f323e0f5eda7a8d8d566  fixture/trigger-timed-index.html
78c5acb8703c7ff1f8f36d7fe19b43abde282b36a225d03ac7558cfa83e16487  target/lykn/build/htmx-v4-host/trigger-timed-server.js
c495689cb97820f96603b99bd954d2cc940c4c4b55a70b6cc2ef82b863528aed  target/lykn/build/htmx-v4-host/trigger-timed-protocol.js
ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554  target/lykn/build/htmx-v4-host/controls-reader.js
```

These exact records are retained in `inputs-pre.sha256` and
`inputs-post.sha256`. Deno was the pinned recovered binary
`/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno`, SHA-256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.

## Runs and outcome

The first fresh server process was PID 74901, foreground exec session 88965.
Before any protocol request, one mistaken passive probe to
`/trigger-timed/health` returned 404. That attempt is preserved in
`baseline-health.{status,headers,body,stderr}`. It was stopped with Ctrl-C
(observed exec exit 130); a same-boundary `lsof` showed no listener (exit 1,
no output). No protocol was sent to that process.

The final server used foreground exec session 81887 and actual PID 75276. Its
exact cwd was
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host`.
It was launched as:

```text
env PATH=/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s05-timed-cc16/backend-final-html/server-cache-02 /private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno run --allow-net=127.0.0.1:8180 --allow-read="/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/fixture/trigger-timed-index.html,/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-server.js,/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-prelude.js,/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/controls-reader.js,/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-host.js,/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-upstream-esm-entry.js,/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-candidate-esm-entry.js,/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-classic-entry.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/upstream/htmx.esm.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/upstream/htmx.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/candidate/mod.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/candidate/runtime.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/candidate/v4-runtime.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/candidate/v4-triggers.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/candidate/v4-hcon.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/candidate/v4-request-queue.js,/private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/classic.js" target/lykn/build/htmx-v4-host/trigger-timed-server.js 8180 /private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/upstream /private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/candidate /private/tmp/lykn-p09-s05-ordinary-root09.4VqLGHBp/classic.js
```

The first correct passive `/health` returned HTTP 200 and all counters zero.
The unchanged protocol entry was then run from the same cwd with a fresh
client cache and only loopback, its two actual module reads, and the existing
fixed result-file write granted:

```text
env PATH=/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s05-timed-cc16/backend-final-html/client-cache /private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno run --allow-net=127.0.0.1:8180 --allow-read="/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-protocol.js,/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host/target/lykn/build/htmx-v4-host/controls-reader.js" --allow-write=/private/tmp/lykn-p09-s05-timed-cc16/protocol-results.json target/lykn/build/htmx-v4-host/trigger-timed-protocol.js http://127.0.0.1:8180
```

Observed protocol command exit was 0. Direct captures are `client.stdout` and
`client.stderr` (stderr empty). The output preserves nine negative app cases,
each status 422. The results file was written again and exactly matches the
preserved prior file: both are 2,383 bytes, SHA-256
`02a72f0cb680d596bb303d1bf7094c0fcadc03e6bf445ec26a811445000812ef`. It
contains 14 ordinary cases and the same case vectors, totaling 29 planned
positive apps and 29 normal arrivals, plus the held failure-retirement probe
(42 attempts and 30 arrivals cumulatively).

Final health and full receipts were issued concurrently after the client.
The captured health response was HTTP 200 with
`{"attempts":42,"arrivals":30,"controls":49,"runs":16}`. The archive
response was HTTP 200, 47,460 bytes, SHA-256
`ea3823fb1db96bb8eee38037dbaf0ab242605a3cdb34141b8e53a4fc32cf094a`.
Source inspection confirms `/trigger-timed/receipts` increments the controls
counter before returning the archive. Since the health capture raced that
request, the health response is explicitly a post-observation count and is
not presented as the protocol's end vector. The protocol's own exit 0
establishes its internal final health assertion passed before these external
captures. No claim is made that the captured health is the exact pre-archive
48-controls state.

After captures, the owned server session was stopped with Ctrl-C (exec exit
130). A same-boundary `lsof -nP -iTCP:8180 -sTCP:LISTEN` returned exit 1 with
no output, confirming no listener remained. Session output is in
`server02.stdout` and `server02.stderr`.
