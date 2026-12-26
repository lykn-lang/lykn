# Independent reader baseline

[Packet](reader-baseline.tar.gz) at source 2400fa8b. SHA-256
`c875a9ce34f79a98f22fbf3cecf5438959694ec19f4771a3099aaa8b6ac649b0`.
The packet holds the Lykn observers, frozen inputs, full JSON rows and logs.
Use a clean directory under ignored target. Build the S02 release CLI and
project packages, copy the release binary there as candidate-lykn and copy
target/lykn/build there as build. Compile each of route, observe and
prefix-probe with e.g. `./candidate-lykn compile route.lykn -o route.js`.
Run from that directory with subprocess access for native macro execution.

```sh
mkdir main-replay prefix-replay
deno run --no-config --allow-run=./candidate-lykn,deno --allow-read=frozen --allow-write=main-replay observe.js main-replay
deno run --no-config --allow-run=./candidate-lykn,deno --allow-read=prefix --allow-write=prefix-replay prefix-probe.js prefix-replay
```

Each input has five compile routes, native checked and stripped, Public
and both browser entry points. Every process gets a fresh macro environment.
The main observer checks native check, formatting twice, check after
formatting, each compiler and execution of successful output. Diagnostic
meaning requires inspection of the rows in addition to the exit code.

At S02 the main observer intentionally exits 1. Of 140 observations, 55
failed the new contract. The eleven cases admitted across all five routes
were empty and populated array and object clauses, a nested array alternative,
two generated clauses (template and unquote), macro formals, let groups,
cond clauses and match arms. All 28 format round trips were stable. The
other 85 observations include three already refused cases per route.
The generic head controls include an existing built-in owner rejection.

The separate 35 prefix observations include 20 accidental admissions
of quoted, quasiquoted, unquoted and spliced constructor clauses. The
nested dispatch case is accepted natively and rejected by all three JS
profiles. Explicit syntax and quoted data are controls. Quoted data is
compared at emission, with no claim about running a standalone quote.

Earlier logs are retained. In the first smoke run native macro process
startup was blocked by the sandbox. The object fixture used the wrong
key syntax and the plain function needed typed parameters. The corrected
runs used the real object pair and typed parameter syntax. Only the
frozen and prefix sets define the comparison.
