# Real stalled body and affected client-cleanup replay

2026-12-17. Author/operator of these native checks: auxiliary fixture CC
`/root/htmx_v4_cdc/v4_a09_s02_fixture_cc`, explicitly GPT-6 Luna/high.
CDC independently checked retained files/manifests and copied the archive;
CDC did not rerun HTTP, and this is not a CRC acceptance verdict.

[Archive](fixture-checkpoint02.tar.gz), SHA-256
`3c12a1fe9ba3f55785e31c27d9ea997615231ab2255e7316ca8ba9c31256e729`.
The native `tar` archive contains two distinct frozen source/output roots and
the six actual stdout/stderr/raw-receipt files below. Canonical copy `cmp`
exited0. Both final20-entry manifests passed native `shasum -a 256 -c` after
the runs, independently checked by CDC;20 means six owned fixture sources,
four support mode entries, two configs and eight generated JS files.

## First run: server cleanup observed, client lifetime failed

Root `frozen-held-partial-pretest/`, final pre-run manifest SHA
`d0742b2e95464a8c46971552242894a53fb2d17f66d69125d685931b32324976`.
The helper replaced earlier unexecuted manifest versions0156438d/1052606 while
correcting the nested target layout and syncing the timed protocol source.
Those intermediate manifest bytes were not retained. They were replaced before
the actual run; do not call them the executed freeze. The final d074 manifest
and its source/output files survived the actual run and check.

The native client sent a real Fetch POST with a native ReadableStream containing
the binary prefix `00 C3 A9 FF` and deliberately left its body open. The actual
loopback server used the same compiled bounded byte reader as multipart, with
a five-second deadline. Probe `a83ad7ed-89b2-41c6-a673-c1998e8f3344` observed
HTTP408 after5005ms with no client wire error. Server diagnostics recorded actual
`TimeoutError`, `readerCancelSettled:true` only after the native awaited cancel,
`readerReleased:true` after `releaseLock`, actual `request.body.locked:false`,
and `cleanupErrors:[]`.

The checker printed ten passing assertions (the earlier nine controls plus this
held case), but stayed alive for more than60 seconds because its own upload
stream remained open. Client session75538 was interrupted and actually exited
130; it did not exit0. Server session54063 then exited130 after Ctrl-C; the
helper observed loopback8139 free. The printed pass line is not a process pass.
The server cleanup observations retain their actual scope despite this client
lifetime failure.

## Affected-only replay

The helper retained the native upload controller and closed it only after the
actual wire response/error boundary. A `held-partial-only` argument selects
this existing control; it does not introduce a second test implementation.
The nine unchanged earlier controls were not rerun. Root
`frozen-held-partial-close-pretest/`, manifest SHA
`fd0ddd9253a14ea2e895d9b8669dc3768acd675aee058d768645c4de3de010a9`.

The actual selected client command, from the frozen root's
`examples/htmx-v4` directory, was:

```text
"/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn" run --allow-net=127.0.0.1:8139 --allow-read=/private/tmp/lykn-p09-s02-fixture.jIcyBD/frozen-held-partial-close-pretest target/lykn/build/htmx-v4-example/protocol-check.js -- held-partial-only
```

PATH selected pinned Deno2.9.6 from
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z`; remaining PATH was
`/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin`.
DENO_DIR was `/private/tmp/lykn-p09-s02-fixture.jIcyBD/deno-cache`.
The executable was the same verified source-built Lykn0.6.0, SHA
`ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.
The actual server command used the same executable, flags, cwd and environment,
with `target/lykn/build/htmx-v4-example/main.js 8139 '' '' ''` as its run input.

This actual replay exited0 in5.065 seconds. Probe
`c31c47a6-c90c-4983-bf44-3ea2cbeb2fcb` observed HTTP408 after5018ms,
`wireError:null`, `sourceCloseError:null` and the same actual server
TimeoutError/cancel/release/unlocked-body diagnostics with empty cleanup errors.
Server session91615 was then interrupted, exited130 and released8139. No browser
was used and no htmx runtime or candidate package was on this native server.

| Archive log | SHA-256 |
| --- | --- |
| logs/held-partial-protocol.stdout | `e523f23f8b07e0d85cdd674c022884d7435dd8d0bc0a72ac1c7edff8d6ffdd2c` |
| logs/held-partial-protocol.stderr | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| logs/held-partial-receipts.json | `cd17d8a26cc505fd8547d33c596ec5d1d8a76dbec252ed133cdf2d12cd138555` |
| logs/held-partial-only.stdout | `8be69e14059310f019909141c6789327746c69232bdeb8cc68f34601c3784246` |
| logs/held-partial-only.stderr | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| logs/held-partial-only-receipts.json | `6252b8f2f1238c4e4781c1076362fe478b7d9c791046b97e79c57b3e281fdfdc` |

## Disposition

This is real substrate evidence for this fixture byte reader and its native
client, not mock service proof, browser streaming-upload coverage or htmx parity.
The broader fixture, multipart browser path, complete source/package gates and
independent review remain required; every S2 RF stays open.

Root confirmed these partial fixture failures and scoped author corrections
belong to initial implementation preparation, before an integrated S2 candidate
or independent return. They are not two charged slice refinement passes. Keep
both results; this classification does not reset or redefine a later returned
candidate, the shared five-refinement budget or the complete acceptance scope.
