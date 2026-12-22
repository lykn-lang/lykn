# S06 iteration 01 package and early Make applicability CRC

## Make result

The assigned source worktree is clean at `2d200bd3dc54aa5cc6a4a3b4bc492bb439f1e37b`. Its runtime and response-host sources remain `68013ca4e7e97d0b0b518701657bdfb02b1b652ed97830802a42ad15430ca026` and `73116ba81bbc8e32455212dada46119321447b33f65196efaab4470af46508d5`.

Retained Make stdout SHA `29db7225e65c1d6a81964c1c261851defd00974d21a47761f1c839ee88736073` reports 1789 passed / 0 failed in 94 steps, 486 docs passed / 0 failed, and 15 existing docs skips. Stderr SHA `c700214505024c671cf9037ff4f9f65d7abf63b59bd855ef2eed0aeb82da9850`. Native process-event JSONL SHA `8bdcb615fd9a6cc491acccda2b96582ef79285341c8691a30ec0417c410b0ad9` binds process 33459 to exit 0, start `1797928400813`, completion `1797928630409`, in the assigned source worktree.

Dist staging overlapped Make, and both recipes use the shared generated build tree. I retain this as a provenance limitation rather than infer a race-free guarantee. The committed source remains unchanged and the resulting output identities match. No duplicate Make/build/dist was run.

## Corrected candidate stage

Final packet: `/private/tmp/lykn-p09-s06-candidate-cc01/candidate-esm-packet.md`, SHA `a7925af8c2f91381f1cf328f12ff40aedc16b96a457b66b43140835b590e0cd6`. Final 32-entry manifest: `/private/tmp/lykn-p09-s06-candidate-cc01/root-tree-current.sha256`, SHA `21afb2e9a9b6aad2335ad75e985d3d2277b72acb96038414e0ed2cbc09f1e2eb`; all entries verify. Staged host `4c169772d7d2906f099129d0999321f3b494d74945be939856050d023e570936` matches pair04 output exactly. The earlier packet omitting the updated host was superseded before launch.

The staged `/candidate` directory and actual `target/lykn/dist/htmx` are byte-identical (`diff -qr` exit 0). Candidate graph module hashes match across build, dist, and stage:

| Module | SHA-256 |
|---|---|
| `mod.js` | `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc` |
| `runtime.js` | `fc8d13c312f10b291d9fbe8f11db534a18040c6082c3ee2a6a04fdffd9a97764` |
| `v4-runtime.js` | `a3a39217c8ab05356c65bab9b658a25fbcead0d0d94db9cca0d6ed4c84230e04` |
| `v4-hcon.js` | `1e698fdc7fa0227fb518c0d000ad78ab8f4ea3612d62fa8e439c0e78eaa252c7` |
| `v4-request-queue.js` | `c20d91f045638615ab6077f47552f78796ceb3efe16fcfebe055f8a53f3fcd60` |
| `v4-triggers.js` | `7d07c46145719f0a553d4248d80b4d591f54b228b268537815d5bbe76c9abf6d` |

The packet contains the closed read grants and launch command. This reviewer performed no HTTP/browser action. Root owns the live guard and native interaction; the stage review is not a behavior pass.

## Limit

The bounded source comparator is connected non-body outerHTML with no settle tasks. For nonempty settle tasks and falsy/zero settle delay, upstream awaits an undefined result, yielding a microtask boundary without a timer; the reviewed helper skips that await. This remains unmeasured and deferred under RF04.
