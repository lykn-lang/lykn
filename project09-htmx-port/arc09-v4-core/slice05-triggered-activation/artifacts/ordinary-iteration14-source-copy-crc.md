# S05 iteration 14 source and root-copy CRC

Disposition: source/emission/root-copy readiness cleared; native evidence remains pending.

- Assigned source worktree is clean at commit `62a7f808a2fdba12f5169fbc57071c6e9ca48589`, tree `9e65ebe2edd8c472a682fed653d821b287a0217f`, parent `82eb5c2f980b84b47c85ca4801a0cb6b8f1ba927`.
- Exactly one authorized source path changed: `examples/htmx-v4-host/fixture/trigger-host.lykn`, one insertion and one deletion. Source SHA-256: `4d7f7ad514abb6763c5d57c6e19382e5438192795c953007b3f39ba4ed1ddb3c`.
- The sole change corrects the E4 consumer label at source line 1163 from `e4-first` to `e4-first-bubble`. The existing producer already emits that label at source line 349. Normal emitted host SHA-256 is `bc3272db6833014d062513f5d8cdcf3605d352a7797572755bb07ce5bef8893c`; emitted producer is line 397, index-9 binding is line 1268, and corrected predicate is line 1270.
- The emitted host in `/private/tmp/lykn-p09-s05-ordinary-root08.TmJ5xu46/target/lykn/build/htmx-v4-host/trigger-host.js` has the same SHA-256. The root manifest SHA-256 is `9d70dba9b1cbb5cd22f3207014d5e476861d0f9c2840d24279a07a860f2fd564`; the exact `shasum -c root-tree.sha256` invocation returned success for all 32 entries.
- Server, protocol, and HTML inputs are unchanged from the iteration 13 proof. The retained protocol result remains applicable by exact input identity; no protocol rerun is claimed.

This receipt establishes the one-literal source/emission and root-copy binding. It does not claim iteration 14 native execution, native pass, or observation of the private 15-row array. Root's separate GET guard passed before its IAB run.
