# CC: Arc08 Slice01 standard console package

Implement Project09 / Arc08 / Slice01 only. Operator Duncan authorized
Autonomous Mode 2026-12-14 America/Chicago, GPT-6.1 Sol/high CDC and GPT-6
Luna/high CC/reviewer. You are the single CC, explicitly GPT-6 Luna/high.
The independent reviewer is another context. You are not alone in this repo:
preserve others' changes and use only your assigned worktree.

Source is `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc08-slice01`,
branch `codex/project09-arc08-slice01-consl`, clean baseline
`78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a`.
Planning is `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch
`planning`. Governing slice directory is
`project09-htmx-port/arc08-consl/slice01-standard-console-package`.
Current assignment is `cc-prompt.md`. CDC owns every planning/closure mutation;
you own only source, its index/build outputs and this slice's
`artifacts/reproduction.md` plus necessary real evidence.

## Required-reading manifest and intake

Resolve installed skills from the current catalog. Read complete required
text with bounded outputs; recover omitted/truncated portions. Before edits,
record loaded items/revisions/extents and a concise source-cited contract
readback in `artifacts/reproduction.md`, connecting CS-01–06 to implementation
and actual checks. This is attestation, not acceptance. Missing binding input
blocks its dependent work; successful intake permits immediate execution.

1. **Required-full:** source `AGENTS.md`; this prompt, sibling `slice-plan.md`
   and `ledger.md` at their current planning state; source `skills/lykn/SKILL.md`
   and `docs/host-contract.md` at the baseline. These govern scope, exact public
   API, host writes, source-only policy, tests and authority.
2. **Required-section:** parent `arc-plan.md`, sections Public contract,
   Design and starting evidence, Slice breakdown (Slice01), Slice01 verification,
   Scheduling and acceptance. Later extras/helpers/adoption/docs contracts remain
   future work, not this implementation.
3. **Required-full:** installed `collaboration-framework`, `testing`,
   `work-verification`, `javascript-deno-guidelines` entrypoints. Follow their
   applicable routed guides; source AGENTS and Operator contract override
   generic default-export/tooling guidance. Load testing guides01/03 and
   work-verification guides01/02/05 in full.
4. **Required-section:** source guide00 Modules, JS Interop, `for-of` and
   `obj`; guide09 ID-07–09 and Lykn-specific anti-patterns; guide01 ID-07–09,
   ID-21, ID-25, ID-27–28; guide02 ID-09–10; guide06 ID-18–19; guide10 ID-08–09;
   guide15 ID-04d; guide16 relevant test DSL sections before tests. They establish
   actual spellings, native binding, passive import, package root and test idioms.
5. **Required-data:** inspect source `project.json`, Makefile `check`,
   `common-checks`, `test-suite` and full actual relevant test/build recipes;
   existing `packages/testing/deno.json`, `packages/browser/deno.json`,
   `test/surface/obj_test.lykn`, `fn-lambda_test.lykn`, `js-interop_test.lykn`.
   Retain exact baseline and changed-file population; no sampling of the final diff.
6. **Reference-only:** Arc07 Slice01 `artifacts/reproduction.md`, Browser ESM
   and classic delivery section, and Arc01 accepted packaging evidence. Use
   the real staged-copy/import-map route, not its unrelated ADT implementation.
7. **Conditional:** if a compiler/source defect blocks this contract, stop
   affected work and send CDC concrete reproduction and impacted rows. Do not
   implement compiler/Rust changes or widen scope. No Python exception exists.

## Binding policy and recipe

Research tooling authored for Lykn must use Lykn for all helper, script,
orchestration, validator, evidence-processing, JSON and command-construction
logic. Do not author such logic in Python, Ruby, Fennel, handwritten JS/Node,
or another language. Native shell/CLI is for direct invocation and simple
filesystem lifecycle only. **No Python execution is permitted.** Generated
output stays under ignored `target/`. No mocks, fake consoles/CLIs/services,
replacement host members or second implementations count as proof. Do not
change Git user.name/user.email or GIT_AUTHOR/GIT_COMMITTER identity variables.

1. Confirm branch/status and real Deno 2.9.6 on PATH from
   `/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime`. Build the actual
   compiler in this worktree (`make build-release` or its real recipe); use its
   `bin/lykn`, never another task's mutable binary.
2. Add `./lib/consl` to the actual root workspace and map `@lykn/consl` to
   `./target/lykn/build/consl/mod.js` for contributor tests. Create
   `lib/consl/deno.json`: name `@lykn/consl`, version `0.6.0`, root export
   `./mod.lykn`, runtime kind. Do not promise publication/types not established.
3. Implement only the 19 standard names from slice-plan in `lib/consl/mod.lykn`.
   Recommended: separate plain façade and enumerable getter descriptors in a
   `for-of` over native camelCase keys. Each zero-arg getter reads current
   `globalThis:console` once into local `host`, looks up its current method,
   returns `js:bind` of that method to `host`. Export façade as default.
   This sketch is uncompiled; use actual surface primitives from the guide.
   Binding: current member lookup, native receiver, exact variadic arguments,
   return/error propagation, passive import/member reads and no host writes.
   Native state is sole state. Do not cache native functions at import, add
   invocation wrappers/argument guards/coercion, clone arguments, polyfill,
   capture console output by replacing console members, or add dependencies.
   Private implementation mechanics preserving these contracts are your discretion;
   explain any improved recommendation on return.
4. Add focused real-host Lykn tests under `test/lib/`. Reuse the test DSL and
   actual `@lykn/consl` import. Exercise inventory, all native methods, extracted
   calls, default/omitted arguments, native output, shared count/group/timers,
   real errors and returns per slice plan. Use real Deno output and static
   generated-code inspection where the native host does not expose call identity.
   Mark observation limits honestly, not with mocks. Balance cleanup.
5. Run actual `lykn build` and `lykn dist`. Inspect staged manifest/root ESM
   and any `.d.ts`; do not mistake forwarding declarations for useful types.
   Copy the actual staged package into a newly owned `/private/tmp/lykn-p09-consl-*`
   consumer `target/consumer/package/`. Compile Lykn Deno/browser consumers
   importing `@lykn/consl` with its copied manifest import-map mapping.
   Run Deno fresh consumer and record no-import/consl-only real graphs plus
   source/compiler/runtime identities and dist/copied bytes' SHA-256.
6. Write a real Lykn loopback server for an isolated ESM browser page using
   a browser import map for `@lykn/consl` pointing to the SAME copied staged
   root, no bundler needed. Use noncolliding port 8128 or report collision.
   Page must use unique `consl-a08-s01` prefixes for native count, trace,
   severity, timer and formatting observations. Provide a Run checks button
   or a repeatable reload so root can attach native dev.logs capture first.
   Page must call all 19 actual native methods, cross direct/facade count/reset
   and timers, and expose exact success/error text in DOM. Retain real browser
   console events; no page-injected fake console or fake browser. Send CDC/root
   URL, server command/session, source paths, served root bytes/hash and exact
   expected visible result promptly. Root performs actual in-app CUA observation;
   your Deno success does not prove browser acceptance. Keep server alive for review.
7. Run final canonical `make check` (no duplicate docs gate) and preserve exits,
   test denominators, warnings, failures/retries/unrun checks. Scope excludes
   Rust/compiler, htmx/SSE, extras/helpers, docs/book/README/example rollout,
   other tasks/worktrees, and any remote/integration/publication action.

Commit only owned source paths using explicit `git commit --only` path list;
inspect the diff and identity availability first. Do not stage whole repo.
Both contiguous trailers are mandatory:

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

Sandbox escalation may be requested for authorized worktree/build/server writes;
never silently bypass checks. If automatic review rejects a necessary command,
report the exact action/reason and continue unaffected authorized work.

Return current assignment, source commit, full owned changed path list, intake
record, evidence per CS-01–06, exact commands/results/limits, browser URL/server
state, and unresolved findings. Do not mark ledgers accepted or write close/
verification records. CDC and distinct reviewer perform that work. Five
refinement iterations maximum; stop and report before scope or gate changes.
