# Fetch and message-channel layout review

Candidate `45af7b2273aaf519f7d677eed8fa84c8c8287d8e` on the local
`codex/project10-surface-examples` branch. The eleven approved core
goldens retain their exact bytes. These three authored examples use the
existing Lykn/Deno host APIs and are proposals for the next #10 set.

| Source under examples/surface/ | Layout for review | Runtime witness |
| --- | --- | --- |
| `fetch-sequential-and-concurrent.lykn` | Keep `async`, `func` and the name together. Use parallel indentation for resolved-value annotations and show the nested await and Promise.all steps. | Native Fetch reads three data URLs. Both sequences return the same ordered texts, including café. |
| `message-channel.lykn` | Separate one-way delivery from request/reply. Keep listener registration, posting and awaiting in reading order. | A native channel yields hello, ping and pong through its actual ports. |
| `message-counter.lykn` | Group the handler around its local state. Keep each request/await group intact and give `finally` and the close calls a visible block. | The receiver sends 1 then 2 and both ports close. |

The short async helper shows the intended head and resolved return shape:

```lykn
(async (func read-body
  :args (:string url)
  :returns :string
  :body
  (bind response (await (fetch url)))
  (await (response:text))))
```

The current formatter splits the async/function head and short keyword
pairs, changes callback nesting and removes instructional or provenance
comments. Read-only comparison reported changes in all three files and
preserved their SHA-256 values. The two native messaging demos still
emit compiler unused-binding advisories on active member/callback
bindings even though lint and runtime output pass.

The runtime checks use real data URLs and MessageChannel. The Fetch
example shows order of initiation and awaiting. It makes no throughput
or HTTP transport claims. Layout approval is pending before #10 adoption.

## Requested async layout at the rebased pin

The Operator requested that the wrapper open on its own line and the
entire function be indented under it. All three Fetch functions use
this layout at `6d71fa0c6687bd684b8ea53789678a5dad0ad79a`:

```lykn
(async
  (func read-body
    :args (:string url)
    :returns :string
    :body
    (bind response (await (fetch url)))
    (await (response:text))))
```

The other two host layouts retain their previously reviewed bytes.
This is the revised layout candidate. [Verification and history](../cdc-verification.md#async-refinement-and-linear-rebase)

## Approved golden source

The Operator approved this batch and the nested async layout on
2026-12-13. The three files are frozen on
`codex/project10-surface-examples` at
`6d71fa0c6687bd684b8ea53789678a5dad0ad79a`.

| Source path | SHA-256 |
| --- | --- |
| `examples/surface/fetch-sequential-and-concurrent.lykn` | `5743fe0da16dc103e3a4ef0da802e998d147a4bb3f79bbfdf117d938bce5b8cc` |
| `examples/surface/message-channel.lykn` | `34a64439feaf6926c9efe511e34fecd9cbbd966c8942813fccc9207be3fdcffd` |
| `examples/surface/message-counter.lykn` | `d52331cf8dc31ae0742c95c7419ef514a13a071c5f2d6ad21451803737ab049d` |

All fourteen approved goldens are present at this source pin.
