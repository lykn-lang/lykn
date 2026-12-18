# D12 isolated browser compiler size experiments

2026-12-17. Both treatments start from the verified D11 composition
`37d22cb32e1efa1a350aba0d3917b5b89314f5aa`, tree
`97361390067b0b9f9062163fb98f06c112241ef4`. That source is the
release `4bd75e45` plus the private Slice 11 compiler changes through
`fcb4717d`. The [D11 receipt](d11-export-provenance-verification.md)
records the product verification. Production adoption and promotion
remain held.

## Measurements

The unchanged `make bundle-size-check` uses Deno 2.7.7 on Apple
Darwin arm64, the repository lock and meter, and historical DD-37
commit `4b9546cdba6bdcd4e5dd82d7cdf6cf58da9edde0`. The historical
gzip result is 27,906 bytes with the same tools. The fixed cap is
81,920 gzip bytes. Every delta refers to the same D11 control.

| Source treatment | Raw | Minified | Gzip | Gzip delta | Bytes over cap |
| --- | ---: | ---: | ---: | ---: | ---: |
| D11 control | 638,476 | 295,978 | 84,789 | — | 2,869 |
| B1 single qualified-request settlement slot | 639,072 | 295,846 | 84,861 | +72 | 2,941 |
| B2 shared nominal check AST builders | 638,560 | 295,971 | 84,856 | +67 | 2,936 |

B1 stores the existing case handle, qualifying owner handle, or
unresolved state in one private settlement slot. It projects
the original owner and case handles/facts at inspection and
validation boundaries. The 132-byte minified reduction produces
a 72-byte gzip increase. The official gate independently
reproduced that result and exited 2 for the unchanged cap.
The independent Deno 2.9.6 replay passes 47 repository tests.
Fresh Public and browser output for the unchanged B2 shadowing
witness is `hello` on B1. A separate Lykn inspection witness
reproduces the original projections, owner identities and frozen
flags, including the lax forward-owner check.

The B1 contributor used Python once to edit a supplemental
scratch-only inspection test despite the explicit constraint.
That test is excluded from the patch and from the accepted
independent replay. The canonical size gate and the independent
behavioral comparison used the exact two-file patch and original
repository tests.

After generating the browser package with the real Lykn build,
the cold embedded M6 test independently passes on the exact B1
patch with the unmodified tests under Deno 2.9.6.
The first embedded attempt with the 2.7.7 meter pin fails preparing
the `astring` dependency. The same real M6 test fails at that same
step with Deno 2.7.7 on the untouched D11 control. The measurements
retain the official 2.7.7 pin.

B2 factors the null/object, brand and tag check construction shared
between qualified patterns and named guards. Its 7-byte minified
decrease produces a 67-byte gzip increase. The official gate
independently reproduced that result and exited 2 for the unchanged
cap. Its focused suite passed 47 tests, and the real cold embedded
compiler test passed.

Independent replay found a semantic regression beyond that suite.
The shared builder replaces marked kernel member reads in a
qualified pattern with an unmarked `get` form. A source function
named `get` then intercepts the brand read. The actual D11 output
prints `hello`. The measured B2 output prints `captured` and
`fallback`. The [Lykn witness](d12-b2-get-shadow.lykn) preserves
the failing comparison. B2 fails both the size and behavior criteria.

Both measurements leave the browser size criterion open. The
private product branch remains at the verified D11 checkpoint.

## Reproduction

To reconstruct the D11 control, start a scratch checkout from
`4bd75e45b7dea4abb7a06ebde0183b8b158ac8c7`. Apply the binary
diff from private branch merge base
`d8a4e4e47dd9835f705518fa73c0531e706eea2f` through
`fcb4717de21dfc45e3e9977b7aa829f0af2def36` using
`git apply --index`. That reproduces the control tree above.

Apply any single recorded experiment patch to a separate copy of
the exact D11 control. The planning copies use zero-context diffs
with full Git blob IDs. Verify the controlled tree first, then use
`git apply --unidiff-zero --index` and check the resulting tree.
Run the canonical meter and the genuine focused routes in that
scratch checkout. Use the repository's historical Git source for
the unchanged official meter.

- [B1 patch](d12-b1-request-settlement.patch), SHA-256
  `1b6fc7545edc593dcfe66abdf0d2dc44afd7d0ea25b29b7d7a0068a2af6d05a3`,
  candidate tree `78d41110a95d613d17ff0268c4c4cea587fc785e`.
- [B2 patch](d12-b2-nominal-checks.patch), SHA-256
  `1fbedf392c7702c652a807856e3c42317b1207fe58fb5b8b606bf23bba6f225e`,
  candidate tree `8d912ee1201f169e254296899f01689e8a1a8a28`.

The raw command logs, original author patches and detailed
receipts are retained under `/private/tmp/lykn-s11-export/`.
