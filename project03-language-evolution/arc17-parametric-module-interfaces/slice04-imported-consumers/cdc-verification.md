# Independent consumer review · December 23, 2026

Sol 6.1 High CDC rebuilt an offline locked archive of compiler
`c73f176c`. The coordinator separately compared the 41 changed files,
reran the full worktree gates and replayed extracted fixtures. The first
native and Public drafts are retained for diagnosis. Use native2,
public3, alias2 and book2 for final disposition.

| Evidence | Passed |
| --- | ---: |
| Native checked | 54/54 |
| Native stripped | 54/54 |
| Native manifest and installed file controls | 15/15 |
| Native real ESM executions | 9/9 |
| Public and browser observations together | 146/146 |
| Public and browser real ESM executions | 16/16 |
| Expected unmasked strict TS errors, checked and stripped | 12/12 each |

The case matrix includes direct, renamed and chained bindings, independent
installations, query and fragment identity, nested and multi-slot
applications, private types, lexical shadowing, invalid construction and
payload use. The independent clients reject wrong applied arguments,
wrong owners and illegal writes. The negative TS counts exclude missing
modules and unused suppression directives. The separate coordinator
example adds four different rejection witnesses. Do not count them
toward the independent totals.

The restored native installation passed after failed controls. The
manifest checks include unused imports and actual declaration bytes.
An early output-extension test failed for an unrelated resolution reason.
The final diagnostic requires .js or .mjs. The separate alias example
and staged package tests ran their outputs. The Book example was checked
against its own blocks. See [scope and costs](integration.md).

## Packet replay

Extract [independent evidence](artifacts/independent.tar.gz) as in
[replay](replay.md). SHA-256

    baba086de3a335a72f468fe25e3aa37df0e1761f010d20efc855e32ddfb24cae

The packet has 1,207 entries including directories. See cdc/final-review.md
and cdc/summary.json for the independent PASS and exact denominators.
Both physical alias rejections passed separately from the 15 controls.
The extracted summary reproduced byte for byte. Public diagnostics
can expose internal names such as `$importedOwnerN`. Improving the
display of source names remains a nonblocking follow-up.

Run the archived summarize.lykn from a copy of cdc with the candidate
CLI. Compare the resulting summary.json to the original. For fresh
runs, create two new sibling directories under cdc. In the Public one,
copy the rebuilt target/lykn/dist tree as snapshot and copy config.json
and replay.lykn from public3. In the native one, place the candidate
CLI as lykn. Keep ../fixtures alongside both. Use the following from
the respective directories.

```sh
"$CLI" compile replay.lykn -o replay.js
deno run --config config.json --cached-only --allow-read=.,../fixtures --allow-write=. replay.js
```

```sh
./lykn compile ../native2/replay.lykn -o replay.js
deno run --no-config --cached-only --allow-read=.,../fixtures --allow-write=. --allow-run="$PWD/lykn" replay.js checked
deno run --no-config --cached-only --allow-read=.,../fixtures --allow-write=. --allow-run="$PWD/lykn" replay.js stripped
./lykn compile ../native2/authority.lykn -o authority.js
deno run --no-config --cached-only --allow-read=.,../fixtures --allow-write=. --allow-run="$PWD/lykn" authority.js
```

The coordinator independently reproduced the 146, 54, 54 and 15 rows
and ran the primary installed example on all four paths. A first
authority rerun omitted read permission on ../fixtures and stopped
before completing. The command here includes it. Keep the [earlier
attempts](cdc-retrospective.md) separate from these results.
