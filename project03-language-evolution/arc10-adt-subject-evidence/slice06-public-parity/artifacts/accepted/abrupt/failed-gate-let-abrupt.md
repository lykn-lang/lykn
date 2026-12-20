# S06 explicit let-throw composition

Independent final review on compiler `f26707a5437bafc2e6f7c46eae4ce62324ef4b8c`, Book `262e1d3e703366db39dd9feee9a5483d8db22d72`.

Source: `fixtures/retained-let-abrupt-tail.lykn`. A returning `Reading:Value` alternative is paired with a surface let whose body throws before a dead `Other:Missing` tail. A later Reading match handles Value only. This composes the accepted S04 explicit-throw and let-tail boundary; it does not request general helper-result or abrupt-control inference.

The freshly rebuilt native CLI rejects at 9:14 with `non-exhaustive match: missing 'Missing'`. Strict Public accepts the actual source (`target/retained-let-abrupt-tail.json`). Source inspection locates the mismatch in `originFor`: the do/block path guards earlier explicit throws, whereas the let path follows its final body form. The dead foreign tail is consequently treated as a normal result, defeating the same-owner proof.

The arbiter was notified immediately. Direct CC delivery was attempted but the collaboration service returned `agent thread limit reached`; the arbiter can relay. Independent acceptance is held for this narrow correction. Existing 613 decisions, both maintained Public entrypoints, accepted-code/runtime comparisons, 40 positive reader executions, eight exact reader diagnostics, corrected docs gates, fresh embedded M6 and the real 91,055-byte gzip size gate are otherwise green.
