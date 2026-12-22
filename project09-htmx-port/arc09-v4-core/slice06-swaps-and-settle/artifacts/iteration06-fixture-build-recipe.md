# Literal response-fixture build recipe

This corrects the execution recipe and adds no validation gate. Run from exactly:

`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host`

Use the known narrow target-write escalation. The successful iteration06 command
was the absolute source CLI below, with stdout/stderr redirected to
`checks/example-build-04.{stdout,stderr}`:

```sh
"/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn" build
```

The original native completion event records process83893, exact example cwd,
exit0. File `checks/example-build-04-original-native-event.jsonl` SHA256
f418c1b96ffbd20f589119b0f1d4cf92ea475a622b61962f02e2c033681946e9
preserves that event. Its stderr contains exactly:

```text
@lykn/htmx-v4-host built in target/lykn/build/htmx-v4-host/
```

The output directory is relative to the example cwd above. A successful build
from the repository root builds workspace packages and supplies no fresh
response-fixture evidence. The `fixture/` directory is not a project root.

For reuse, keep that exact cwd and absolute CLI, explicitly put the pinned
Deno directory on PATH, and use a task-owned DENO_DIR. Confirm the built-package
line and hash the actual example output before invoking Deno on it. At pair02,
host source SHA is b2889b7e717a8209dbcf9076aa7745d96bde0c39692bfadb428c6cf81fd2482a
and host output SHA is84563fc195adb3931e49a56df85b58b49fd91f54eb7ba770e15cbc45ca39ec85.
Future source changes receive their own frozen expected hash.

```sh
env PATH=/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ:/usr/bin:/bin:/usr/sbin:/sbin DENO_DIR=/private/tmp/lykn-p09-s06-cc06/deno-cache "/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn" build
shasum -a 256 target/lykn/build/htmx-v4-host/response-host.js
```

The real current emitted check also used the example cwd:

```sh
env DENO_DIR=/private/tmp/lykn-p09-s06-cc06/deno-cache /private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno check target/lykn/build/htmx-v4-host/response-host.js target/lykn/build/htmx-v4-host/response-server.js target/lykn/build/htmx-v4-host/response-protocol.js
```

Original process34998 exited0. Its event is preserved separately at
`checks/emitted-check-03-original-native-event.jsonl`. The preceding workspace-
only build, stale fixture check, missing-project fixture-cwd attempt and aborted
pre-dispatch call remain historical attempts. They supply no current fixture
build claim. No generated output was edited.
