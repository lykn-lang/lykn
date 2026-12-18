# CRC read-only disposition — iteration10 crosswalk

Reviewed `/private/tmp/htmx-v4-b-intake/iteration10-crosswalk-provisional.md` (SHA256 `f25a09efdd0607f5cc004b7ee7836ad9c4996f2daaf92012e3890edfe9d934fd`) against its retained source projection and the exact `make check` stdout/stderr named in that crosswalk. No source, server, browser, or gate action was performed.

The denominator separation is coherent: 238 selected upstream declarations are locator/provenance rows, not executed upstream tests; 1,846 lexical declarations, 88 configured runner files, and 128 references are distinct populations. The owner map preserves S2’s 356-owner union (312 + 31 + 13), 27 shared unrun variants and five source-only hostile guards. The 23 config fields, 15 internal API fields (four implemented), and distinct 15 public API members remain separate. The 304 variants are explicitly unrun; no native 304 claim appears. All eight S3 RFs remain OPEN, and the four-mode summary is bounded to the named matrix rather than full upstream-suite acceptance.

The exact `make check` record is a real failure, exit 2, at lint on two shadow warnings (`response-server.lykn:360–361`). The test stages did not run: both retained logs terminate with `make: *** [lint] Error 1`. The `test/surface/*.lykn: ok (...)` lines on stderr are lint/source-pass output, not test execution receipts.

One wording inconsistency should be corrected before treating this draft as internally aligned: RF01 and RF04 say the complete four-mode outcome is still pending CDC, while the same draft records the completed four-mode factual matrix (68 actions, 60 application cases, 180 ACKs). Change those cells to state that root’s four-mode observations are recorded while independent CRC review/canonical disposition remains pending; keep both RFs OPEN. RF02/RF03 already use wording consistent with this distinction.

This is a reviewer note only; it does not amend the provisional crosswalk or close any requirement.
