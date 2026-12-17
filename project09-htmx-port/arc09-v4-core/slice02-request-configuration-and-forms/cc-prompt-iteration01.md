# CC implementation refinement01 — declaration boundaries and ShadowRoot

Issued2026-12-17 by CDC to existing main CC
`/root/htmx_v4_cdc/v4_a09_s02_cc`, explicitly GPT-6 Luna/high.
Own path: `arc09-v4-core/slice02-request-configuration-and-forms/cc-prompt-iteration01.md`.
Predecessor: preserved [cc-prompt.md](cc-prompt.md). Execute this correction and
return exact evidence to CDC. This is the first actual review-return refinement,
one of the shared five; it does not reset the slice. Original fixture preparation
continues in parallel. CRC remains distinct, Luna/high and no-fix; root alone
owns IAB. Main CC remains sole source integrator and frontend scratch author;
auxiliary CC retains backend/protocol/reader/README scratch ownership. You are
not alone: preserve all others' changes and all historical evidence.

Read this prompt, current [slice plan](slice-plan.md), [ledger](ledger.md),
preserved initial prompt and current Arc09 plan/ledger. Reconcile with the
already completed required-full source/guide intake before acting. Read the
[retained core checkpoint](artifacts/core-checkpoint01.md) and affected source,
kernel and emitted declaration/call boundaries. All initial ownership, case,
config, tool, source-language, commit and validation restrictions still apply.

## Exact reviewed input and consolidated findings

Source home remains
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`,
branch `codex/project09-arc09-core`. Inspect live HEAD/index/status and use
explicit cwd. No new worktree, substitute checkout or compiler repin.
Reviewed uncommitted runtime source SHA
`274d59c7fcdc3ffc9ebc698bfdf0b58c22ae3e4976ed800481ea0121a8c7c986`,
built runtime SHA
`2f9c964b86460a386f0dfcf9bf17bb6182a2c8c8d78262d9507025d5e96d9eb5`,
atop HCON commit `d3d4be70f3fdd580e265da0b0dfcd9c53f118c91`.
Exact bytes survive in the core-checkpoint archive and ignored attempt02 root.
Preserve every subsequent probe's inputs before editing/regenerating; do not
reconstruct missing earlier8d3d source.

Root's actual review found two deterministic blockers despite parser and
cold-import success. Correct them together, in owned surface source only:

1. Built JS `targetFor` near160 remains open until274, enclosing `triggerEvent`,
   `setHeader`, `extractResponseHeaders`, `parseTimeout`, `queryValues`,
   `javascriptContent`, `executeGuest` and `resolveAttributeObject`, which the
   module-level handler calls. Source `target-for` lacks a close near148 with a
   compensating close near245 at `resolve-attribute-object`; its selector branches
   also became statements instead of returning the native target. Correct form
   topology and return flow. Do not patch generated JS or the compiler.
2. Production `process(root)` always calls `processElement(root)`, reaching
   `element.hasAttribute` on genuine ShadowRoot before traversing descendants.
   Pinned upstream processes roots/descendants with optional element matching.
   Skip treating a non-Element root as an Element (e.g. native `nodeType===1`)
   while retaining its real descendant traversal. The required shadow fixture
   calls actual `htmx.process(shadowRoot)`; no button-only workaround or adapter.

Change only the owned runtime and corresponding already-owned frontend case.
Preserve native ctx/request/FormData identity, actual two-arg create/one-arg
handle pipeline, phases/cancellation/cleanup, synchronous HCON/conditional guest
Promise semantics, captured request channel and inherited/form/value behavior.
No new module, dependency, public entrypoint, broad API or later-owner behavior.
Unfinished original fixture cases remain required with disjoint ownership.

## Actual checks and return

All eight RFs remain open. This correction affects RF01–05/RF07 readiness and
RF08 evidence strength; RF06 complete case/config disposition also remains.
Use the initial exact pinned compiler0.6.0, Deno2.9.6, explicit PATH, owned cache
and native esbuild0.25.5 recipes. No bootstrap, install, bypass or identity edit.

- Snapshot exact source and actual affected graph before probes; focused source
  check/lint then real dependency build. Inspect kernel and whole generated
  module declaration/call graph, helper scope, native receiver/cell reads and
  branch returns. Show module-level helper declarations are reachable by their
  real callers, target selection returns the target, and native ShadowRoot
  descendant processing does not call Element methods on the root.
- Parse the entire real affected JS chain with the initial verified native
  nonbundle recipe; outputs are never served. Only after rebuilt graph and
  lexical review pass, run one existing real cold-import test. Preserve complete
  raw output, actual exits/warnings and failures before another correction.
- When both fixture patches are complete, sole CC integrates exact paths,
  commits with explicit paths/`git commit --only` and both contiguous standard
  trailers, then runs canonical full `make check` once, actual build/dist,
  staged consumer, prescribed Deno classic and final whole-chain/manifest gates
  from the initial prompt. No premature duplicate full gate.
- Return source/output/log paths/hashes, actual argv/cwd/permissions/exits,
  declaration/call/result evidence and remaining unrun work. Distinct CRC must
  review final frozen bytes before root's fresh upstream-first IAB/real asset
  status/type/hash/zero-ingress guard. No retry/reload, stale-evidence transfer,
  fabricated counts or full-slice acceptance from a syntax/import pass.

All authored implementation, fixture, helper, JSON/evidence-processing and
orchestration logic stays surface Lykn. Native direct CLI/fs/Git only; no
authored JavaScript/Node, Python, Ruby, Fennel or shell program, mock/fake
substrate or second implementation. Frozen guest expression literals remain
data only with exact upstream provenance. **No Python execution is permitted;
no temporary parity exception applies.** Keep generated output in owned ignored
target/scratch. No compiler work, source integration, push/publication/release,
remote CI, other arc or browser outside root's IAB.
