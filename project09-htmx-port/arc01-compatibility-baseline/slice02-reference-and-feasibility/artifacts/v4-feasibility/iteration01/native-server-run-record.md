# Native fixture server run record

## Served candidate

Owned root: `/private/tmp/lykn-p09-v4-s02-cc.20261216/source-workspace`.

Real command, after compiler build:

```text
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --allow-net=127.0.0.1:8115 --allow-read=target/lykn/build/htmx-fixture/native-interop.js target/lykn/build/htmx-fixture/server.js
```

The first ordinary sandbox attempt returned exit 1. The tool returned:

```text
error: Uncaught (in promise) PermissionDenied: Operation not permitted (os error 1)
Deno.serve({ hostname: "127.0.0.1", port: port }, handleRequest);
     ^
    at listen (ext:deno_net/01_net.js:1:7011)
    at serveInner (ext:deno_http/00_serve.ts:1:16735)
    at Object.serve (ext:deno_http/00_serve.ts:1:15205)
    at file:///private/tmp/lykn-p09-v4-s02-cc.20261216/source-workspace/target/lykn/build/htmx-fixture/server.js:69:6
```

The exact same command and narrow permissions were approved by sandbox
escalation and started successfully. The tool returned `Listening on
http://127.0.0.1:8115/`; the active exec session is 28248.

Served source/generated identity is in
`native-served-freeze-manifest.sha256`. Do not mutate either served generated
file while the browser session is active.
