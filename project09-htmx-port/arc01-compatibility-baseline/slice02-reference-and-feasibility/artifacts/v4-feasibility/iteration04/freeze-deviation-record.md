# Stage B candidate freeze deviation record

Date: 2026-12-16

## Disposition

Stage B candidate01 was explicitly frozen and sent for CRC review, then its
observer source was edited and its generated build/dist outputs and manifest
were replaced in the same candidate root. The revised manifest is also not a
valid acceptance freeze. CDC ordered an immediate stop. No further source,
output, manifest, server, or browser actions were performed after that stop.

The current Stage B tree is preserved in place but is **not accepted** and must
not be used as a frozen candidate. CRC's source review of the revised `bb75…`
snapshot recorded these defects: the generated observer calls undeclared
`each(...)` before readiness; the ESM page contains handwritten JavaScript;
the observer receipt POST is fire-and-forget/unbounded and its `ContentType`
key is malformed; the request probe has an empty body and header-only mutation;
there is no selected-fragment/decoy; the race uses fixed A/B identifiers and a
manual release over the 10-second gate; and history routes return only
fragments. These are review findings, not acceptance claims.

No Stage B server was started and no Stage B browser action was run against
either manifest snapshot. Stage A remains untouched.

## Manifest history

- First candidate01 manifest SHA-256:
  `546c9ce888a2c53e7f962199a7e8cb30ff1a8be05bad9695889d2a7c6be3b1cd`
- Revised, invalid manifest SHA-256:
  `bb75cc8abb2080350b0aace46d966154d18dc07989a9a93769bffb6069fb3868`
- Current manifest path:
  `stageb-candidate01-manifest.sha256`
- Neither manifest is valid for acceptance.

## Changed paths and known hashes

The following paths changed after the first freeze:

| Path | First-freeze SHA-256 | Revised/current SHA-256 |
| --- | --- | --- |
| `source-workspace/fixture/browser-observer.lykn` | `f50b82fb4d79956ee5305e590e0f8f93f82dd9afbd342cf0d03cbf3cd11de89a` | `b909e6d729d3cc244a512c324ac7b25afcda49e2d90880b916e99176e0ab7cdd` |
| `source-workspace/target/lykn/build/htmx-fixture/browser-observer.js` | `d5ebbe76e08eaceed2f676755dfec303d961332257b6443cf3cd95140af5f85e` | `44ef6ca893bb436ad85beb056d09964d387d82818b58d2543b6645ba1f21192e` |
| `stageb-candidate01-manifest.sha256` | `546c9ce888a2c53e7f962199a7e8cb30ff1a8be05bad9695889d2a7c6be3b1cd` | `bb75cc8abb2080350b0aace46d966154d18dc07989a9a93769bffb6069fb3868` |
| `stageb-request-candidate01-readiness.md` | `a28a52fdaced24e218a4a78d4cea3b191f86c247cda398f9a08de4440952ae90` | `0121773a2a68e2bb5209f8a17157069a57296ce88ffa170802f5ba7261f19b83` |

The matching generated dist observer file was also replaced during the rebuild;
its first-freeze SHA-256 was `d5ebbe76e08eaceed2f676755dfec303d961332257b6443cf3cd95140af5f85e` and
its revised bytes match the current generated observer output.

The server source and generated server output were unchanged between the two
manifest snapshots: `source-workspace/fixture/server.lykn` SHA-256
`47f2595b4e0fcce90136e188c814fb8a336714c169512b11a8ec5a15a32c6824`; generated
`source-workspace/target/lykn/build/htmx-fixture/server.js` SHA-256
`fcac34b8b4679b4db004c25a57f0b17c91ff56ed7bad95c9e6c4872eaa204f45`.

## Recoverability

The first manifest file was overwritten and no separate byte-for-byte backup of
its file contents, the first observer source, or first generated observer
output was retained. The first manifest and source text were partly visible in
prior tool output, but that is not a durable retained artifact. Do not
reconstruct or restore the old bytes. The current tree remains intact for
provenance and is not an acceptance input.
