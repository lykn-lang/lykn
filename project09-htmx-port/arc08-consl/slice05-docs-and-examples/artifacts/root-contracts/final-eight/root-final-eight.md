# Last eight native paired-output comparisons

Actual committed source `75665098d01e55be2446fd36d5ff35107809cecc` was read
by Git and the specified exact Lykn fence source was copied to a fresh external
consumer. Its bare `@lykn/consl` mapping resolves the generated root export of
the actual copied stage module `cabc519a…468f`. The original native before
oracles are in `/private/tmp/lykn-arc08-doc-baseline.ZiaDZ0pw/target/root-native-before/paired/`.

For each exact copied fence, the real Slice 05 CLI used
`lykn run --cached-only --no-prompt` via Deno 2.9.6. The candidate had exit
zero and byte-identical stdout to the actual original native oracle in all
eight cases. No console was replaced and no doctest eval output is used.

| Original case | Exact new fence source | Case output |
| --- | --- | --- |
| Guide06 33 | `docs/guides/06-functions-closures.md:940` through 947 | `hello-world` |
| Guide06 38 | `docs/guides/06-functions-closures.md:1099` through 1111 | `Hello, world!`, `Howdy, world!` |
| Guide09 26 | `docs/guides/09-anti-patterns.md:854` through 869 | `[ 2, 4, 6 ]` |
| Guide09 27 | `docs/guides/09-anti-patterns.md:897` through 910 | both object copies, each a native object preview |
| Guide09 28 | `docs/guides/09-anti-patterns.md:930` through 939 | `0: a`, `1: b`, `2: c` |
| Guide09 29 | `docs/guides/09-anti-patterns.md:959` through 974 | `Rex says woof` |
| Guide09 30 | `docs/guides/09-anti-patterns.md:994` through 1009 | `42` |
| README 1 | `README.md:57` through 92 | `1`, `positive` |

The README's first managed-default attempt reproduced the local macro compiler
I/O restriction and exited 1. Rerunning the exact same source/command with
scoped managed access exited 0 and matched the successful native before oracle.
Both actual attempt outputs and diagnostics stay in this directory. The other
seven cases completed without escalation. Existing authored warnings, when
present, remain in the corresponding stderr output.
