# Arc03 S01 — CC candidate return

**Current restored close:**9/9 at08a20a1a after independent S02 C02/fresh02
applicability. Mandatory read rule fixed, full Mac gate0/focus8; original timing
and failed attempts retained in verification/retrospective. Subsequent actual
Ubuntu48566784981 and final fresh03 close the [whole arc](../closing-report.md);
both wording owners below are fulfilled by S02. Historical holds remain below.

Historical later hold: fresh assembly review reopened01/09 (7done/2open) for
mandatory independent-read concurrency, now owned by S02 correction02. Historical
close below remains dated evidence; current-source revalidation is required.
No original reading timing is rewritten and no runtime failure is asserted.

**CDC final close2026-12-10 Chicago:** S01 accepted9/9 at
edc54b6d141a5989a4a95a3fe8226579a1e7224c after correction01/5. Independent
focused5/5, package inventory16 and unchanged canonical gate0 are recorded in
[CDC verification](cdc-verification.md), with exact populations/limits and
[retrospective](cdc-retrospective.md). Source clean; release6884 preserved.
Two minor wording precision items remain explicitly owned by S02, not silently
called exact. No staged-consumer/Linux/whole-arc acceptance yet.

The CC proposed-done return below is retained in its original attribution and
chronology; its all-open statements precede CDC's final disposition. Its second
initial focused failure is retained at the ignored source log path, not copied
into initial/ alongside the first failure. No reconstructed log is supplied.

Status: **proposed-done by CC; all nine rows remain open pending CDC review.**
Correction01/5 is complete at source candidate
`edc54b6d141a5989a4a95a3fe8226579a1e7224c` on
`codex/cli-plugins-scaffolder` in
`lang/.worktrees/0.6.x`. The source worktree was clean at handback. This is a
local candidate, not slice acceptance or Arc03 closure.

## Source and evidence identity

The initial candidate was `2f1f4ffb33035bfc453581acb3b18b833cb8a931` from
accepted source baseline `6884d0a65aa9f72877a3fb3047ac13cad48f7542`. CDC's
Review01 found seven bounded gaps and did not accept it. Correction01 added
source commit `edc54b6d141a5989a4a95a3fe8226579a1e7224c`; its commit message
has the required contiguous, real-LF Codex and Billo co-author trailers.
The nine changed paths are:

- `crates/lykn-cli/bundled/plugin-create/README.md` and `LICENSE` (new)
- `crates/lykn-cli/bundled/plugin-create/packages/plugin-create/mod.lykn`
  and `cli.lykn`
- `crates/lykn-cli/bundled/plugin-create/packages/plugin-create/templates/README.md`,
  `gitignore`, and `package-cli.lykn.tmpl`
- `crates/lykn-cli/tests/plugin_create.rs`
- `docs/guides/15-lykn-cli.md`

The ignored source evidence chronology/readback was copied to
[artifacts/execution-notes.md](artifacts/execution-notes.md). The requested
original logs were copied byte-for-byte under
[artifacts/evidence/initial/](artifacts/evidence/initial/) and
[artifacts/evidence/correction01/](artifacts/evidence/correction01/). The
canonical make-check remains cited at its source-owned ignored path; this
return does not duplicate that large passing log.

## Candidate checks

On `edc54b6d`, the captured focused run
`artifacts/evidence/correction01/focused-plugin-create-correction01-exact-scope.log`
exited 0: **5 passed, 0 failed/ignored/measured/filtered, 2.20s**. It builds
the copied bundled provider with ordinary `lykn build`, verifies its real
`.lykn.tmpl` assets, and invokes the ordinary compiled provider through `lykn
run` with template read permission and write permission only for the exact new
destination. The generated child has the source-only tree and Apache license.
Its four named DSL tests pass. Test resolution creates a real `deno.lock`, and
the generated ignore policy preserves that lock plus a later consumer-owned
`lykn.plugins.lock.json` while ignoring only `/target/` and
`/project.local.json`.

The focused run also records an empty DENO_DIR immediately before cold create
and the actual local analysis/cache inventory immediately afterward; it sees
no remote `Download https://` during creation. The inventory is recorded, not
compared for byte equality or tied to Deno's private layout. Predicate cases
run separately through the public Lykn function: valid name exits 1, and LF,
CR and CRLF names each exit 0. Native facade malformed cases cover leading
digit, uppercase, empty, missing name/path value and extra positional input,
all with status 2 and no writes. The direct ordinary-generator `bad!` rejection
and no-destination assertion remain separate from facade parsing. Inspect
receives and returns the exact native tail
`["inspect", "", "two words", "λ", "--frozen=false"]`, with null context.

`lykn check` passed on the three authored `.lykn` modules/fixtures (4, 8 and 3
top-level forms); `lykn lint` found no findings. `cargo fmt --all -- --check`
and `cargo clippy -p lykn-cli --all-targets -- -D warnings` exited 0.
`cargo package -p lykn-cli --list` exited 0 and includes the new provider
README/LICENSE, compiled inputs, templates/assets and test fixture.

The first captured unchanged canonical `env NO_COLOR=1 make check` on
`edc54b6d` is at `target/lykn/arc03-s01/make-check-edc54b6d.log`; it exited 0.
Its 49 Rust test-result records sum to **1,888 passed, 0 failed**; Lykn reports
**1,578 passed across 67 steps** and documentation **482 passed**. No warning
lines were present; the gate ended `All checks passed (build + lint + test)`.
`make check-cited-paths` exited 0 on committed HEAD: 64 documents and 601
historical citations accepted. CDC independent reproduction/row disposition
remains pending.

## Preserved failures and platform limit

The original first focused log records exit 101, 0/2: one diagnostic assertion
expected application prose but Clap rejected the malformed name first; the
other case hit Deno's empty-path parser error for a comma-containing grant.
The second original focused attempt was exit 101, 1/2: create succeeded, but
the test looked for the status line on stdout although that intermediate
version emitted it on stderr. These are history for candidate2f; the copied
original logs remain in `artifacts/evidence/initial/`.

Correction01's first attempt exited 101, 0/5: converting the throwing
`render-template` branch to `?` generated invalid JavaScript (`SyntaxError:
Expression expected` at embedded `mod.js:20`). Its second attempt exited 101,
0/5: a statement-only `(block ...)` could not satisfy `:returns :string`.
The final code uses a statement-position early guard followed by the returned
string expression. Both raw failing logs remain under
`artifacts/evidence/correction01/`. One intervening direct lint command
mistakenly named a `.lykn.tmpl` template and exited 2 with `not a .lykn file`;
subsequent checks named only the actual Lykn source files and passed.

The actual selected runtime receipt is Deno **2.9.6** on
`aarch64-apple-darwin` (V8 `15.0.245.2-rusty`, TypeScript `6.0.3`). The
corroboration invocation
`deno run --no-config --no-lock --no-prompt
--allow-write=/private/tmp/lykn-comma,,test` failed before the program with
`Empty path is not allowed`; the destination parent was empty afterward. The
original facade create with a comma-containing parent also exited 1 before
generator execution and created no project. The paired actual-version and
comma-flag logs are preserved under `artifacts/evidence/initial/`. Space and
Unicode parent paths pass. The documented doubled-comma escaping and exact
scopes remain; this selected-runtime failure is the bounded D-2612-DCOM
limitation, not a broad platform claim or successful comma create. No
permission broadening or runtime workaround was introduced.

The greeting asset's bytes are `Hello,\n`; the CLI trims the line ending and
the pure library inserts the separating space, producing the visible
`NAME: Hello, Ada!` behavior. This is the observed representation and output.

CDC's final source scan found two wording leftovers for S02 guidance ownership
at planning `b16d6c40`: guide15's opening phrase `bundled executable-plugin
reference`, and the child README's statement that inspect reads `LYKN` even
though this CLI reads only `LYKN_PLUGIN_CONTEXT`. Per CDC instruction they
remain unchanged in this S01 candidate; they did not trigger a second C01 gate.

## Nine-row CC attestation — proposed-done, all open

| Row | CC disposition | Evidence and remaining boundary |
|---|---|---|
| S01-01 | Attested; open | Required intake/readback and correction01 source identity recorded in `artifacts/execution-notes.md`; CDC review remains independent. |
| S01-02 | Attested; open | Copied binary, outside-checkout empty cwd and fresh DENO_DIR; cache inventory bracketed create, no remote download observed. CDC reproduction pending. |
| S01-03 | Attested; open | Shared foreground/context behavior, nested caller-relative path, exact native tail, space/Unicode success; Deno2.9.6 comma-path startup failure retained as D-2612-DCOM. |
| S01-04 | Attested; open | Existing dir/file/dangling-symlink preservation, malformed native argument/no-write cases, direct generator invalid name and partial-output behavior. CDC reproduction pending. |
| S01-05 | Attested; open | One embedded Lykn implementation/fixed templates, exact scopes, Cargo package inventory includes README/LICENSE and embedding inputs. |
| S01-06 | Attested; open | Normal build/test/dist, four named DSL cases, source/compiled CLI, library silence, asset denial, lock ownership, exact inspect tail and ordinary provider `lykn run`. |
| S01-07 | Attested; open | Real staged exports/descriptor/assets exercised by the focused suite; no S02 relocated-consumer claim. |
| S01-08 | Attested; open | Focused 5/5 and canonical gate green on edc; citations/package list passed. CDC reproduction is still required. |
| S01-09 | Attested; open | New provider/child docs and guide15 updated; two explicitly carried wording leftovers remain for S02 guidance. CDC row disposition and retrospective remain open. |

No acceptance or closure is claimed by CC. CDC owns independent verification,
final row disposition and the next planning step.
