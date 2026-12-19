# Public await correction 01

The four changed paths and their SHA-256 hashes are in
`correction01-source-sha256.txt`, relative to accepted review base
`a5f44b3b3501c5d642f596ed23e9e1e1b55b9bfc`.

The class layout now grants Async only to Method grammar. Constructor,
getter and setter bodies remain Sync even under an async wrapper.
Field, formal and key regions are unchanged. Independently async
callbacks inside ordinary constructor and accessor bodies remain
authorized. Unsupported async constructor syntax without await retains
its existing writer behavior and is outside this correction.

The three exact reviewer sources reject on all four public routes.
Native check and compilation modes reject the same sources. The
ordinary async method and three nested async callback controls execute
to 41 on all four public routes. Existing bound-head, static data,
formal and class controls remain in the suite.

`correction01-gates.tar.gz` retains the targeted attempts, passing
targeted public and native suites, full canonical gate and size gate.
The first two targeted Deno invocations omitted the project import map
and used an unsuitable type-check mode. They failed during setup.
The project-configured no-check invocation passed. The full gate
passed 2,264 Rust tests in 66 groups, 1,818 suite tests and 121 steps,
and 491 documentation tests. The gzip size is 85,879 of 92,160 bytes.
`correction01-cold.log` records fresh-cache compilation to 42 and
matching embedded mirrors.

PA-01 through PA-03 remain proposed done pending independent review.
No Git mutation was performed by CC.
