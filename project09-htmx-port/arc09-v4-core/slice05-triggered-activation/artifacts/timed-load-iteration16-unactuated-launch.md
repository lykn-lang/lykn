# Iteration16 unactuated native server launch

The frozen served tree was staged from source commit
`3c1bd9c1d904c55d940bf955ea144652cb0ca9f4` at
`/private/tmp/lykn-p09-s05-timed-root01.zn5r7CaR`.
Its complete 32-file manifest is
`/private/tmp/lykn-p09-s05-timed-run01.xeTHsUhA/root-tree.sha256`, SHA-256
`5e5ca19bb5d345e8fb43abce12e92a38eb1c1bbe61f7f4800ebfc5aeba501ac0`.
The 19-file package manifest, retained 24-input base manifest and final
32-file manifest each verified successfully. An initial visible-glob manifest
omitted the already-present hidden `.build-stamp`. That incomplete 31-line
draft is preserved as `manifest-attempt01-visible-only.sha256`. It was corrected
before launch and was never a release guard.

CDC launched the foreground receiver on loopback 8181 with the exact enumerated
file grants, frozen-root cwd, actual IIFE last argument and owned cache.
The tool returned session 34540. Approved-boundary lsof identified actual Deno
PID 73947 and `Listening on http://127.0.0.1:8181/` was retained in server stderr.
Actual argv and cwd are in the mode's `process-argv.txt` and `process-cwd.txt`.

Formal CRC then found readiness blockers. Root instructed retirement without
any HTTP guard. CDC sent no HTTP request and root performed no timed IAB action.
No HTTP baseline or browser receipt exists for this launch, and no zero-counter
state is claimed as an observation.

Owned session 34540 received Ctrl-C and the tool returned exit 1. The approved
post-stop listener check returned exit 1 with empty output. All 32 file hashes
verified before and after retirement. These are process/copy observations,
not native case acceptance. All four timed browser modes remain unrun.
