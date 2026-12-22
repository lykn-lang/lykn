# Iteration 05 source, Make, dist, and stage CRC

## Source/emission

Clean source HEAD `2f698487d8f9523691b061a9a631fe7ebf0155af`, tree `a761a51c427356754dfa122d6ba4fef6607cc74d`, contains only the authorized runtime change. Source `963a9f1bf0d3793c1e245d3bd394aaa7988d2b8b8cb1d61ecce5242cd58f34b1` and normal emitted runtime `dcd6608cd77f1d7d760750962110e606947c48e0697c7303a3d1e2973d761429` match the independent source CRC.

## Canonical Make

The original Make event `make-original-native-event.jsonl`, SHA `562e6272b7117c30eaaeb14e11496d4e1a4136b151da0623b6b2b8fe8eda79d8`, records process 28815, exit 0, in the assigned source worktree. Original stdout SHA is `3ce45becb3587b12d037365266d9e6a4b6619ba56b50005da0db12eb8de1619a`; stderr SHA is `e9acce8bdc055fd53ec2f57a1f887b4f7a047316c9e1c00bf0d6260bb0ceae83`. Output reports 1789 checks passed (94 steps), zero failed, and 486 documentation checks passed, zero failed. The literal completion event, not output text alone, binds exit 0.

## Dist and package stage

The actual `lykn dist` event `dist-original-native-event.jsonl`, SHA `3717ec92b04c6dbb81777c002b9029eb394e7e71569324a483c1e89f1e9780e2`, records process 57496 exit 0 after Make completed. Its output lists all five package stages.

Root8277’s 12-file serving manifest SHA is `9be589060f2d4fee1bb3f2e7853d4d842d1aac92c4e3b4b3bf7ea4c9a5b1b76e`; all entries independently pass from the staged root. The 19-file candidate package manifest SHA is `2af8e4d00971653084e8d242152ba210e6e1a687ef4385cdd7996ee4335ee54d`; all entries independently pass. The candidate browser entry imports `/candidate/mod.js` and `/assets/response-host.js`. Package-relative imports from `mod.js` through `runtime.js` and `v4-runtime.js` resolve among the staged package files; the latter’s HCON, request-queue, and triggers imports are local. The candidate runtime, host, server, reader, HTML, prelude, and entry bytes are bound to their reviewed/staged hashes. This confirms byte identity and import closure, not runtime execution.

The launch packet is `/private/tmp/lykn-p09-s06-cc05/launch-packet8277.md`, SHA `7ef92b8b3a4f39ebba2cce600915247bed73a750dfb6b89de59f31a69e99be32`. It binds the same root/manifests, closed 12-file read set, loopback port 8277, and fresh nonce `s06deletecandidate01`. The packet was independently reviewed; no fixture process, page/app request, or browser action is included in this CRC. No browser/runtime acceptance is claimed.
