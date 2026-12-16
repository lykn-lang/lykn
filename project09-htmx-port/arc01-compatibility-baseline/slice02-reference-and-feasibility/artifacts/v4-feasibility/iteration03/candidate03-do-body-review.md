# Surface `do` tail-effect investigation

## Preserved candidate02 failure

The prior frozen candidate remains unchanged at
`/private/tmp/lykn-p09-v4-s02-cc.iteration02.20261216/source-workspace-candidate02`.
Its source `fixture/native-interop.lykn:336-378` uses multiple sibling body
forms under `for-await-of`; its emitted
`target/lykn/build/htmx-fixture/native-interop.js:256-284` initializes
`index.value` to zero and reads it to classify chunks, but contains no index
write. That candidate was rejected by CRC before stream execution. Its original
35-path manifest and all files remain unchanged.

## Minimal direct compile

This candidate's surface-Lykn source is
`/private/tmp/lykn-p09-v4-s02-cc.iteration03.20261216/do-final-effect-repro.lykn`.
From the candidate source-workspace, the actual command was:

```text
/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn compile /private/tmp/lykn-p09-v4-s02-cc.iteration03.20261216/do-final-effect-repro.lykn -o target/lykn/do-final-effect-repro.js
```

It exited 0 (with an unused-binding warning). The actual generated
`target/lykn/do-final-effect-repro.js` contains a single-expression
`for await` body block whose final `swap!` emits `index.value = ... + 1`.
Therefore this repro does not establish a general statement-position `do`
tail-effect compiler limitation. The first iteration03 attempt's missing write
has not been attributed; malformed nesting or an incremental-output issue are
unverified possibilities. Do not promote it to a compiler finding without a
reproduction.

The final full source candidate uses a correctly nested single `do`, and both a
fresh direct compile and the clean full workspace `lykn build` visibly contain
the index write. The full-workspace output, not the repro, is the browser
candidate.
