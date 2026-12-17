# Clean HTTP preflight — 4bcdf3c1

After CDC restarted the same immutable served copy in a fresh server process (session47413), I requested only the three known static asset routes, then `/receipts` last. Each curl used the authorized elevated native path and returned exit0/HTTP200. The three SHA-256 values exactly match the final frozen manifest:

- `/candidate/v4-runtime.js`: `597d727aeb11710b30a68987004d7ce1fa190e53a75564c698f5f60925c8eb3a`
- `/candidate/classic.js`: `59e27007dcb9eac408079b847e89113403b0c835a0848ac714960a3d7d3d58d4`
- `/assets/observer.js`: `e06b9c563424ec8d24747059a888db05b82c07828a3ca58ec9a3253b0ef6392f`

The subsequent `/receipts` GET returned HTTP200 and SHA-256 `64af617a8bb71e62f1eb6a7d703e9cb218b99398a424c72520ad1245af4cf97d`; JSON reports zero application entries, completions, and ACKs. Therefore the fresh process is at a verified zero-ingress baseline after asset identity checks. Raw bodies/headers are retained as `http-{runtime,classic,observer,receipts}-fresh02.{body,headers}` in this scratch root. No application request control or browser was used by CRC.

Together with static/source/package/parser PASS in `candidate-readiness-v3-4bcdf3c1.md`, this clears **one fresh candidate-classic first GET only**. All RFs remain open. Any missing before-request/wire/response/DOM/finally/cleanup/ACK witness stops this specimen; this preflight is not product acceptance.
