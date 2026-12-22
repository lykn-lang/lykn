# Slice 01 private candidate verification

The compiler candidate is `82a60c90a090192fb6f605dab0975698857ba56f`
on `codex/p03-a14-s01-applied-match`. The paired Book candidate is
`08118b458ec1de3945dfab12214e896e5fba1a2c`
on `codex/p03-a14-s01-applied-match-book`.

| Gate | Result |
| --- | --- |
| Full compiler gate | `make check` exited zero, including Rust, 1,886 JavaScript/Lykn tests with 121 steps, and 495 language documentation tests. The real loopback integration test ran with shell approval for its listener. |
| Workspace and package replay | The same 48 source witnesses gave 380 observations and 287 passing assertions in each replay. The normalized summaries are identical. Both used the exact native candidate and its checked and stripped output, with strict Public and browser APIs from their respective workspace or real `lykn dist` packages. |
| Proof and compatibility controls | Explicit return and implicit tail both print `14` on the required routes. Full-family omissions and incompatible selected fields fail statically. Ordinary direct and aliased writes invalidate payload proof. Frozen scalar controls retain it. Failed argument proof on either side of a write rejects each call, even with a separate safe call. The native formal proof additionally requires coverage of direct call uses and remains conservative for deferred callers. Both untyped forwarding controls reject. |
| Paired Book | All 17 scoped fences pass. The actual positive §10.8 fence prints the documented five lines and the two negative fences reach their intended diagnostics. HTML and EPUB generated, EPUB integrity passed, and the new §10.3 cross-reference and five distinct output lines were verified in the in-app browser. |
| Independent review | Sol 6.1/high reproduced the original corrective probes, both argument orders and mixed safe/unsafe calls, the frozen runtime control, the final two forwarding negative cases, and the original positive return forms. |
| Browser budget | Official `make bundle-size-check` exited 2 at 99,803 gzip bytes against 98,304 (96 KiB), an overage of 1,499 bytes. Deno 2.7.7 and esbuild 0.27.4 measured the promoted F1 baseline at 97,959 bytes with the same recipe. The cap is unchanged and this is the outstanding gate. |

The native replay binary SHA-256 is
`16c2968df56b256ca22ff2f550b5c18c6e3ad5ee8acf96bac3528f8e8898e295`.
Public source, the native embedded copy, workspace output and staged output
agree on the expander SHA-256
`a4a7c7f237223c23ffc77a206ac9dfea98cda6b9456ef0476cf2f482f5c5b511`.

[Source manifest](witness-manifest.json.gz),
[workspace observations](workspace-observations.json.gz),
[staged observations](staged-observations.json.gz) and
[normalized summary](verification-summary.txt) capture the candidate replay.
The original findings and correction decisions remain in the
[review checkpoint](corrective-gates.md).
