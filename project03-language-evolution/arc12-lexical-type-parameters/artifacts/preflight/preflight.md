# L1 independent CDC preflight

2026-12-21. Assigned Sol 6.1/high CDC context, independent of implementation.
Owned output is `/private/tmp/lykn-pt-l1.d3UVPhLA/cdc` only. No product edits,
commits, promotion, dependencies, Python or mocks. All authored helpers,
orchestration, validators and evidence processing are Lykn. This records a
baseline and acceptance boundaries; it does not accept an implementation.

## Contract and pins

Read current source/Book AGENTS, accepted Project03 `parametric-delivery.md`
L1, Project11 Arc03 S02 `contract.md` and `syntax-decision.md`, S04
`acceptance.md`, and Project11 Arc04 PA-01 and neighboring rows. Reused the
already loaded collaboration/project-management, work-verification, testing,
Rust/JS and source Lykn skills; consulted current Guides 00, 05, 06, 09, 15
and philosophy. L1 is lexical type declarations, binder identity, proper-kind
and arity diagnostics, regular recursion and legacy preservation. Construction
and expected-instance inference remain L2, patterns/boundaries L3; producer,
generic callable and imported interface work have separate gates.

Actual clean baseline source:
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, branch release/0.6.x,
`ee48ef22b25b24bd97e9b6913c0c2dd5e60e9d3e`. Its fresh `bin/lykn` SHA-256:
`5566f43803430477692c39763f23331c1de5a59332ad7b6b67a76bfb42c2af1d`.
Actual clean Book `/Users/oubiwann/lab/cnbb/lykn` is
`c711761bd412c8b56eae98d3bad6c11a428c5488`. No implementation worktree was
built by this reviewer.

## Original behavior, independently executed

`probe.lykn` and `compile-public.lykn` exercise **37 actual sources**. Each
goes through the Public reader and the native reader/formatter, native check,
native checked and stripped compilation, strict Public, non-strict Public and
the browser compiler API. Each Public compilation and each successful emitted
program runs in its own actual Deno process. This avoids macro environment
state crossing source/mode boundaries. `verify-baseline.lykn` checks expected
route statuses and runtime outcomes, not just driver exit.

Fresh `target/baseline.json`, `baseline.log` and `verify-baseline.log` record:
**74 successful reader observations, 222 semantic-route observations and
45 runtime executions**. Of those executions, four expected non-strict
qualified-owner failures remain separately visible; 41 succeed. An initial
same-process probe is preserved as `target/shared-process-baseline.json` and
its log and is not authoritative for macro parity. A helper first used an
unsupported expression-position try and was corrected to function-tail try
before the valid replay; no product defect is inferred from that authoring
mistake.

* Both actual readers accept every proposed generic-head/application spelling
  in this population. Native formatting retains the list structure. Reader
  success does not establish generic semantics.
* Generic Box/Result declarations, regular/nested applications, duplicate and
  illegal binders, free/captured parameters, wrong arity/kind, changing and
  mutual recursion all fail before useful generic analysis on the release.
  Native and strict Public primarily reject the list-shaped type name. The
  new L1 tests must distinguish their actual intended reasons instead of
  accepting any nonzero status.
* **Nested baseline check gap:**
  `(func outer :args () :body (type (Box T) (Wrap :T value)) 42)` passes native
  check but native checked/stripped compile and Public/browser reject it.
  L1 must explicitly exercise nested declaration analysis in genuine code
  positions, with and without another ADT. Existing check success is not
  evidence that a nested declaration was validated.
* Monomorphic qualified constructors, an unknown monomorphic field name,
  a real owner named T, regular monomorphic recursion, ordinary `:where` data,
  a lexically bound call named `type`, a class method named `type`, and a let
  binding named `type` preserve successful strict/native/browser execution.
* **Public non-strict is distinct:** it emits legacy flat Some/None, not an
  Option namespace. Qualified programs compile but fail with ReferenceError;
  the real flat-constructor control succeeds. This is baseline mode behavior,
  not a newly attributed L1 defect. State/test that route's policy explicitly;
  do not count strict Source success as non-strict evidence.
* Typed-list bind/parameter applications and the L0 list-return negative
  remain rejected today. Proposed generic construction and phantom singleton
  uses are not supported merely because declarations begin parsing.

## Runnable migration census

`census.lykn` uses the actual Public reader and `git ls-files -z` over the
pinned language and Book roots. It reads every tracked `.lykn`/`.lyk` file,
and all lisp/lykn fences (including skipped negatives) in tracked Markdown
under `src/`, `docs/` and `skills/`. Zero-fence Markdown files remain in the
file inventory. `target/census.json` contains the selected file identities,
candidate forms and contexts; `census.log` reports **873 files, 1480 parsed
chunks, 101 raw type-form candidates, zero reader errors**.

There is **one raw non-atom type head**, `(type "number")` in
`test/fixtures/tail-try-contract/macros.lykn`. It is a raw object property pair
inside a macro's quasiquoted data, not a declaration and not an existing
generic consumer. It must survive the new rule. No applied list headed by
Option, Result, Box, List, T or E was found in the selected reader population.
That is a bounded named-candidate query, not a claim about all possible type
names or external code. The six list-return candidates remain one intentional
Book negative and five already unsupported FSCN tool sites.

Supplemental direct multiline rg across tracked source/test/compiler/guide
containers (`.lykn`, `.lyk`, `.js`, `.rs`, `.md`) found no `(type (` spelling
to migrate. Direct source inspection found existing monomorphic owner T
fixtures, confirming that T cannot globally become a reserved type parameter.
This static search supplements the reader population; it is not a dynamic
macro expansion census or a proof about third-party packages.

No supported generic-header consumer was found to rewrite. Preserve negative
fixtures and syntax-data roles separately. Do not widen the declaration rule
by recursively interpreting every list whose printed head is `type`.

## Binding and compatibility boundaries for final review

1. Parameters are `(declaration, ordered slot)` identities, matched by exact
   source spelling before JS identifier conversion. Reject empty head binders,
   keyword/qualified/wildcard/builtin/owner names and duplicate binders at useful
   spans. Distinct source binder spellings must not collide merely because JS
   conversion would choose the same value identifier: these are not values.
2. A generic declaration's nearest parameter shadows a visible monomorphic T
   only in its fields. It introduces no sibling/value/case/export name. Reject
   unresolved field names and sibling parameter capture for new generic heads,
   while preserving legacy unknown-name behavior for ordinary declarations.
3. Register owner/arity before fields. Resolve nested applications to actual
   owners and exact proper-type arguments. Reject primitives/parameters used
   as type constructors, bare unapplied generic owners, empty applications,
   arity drift, expanding/swapped recursion and held mutual recursion. Preserve
   exact owner and parameter order in admitted regular self-reference.
4. Keep L0 return/name failures and their smallest useful spans. Reader,
   formatter, expansion, native check/compile/strip and Public/browser analysis
   must agree on supported L1 schemas; test nested, shadowed, quoted, raw-object,
   class and kernel contexts. Source-preserving macros and quasiquoted keyword
   loss remain distinct; do not call QKEY failures correct L1 diagnostics.
5. **Reserve unsafe runtime uses until their receiving slice.** Accepting a
   declaration cannot silently expose old erased guards as generic checking.
   Cover direct generic constructors and zero cases, aliases of Box:Wrap,
   dynamic `(get Box "Wrap")`, bare owner/namespace escape, exports/type exports,
   and type applications in bind/function boundaries. A source-only schema
   stage should reject unsupported uses deliberately; exact planned stages
   remain L2/L3/M1. Neither missing inference nor a shared owner token may
   become implicit :any/unknown. Compare monomorphic equivalents positively.
6. The new generic head selects qualified owner semantics even if used only
   as annotation metadata. Do not leak parameters into runtime guards or
   create accidental flat constructors. New declarations and ordinary names
   such as `type`, T and :where must retain lexical/data distinctions.

The §10.8/Guide05 lesson must accurately describe schema-only progress while
construction is held. Do not present a runnable generic Some/None example as
implemented before the relevant runtime and inference gates. Existing readable
monomorphic examples remain valid controls. PA-01 L1 evidence cannot close
PA-02–07, the producer transition or the whole parametric project.

## Reproduction

Use the CDC directory as cwd and the exact prepared environment:

```sh
export PATH=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools:$PATH
export DENO_DIR=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/gate-deno
export XDG_CACHE_HOME=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/gate-cache
```

Compile each of `compile-public.lykn`, `probe.lykn`, `census.lykn` and
`verify-baseline.lykn` with the pinned actual `bin/lykn compile FILE -o
target/NAME.js`. These are research/contributor checks of the actual compiler,
not a replacement user toolchain. Then the exact real invocations are:

```sh
deno run --cached-only --config /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/project.json --allow-write=target --allow-run=/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/bin/lykn,/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools/deno target/probe.js /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/bin/lykn /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/project.json
deno run --cached-only --config /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/project.json --allow-read=/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x,/Users/oubiwann/lab/cnbb/lykn --allow-write=target --allow-run=git target/census.js /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x /Users/oubiwann/lab/cnbb/lykn
deno run --cached-only --no-config --allow-read=target/baseline.json target/verify-baseline.js
```

Helper compilation reports existing loop-reference unused-binding warnings;
actual selected observations and completed runtime executions establish that
those referenced helpers ran. No warning suppression or assertion stripping
was applied to the research helpers. Final acceptance awaits a separately
pinned implementation, its real gates and the paired Book review.
