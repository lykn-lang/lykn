# S05 iteration12 CRC readiness

## Exact source and copy

Independent source/copy review is clear for source commit
`cf1637e2cde360b3d09f1746888879071ca635e8`, tree
`29f49a5a1f2e613eefd44e5170841ba20c3bd665`, parent
`4fe7f72e9412716337a6a33fa0595b85c18b2220`. The worktree was clean.
The commit changes only `examples/htmx-v4-host/fixture/trigger-host.lykn`
with one insertion and one deletion. Source SHA-256:
`e4a26e730e287061e676600dfe72b6794636dbdaae8c6361426330a358b646f1`.

Normal emitted `target/lykn/build/htmx-v4-host/trigger-host.js` and root06's
copied file are byte-identical, SHA-256
`c58d10e38a1bf54d5061da808996fd565239932c95950193ad47f7ec548639ae`.
Direct comparison against root05's emitted host shows exactly the intended
guest comparison change from `this === elt` to `this === event.target`.
The actual `await Promise.resolve()`, `event.type`, and `value` checks remain
present in both source and normal output.

The full root06 manifest file has SHA-256
`03c4fce8f335405b8ebc7166faf06c84ef2768b124a9891889a46a9ee0e7ddc5`.
Running `shasum -a 256 -c root-tree.sha256` in root06 returned success for all
32 listed entries. The retained Lykn check and lint and fresh emitted Deno lint
and check exit files contain `0`. The first normal build attempt is retained as
EPERM/exit1; the exact escalated retry exited0.

## Contract and evidence boundary

The pinned upstream hx-on invocation supplies the actual node as `thisArg`,
the dispatched event as `event`, and event detail through the guest's `with`
scope. This L1 guest dispatches the CustomEvent on the same node, so
`event.target` preserves the intended identity check after the await. No alias,
API, other fixture, product, backend, or package change was made.

Root reports that iteration12 upstream ESM y01 parser, y02 E6, and y03 L1
passed, with the original cutoffs and strict application-prefix progression
0→0→1→2. The reported L1 includes cleanup, post-await sameThis/type/detail,
Error/Symbol controls, positive GET 200, and Validate. These are root-reported
native results at this checkpoint, separate from this CRC's source/copy and
manifest checks. The remaining y04–y14 cases and all other mode runs are
pending. No whole-mode, whole-matrix, or S05 acceptance is inferred here.

No source edit, test rerun, browser action, or server action was performed by
this CRC.
