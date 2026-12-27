# Discovery register

Append-only. Protocol in [`README.md`](README.md). IDs are permanent — never
renumber, never delete a row. Dispositioned and rejected entries stay: "we looked
at this and decided no" is information the next person needs.

Seeded 2026-07-24 from the session that closed arc06, so the format was tested
against a real corpus rather than designed in the abstract.

**Relocated 2026-07-25** from the gitignored `workbench/` into this tracked
home — the path five committed documents had already been citing
(`project-plan.md:313`, `:343`; `01-macro-entry-diagnostics/{slice-doc,
closing-report,cdc-verification}.md`). See `README.md` for the protocol and
the routing rule.

---

## ★ The systemic finding

### `D-2607-Z5KN` — the uncovered case is reliably the one that ships wrong

- **What:** We have several distinct ways for a green build to mean nothing, and
  in every instance below the *specific path with no coverage* is the path that
  shipped a defect. Four independent code paths in a single day.
- **How found:** `cdc-review` ×2, `dogfooding` ×2 — i.e. **both activities found
  it independently**, which is what makes it systemic rather than anecdotal.
- **Guess:** Highest of anything in this register. Every symptom below cost real
  time, and the class will keep producing them.
- **Kind:** `systemic` · **Status:** `open`

**The four instances:**

1. **`D-2607-H4TC`** — `write_effective_deno_config` rewritten three ways at once
   with **zero** test coverage → a silent overlay-drop regression. The causal
   chain is exact: no coverage → rewrite → silent defect.
2. **`D-2607-B8SY`** — a test **named** for a guard whose body asserted the
   opposite case. The ledger row, the commit message and the closing report all
   inherited a guarantee nothing checked. *A test that overclaims is worse than a
   missing test:* it converts absence-of-evidence into apparent-evidence at three
   documentation levels simultaneously.
3. **`D-2607-3VXM`** — threading tests assert compiled **shape**, never
   execution. Green forever while the code they describe cannot run.
4. **`D-2607-7RQD`** — the missing-directory case had no test in *either*
   compiler, and it is the case that shipped a confidently wrong hint.

**Why this is one finding and not four:** the shape is identical each time — the
untested branch is the defective branch, and nothing in `make check` could have
caught any of them, because `make check` was green throughout.

**Two more instances, added 2026-07-25** — same shape, one in test coverage and
one in documentation:

5. **`D-2607-2PQR`** — cross-compiler threading parity rests on **two** test
   cases, neither of which covers the keyword-step path DD-18.1 changed in both
   emitters. The implementations happen to agree; nothing checks that they do.
6. **`D-2607-V8DM`** — a register row quoted compiled output it had
   *transcribed* rather than *re-run*, and the quote was wrong. The line nobody
   executed is the line that is wrong — now demonstrated in prose as well as
   code.

**Disposition needed.** Candidate structural moves, in rough cost order: audit
for other shape-only assertions (cheap, direct from #3); require a coverage
statement in the ledger row of any function being materially rewritten (process,
free); execute `examples/` in CI (kills `D-2607-P4WQ` too). **Do not close this
by fixing the four symptoms** — they are already fixed. It closes when the
*generation rate* drops.

---

## Systemic

### `D-2607-P4WQ` — nothing executes the examples

- **What:** No test target runs `examples/*.lykn`. `make check` runs the corpus;
  `make test-docs` runs fenced blocks under `docs/`. `examples/` is in neither.
- **How found:** `dogfooding` · **Guess:** High — this is *why* `D-2607-K9RT`
  survived the life of the language. **Kind:** `systemic` · **Status:** `open`
- **Symptoms:** `D-2607-K9RT`
- **Note:** Structural fix beats vigilance. Executing examples in CI kills the
  class at once and needs no ongoing discipline.

### `D-2607-3VXM` — shape-assertions stand in for execution

- **What:** `test/surface/threading_test.lykn:25` asserts
  `"(->> items (filter pred) (map f) (reduce g init))"` nests correctly — and
  passes green while that code cannot run. Any macro tested only by shape can be
  green and broken.
- **How found:** `dogfooding` · **Guess:** High, and broader than threading —
  worth sweeping all of `test/surface/`. **Kind:** `systemic` ·
  **Status:** `open` · **Parent:** `D-2607-Z5KN`

### `D-2607-2PQR` — cross-compiler threading parity rests on two test cases

- **What:** `crates/lykn-lang/tests/cross_compiler.rs:144-145` is the *entire*
  JS/Rust parity surface for threading — `cross_test!(cross_thread_first,
  "(-> x f g)")` and `cross_test!(cross_thread_last, "(->> x (f a) (g b))")`.
  Bare symbols and one plain call. **No keyword-step parity test**, though
  DD-18.1 changed the keyword path in *both* emitters (Phase 2 and Phase 3).
  Nothing compares the two on `(:method args)`, namespaced heads, or
  `some->`/`some->>`.
- **How found:** `audit` — building the Rust compiler to settle whether `->>`
  existed there too, after the operator surfaced conflicting accounts.
- **Guess:** Medium as defect risk, **high as explanation.** The two do agree
  today — 14/14 in `project03-language-evolution/slice03-threading-macros/data/parity-transcript.txt`
  — but the thinness is *why* a JS-only check felt sufficient to the surveying
  session, and `AGENTS.md` states the obligation outright: *"Changes to the
  grammar should be reflected in both."*
- **Kind:** `gap` · **Status:** `open` · **Parent:** `D-2607-Z5KN`
- **Suggested:** promote the 14 transcript cases into `cross_compiler.rs`. They
  exist, they pass, and they already cover keyword steps, namespaced heads,
  `some->`/`some->>` and `as->`'s silent miscompile. Converts a transcript into
  a regression gate.

### `D-2607-V8DM` — a correct finding degraded, in retelling, into a false one

- **What:** `dogfooding-friction-log.md` F-1 found, correctly, that **the
  collection prelude is missing** — *"`->>` is a purely syntactic macro… `filter`,
  `map` and `reduce` do not exist."* Downstream, that travelled informally as
  ***"`->>` is not implemented"*** — a different claim, and false. `->>` is
  implemented correctly in **both** compilers (14/14 parity).
- **How found:** `operator` — Duncan held three accounts of `->>` side by side
  and asked which to believe. Reconstruction showed **all three agreed**; the
  contradiction lived entirely in the summaries.
- **Guess:** Medium-high, and structural. The tracked artifacts were *precise* —
  F-1 is precise, `D-2607-K9RT` is precise. The drift happened in the informal
  channel between them, which no register can police. Cost: a session re-derived
  a settled fact and nearly wrote a false one into a planning tree.
- **Kind:** `systemic` · **Status:** `open` · **Parent:** `D-2607-Z5KN`
- **The sharper half:** F-1 said `even?` maps to `evenQMARK`. It maps to
  **`isEven`**. `D-2607-K9RT` **transcribed** `evenQMARK` from F-1 and it sat in
  this register unchecked. The register did not merely fail to stop the drift —
  **it propagated an error from its source document.** Corrected at both sites
  2026-07-25 as annotations, not silent rewrites.
- **Candidate disposition:** when a register row quotes *compiled output*, that
  quote is a claim about the code and owes the same evidence strength as any
  other — **re-run, not transcribed.** `D-2607-Z5KN`'s thesis applied to
  documentation.

### `D-2607-L7BX` — `project03-language-evolution/` is absent from `main`, with debris that makes it look present

- **What:** The 0.7.0 planning tree exists only on `release/0.7.x`. On `main`,
  `project03-language-evolution/` holds two **empty, untracked** directories
  (`02-packaging-strategy/artifacts`, `.../evidence`) and nothing else. An `ls`
  suggests a sparse tree; `git ls-files` shows no tree at all.
- **How found:** `audit` — locating the home for `03-threading-macros`.
- **Guess:** Low-medium as a hazard, but it is the **`workbench/` failure shape
  in miniature** — a path resolving on disk and not in git, in the directory
  where planning artifacts are meant to be findable. `D-2607-D3NL` is the same
  class at scale.
- **Kind:** `trap` · **Status:** `open`
- **The mirror problem, and the one with teeth:** `docs/ecmascript-2025/` (the
  42-file ES2025 corpus, `0a4b138`) is on **`main` only**. Units under
  `project03-language-evolution/` live on `release/0.7.x` and therefore **cannot cite it
  with a path that resolves on their own branch** — which `AGENTS.md` requires
  and `make check` enforces. Found the hard way: `03-threading-macros`'
  reproduce command was written against `../../ecmascript-2025/…` and did not
  resolve. ~~**Operator call:** cherry-pick `0a4b138` onto `release/0.7.x`, or
  accept a cross-branch note in every unit that uses the corpus.~~
  **RESOLVED 2026-07-25 — `release/0.7.x` was rebased onto `main`, which
  carried `0a4b138`.** The corpus is now on all three branches (42 files each:
  `git ls-tree -r --name-only <branch> -- docs/ecmascript-2025 | wc -l`), the
  in-branch `../../ecmascript-2025/…` path resolves, and `inventory.md` §9 +
  ledger R-1 are amended to use it. **The mirror problem is closed.**
- **Also:** `backlog/owed-0.7.x-rows.md:4` named the worktree
  `.workdirs/release-0.7.x`; the actual path is `.worktrees/0.7.x`. Fixed
  2026-07-25.
- **UPDATE 2026-07-25 (same day):** the operator **committed `backlog/`**
  after this row was written — it is now tracked on both `main` and
  `release/0.6.x` (3 files each, identical), so the six rows added by
  `03-threading-macros` are genuinely `routed`. ~~The *branch-split* half of
  this row stands: `docs/ecmascript-2025/` is still `main`-only while
  `project03-language-evolution/` is still `release/0.7.x`-only.~~ **Amended later the
  same day by an independent CDC pass:** only *half* of that still stands.
  `docs/ecmascript-2025/` is **no longer** `main`-only (the rebase; see the
  struck bullet above). `project03-language-evolution/` **is** still `release/0.7.x`-only
  — that is this row's surviving primary claim, and it is fine: the 0.7.0
  planning tree *should* live on the 0.7.x branch under the new rule. What was
  wrong was the *debris* on `main` implying otherwise.
- **Structural fix adopted:** `AGENTS.md` now carries a **"Which branch do I
  write to?"** section (confirmed with the operator 2026-07-25) — `main` changes
  by rebase/merge only; 0.6.0 work is authored in `.worktrees/0.6.x/`, 0.7.0
  work in `.worktrees/0.7.x/`, and cross-cutting artifacts (this register, the
  DDs) are owned by the **active release branch**, currently 0.6.x. That removes
  the guesswork that produced this row and the two failures beside it.

### `D-2607-K4WT` — the double-return path fires on four heads, not one

- **What:** ID-32 records that a typed `fn` ending in an explicit `(return X)`
  emits `return return X`. The guard responsible lists **four** heads, so
  `(throw X)`, `(break)` and `(continue)` in the same position emit
  `return throw X;` / `return break;` too. Only the `return` case was ever
  written down.
- **Where:** `crates/lykn-lang/src/emitter/forms.rs`, `is_valueless_last_expr`
  — `if matches!(head, "return" | "throw" | "break" | "continue") { return false }`
  (→ not valueless → gets wrapped). JS reaches the identical behaviour by
  **omission**: `STATEMENT_ONLY_HEADS` (`packages/lang/surface-helpers.js:26`)
  simply does not list them, so `wrapReturnLast` wraps.
- **How found:** `cdc-review` — the arc15 slice04 liveness re-check.
- **Guess:** Low-medium. The output is invalid JS, so it fails loudly at parse
  time rather than miscompiling silently — the *"compiles ≠ valid output"*
  genus, not arc15's charter. Cheap to fix, and plausibly one edit for all four.
- **Kind:** `bug` · **Status:** `closed` →
  `project02-language-toolchain-alignment/arc15-surface-syntax-traps/slice04-sibling-traps/closing-report.md`.
- **Parity note worth keeping:** the two backends *behave* identically and
  *reason* differently — Rust names the heads in an explicit `matches!`, JS
  omits them from a list. A fix must touch both, and the JS side carries no
  record of why the heads are treated this way.
- **Evidence:** source read at `e77ebcf`, both backends. Runtime behaviour of
  the emitted JS was originally **inference**; slice04 executed the probe on
  2026-08-08, then fixed both emitters so `return`/`throw`/`break`/`continue`
  are not wrapped as returned expressions. Residual `break`/`continue`
  illegality is ordinary JavaScript control-flow validity, not `return <head>`.

### `D-2607-N6HS` — the string-escape gap is every escape, not `\uNNNN`

- **What:** ID-33 says lykn does not process `\uNNNN`. Both readers in fact
  implement exactly four escapes — `\n`, `\t`, `\\`, `\"` — and pass
  **everything else** through as the bare character. `"\r"` becomes the letter
  `r`; `"\u2026"` becomes `u2026`. Also affected: `\0`, `\b`, `\f`, `\v`,
  `\xNN`, `\'`, `\u{…}`.
- **Where:** `crates/lykn-lang/src/reader/lexer.rs:212-217` (`read_string`,
  catch-all `Some(c) => value.push(c)`); `packages/lang/reader.js:61`
  (`readString`, catch-all `else value += esc`).
- **How found:** `cdc-review` — the arc15 slice04 liveness re-check.
- **Guess:** Medium-high. Silent, no diagnostic, and the result is a
  plausible-looking string that will read as a typo in someone's data rather
  than a compiler gap. This *is* arc15's class.
- **Kind:** `trap` · **Status:** `closed` →
  `arc15-.../slice04-sibling-traps/closing-report.md`.
- **Good news for scoping:** the two readers are in **exact parity** — same four
  escapes, same catch-all — so a fix lands symmetrically with no divergence to
  reconcile first.
- **Closure:** slice04 taught both readers the standard escape set
  (`\r`, `\0`, `\b`, `\f`, `\v`, `\/`, `\'`, `\xNN`, `\uNNNN`, `\u{...}`) and
  rejects malformed or unknown escapes instead of silently dropping the
  backslash. The guide entry was re-scoped in the same slice.

### `D-2607-3XKP` — a build flag silently changes what a function returns

- **What:** the `fn` return-wrap was gated on `has_type_checks`, which is
  `!ctx.strip_assertions && <params are typed>`. So a typed multi-statement `fn`
  that returns correctly in a normal build **returns `undefined` under
  `--strip-assertions`** — the wrap is skipped, the arrow gets a block body, and
  the value is discarded. The liveness note also described untyped
  multi-statement `fn` as the same silent class; the 2026-08-08 execution probe
  corrected that premise for current 0.6.x: JS rejects `(fn (x) ...)`, while
  Rust mis-lowers it as a bad plain call. That mismatch is tracked separately
  as `D-2608-H7FN`.
- **Where:** `emitter/forms.rs` `emit_fn_expr` (the `else` arm →
  `items.extend(emitted_body)`) + `codegen/emit.rs` `emit_arrow`
  (`body.len() > 1` → `emit_block_body`). JS: `classifier.js` `case "Fn"`,
  the `typeChecks.length > 0` test.
- **How found:** `cdc-review` — the arc15 slice04 liveness re-check. Stated in
  ID-32's guide rationale almost in passing; the source confirms it and it is
  the most dangerous item the re-check found.
- **Guess:** **High.** Silent, value-destroying, and *conditional on a build
  flag* — so it can pass every test in a normal build and fail in a stripped
  one. Worse than the trap ID-32 is named for.
- **Kind:** `trap` · **Status:** `closed` →
  `arc15-.../slice04-sibling-traps/closing-report.md`.
- **Parent:** `D-2607-Z5KN` — **zero test coverage in either compiler**
  (`grep "return return"` → 0 hits; no escape-gap test either). Another
  instance of *the uncovered case is the one that ships wrong*.
- **Evidence:** source read at `e77ebcf`, both backends; runtime claim was
  **inference** until slice04. The 2026-08-08 probe reproduced the stripped
  Rust `undefined` return, then verified `--strip-assertions` emits `return y`
  and runs as `2`.

### `D-2608-H7FN` — Rust mis-lowers bare-parameter `fn` instead of rejecting it

- **What:** current docs and JS behaviour require typed `fn` parameters:
  `(fn (x) ...)` should be a surface compile error. The 2026-08-08 slice04
  probe found that JS rejects the shape, but Rust compiles it as a plain call to
  `fn(...)`, yielding runtime `ReferenceError: fn is not defined`.
- **Where:** Rust's recursive surface classification path does not reject this
  nested `fn` form before emitter/codegen fallback. The direct classifier
  helper already errors on non-keyword parameter entries; the missing piece is
  applying that rejection on the nested compile path.
- **How found:** `cc-implementation` — arc15 slice04 execution probe.
- **Guess:** Medium. This is a loud failure rather than a silent miscompile, so
  it is outside slice04's fixed silent-return headline, but it is a compiler
  parity and language-safety defect.
- **Kind:** `bug` · **Status:** `closed` →
  `project02-language-toolchain-alignment/arc15-surface-syntax-traps/slice05-nested-fn-param-validation/closing-report.md`.
- **Parent:** `D-2607-Z5KN` — the direct case was not covered by cross-backend
  execution tests.
- **Closure:** slice05 added a resolved pre-classification Rust validator for
  nested `fn`/`lambda`/`genfn` parameter-list errors, wired through both
  `lykn compile` and `lykn check`. JS already rejected the shape and is now
  pinned by a focused regression. The older labelled-`fn` non-param arity
  residual remains separately documented and unchanged.

### `D-2607-W2FJ` — the governance document cannot satisfy the rule it carries

- **What:** `AGENTS.md`'s cited-path rule says every citation must resolve on
  the document's own branch. `AGENTS.md` is byte-identical on every branch by
  its own design, and it carries **eight** citations that cannot resolve on
  `release/0.6.x`: `project03-language-evolution/` (0 files there — the routing table's
  own target), `workbench/` (0 — the rule naming it is *"workbench is scratch,
  nothing durable, nothing cited"*), `.worktrees/0.6.x/` and `.worktrees/0.7.x/`
  (0 — worktree roots are git plumbing, never tracked content), plus skill paths
  the document itself marks conditional.
- **How found:** `cc-review` — CC ran the L-7 gate against `AGENTS.md` and it
  fired correctly on all eight.
- **Guess:** Medium. Not a defect in the *code*; a defect in **my spec**. The
  `02-artifact-homes` ledger amendment (point 4) asserted `AGENTS.md`'s
  citations must resolve on *all* branches — the strictest possible reading —
  without walking what `AGENTS.md` actually has to say. A routing table's job is
  to name places that do not exist here. **The rule as written outlaws the
  document that carries it.**
- **Kind:** `bug` (in the spec) · **Status:** `open — operator decision`
- **Proposed fix (CC's, endorsed by CDC):** exempt a sibling release's planning
  tree **only when that tree is absent from `HEAD` entirely**. *A missing root
  is a branch-ownership fact; a missing leaf under a present root is a bug.*
  That keeps the teeth — a typo'd path under a tree that **does** exist still
  fails — while accepting the branch-ownership reality the rule itself created.
- **Lesson, same shape as the ones this register keeps recording:** I wrote
  point 4 as a *consequence* of "AGENTS.md is byte-identical everywhere" and
  never opened `AGENTS.md` to check what that consequence implied. *A
  consequence is a claim about a path you have not walked* — the fourth instance
  this week, and the first where the unwalked path was my own rule.

### `D-2607-Q8LM` — the commit discipline guarantees a red gate mid-session — **CLOSED**

- **What:** Two rules adopted the same day interact. (1) The L-7 gate resolves
  citations against `git ls-tree HEAD`, so a file present in the working tree
  but uncommitted **fails** — deliberately, because that *is* the original
  register bug. (2) `AGENTS.md`'s branch rule makes commits the operator's and
  CC's, never a remote CDC session's. **Therefore any CDC session that writes a
  document citing a sibling it also just wrote leaves the gate red until the
  operator commits.** It is not a false positive and not a race — it is the two
  rules composing.
- **Where, on the day it landed:** `slice04-sibling-traps/liveness-recheck.md`,
  written by CDC and cited from `arc-plan.md`, `discoveries.md` **and CC's own
  `02-artifact-homes/closing-report.md`** — so the report announcing the gate
  extended the condition the gate reports. Nobody did anything wrong.
- **How found:** `cc-review`, within hours of the gate landing.
- **Guess:** Low as a defect, **high as a process fact.** If it is not named, the
  next session sees red on a clean checkout-plus-work and "fixes" it by
  weakening the gate.
- **Kind:** `gap` · **Status:** `open — operator decision`
- **The three options, and CDC's read:**
  1. **Accept red-until-commit as normal** *(recommended)*. The gate's contract
     becomes *green at `HEAD` after the operator commits*, not *green
     continuously*. A dirty tree reading red is arguably **correct** — the
     citations genuinely do not resolve for anyone else yet.
  2. Have CDC avoid citing newly-written siblings. Rejected: that is
     spec-softening — it makes the documents worse to keep a check quiet.
  3. Move the gate to pre-commit rather than `make check`. Costs the CI signal.
- **RESOLVED 2026-07-25 (operator): option 1 — accept red-until-commit.** *"A
  good, strong stance that will keep us disciplined."* The contract is **green
  at `HEAD` after the operator commits, not green continuously.** Landed in
  `AGENTS.md` on all three branches, next to the gate, together with the
  explicit prohibitions: never weaken the gate, never drop a citation, and
  **never avoid citing a new sibling to keep the gate quiet** — that last is
  spec-softening, making documents worse to keep a check happy.
- Also landed the sibling convention (CC's item 3, CDC-endorsed): *documents
  that discuss dangling paths cite them in fenced blocks, not inline code* —
  convention, not mechanism, preserving `Makefile:308`'s standing position
  against inline suppression.
- **Status: CLOSED (repaired — the rule now says what the behaviour is).**

### `D-2607-5TDW` — the gate found 14 real defects on a branch it was never tuned against

- **What:** Run on `release/0.7.x`, the L-7 gate reported **14** citations that
  resolve for nobody: 0.7.0 ledgers and slice-docs citing
  scripts/probe-threading.js, scripts/build-catalog.py, `evidence/`,
  `artifacts/` — none of them in any branch's git. **Two are ledger rows citing
  their own evidence**, which is the strongest possible form of the defect: a
  verification row whose verification cannot be opened.
- **Where:** `release/0.7.x`, `project03-language-evolution/` units. Enumerated in
  `project02-language-toolchain-alignment/arc16.1-artifact-homes/slice01-artifact-homes/closing-report.md`.
- **How found:** `cc-review` — CC ran the gate cross-branch unprompted.
- **Guess:** Medium-high, and **this is the row that justifies the gate.** It
  was specified from a `workbench/`-shaped problem on 0.6.x, tuned against
  nothing on 0.7.x, and immediately found live defects there — including the
  `evidence/`/`artifacts/` empty untracked directories already recorded as
  debris under `D-2607-L7BX`.
- **Kind:** `bug` · **Status:** `open` — owed to `release/0.7.x`; **not**
  `routed` until a 0.7.x-side home exists and contains them (the rule).
- **Note:** CC deliberately did not fix these — right call, they are another
  branch's work — and deliberately wrote no register rows for any of today's
  findings, to avoid racing a concurrent CDC session editing this file. Also the
  right call. These three rows are CDC's, written after that session (mine)
  finished.

### `D-2607-8HTN` — a routing row named an owner instead of a home

- **What:** The 0.7.x BACKLOG recorded the Lykn Book as "owned by the Book
  project." No such project was ever instantiated. The work read as handled for
  three months.
- **Where:** `release/0.7.x` → `project03-language-evolution/BACKLOG.md:290`
- **How found:** `audit` · **Kind:** `systemic` · **Status:** `routed` →
  project-plan v1.34 records the rule: *a routing row must name a home that can
  be opened, not an owner that might someday exist.*

### `D-2607-QZ62` — an arc-plan went stale while five slices closed under it

- **What:** `arc06/arc-plan.md` still said "slice02 is the next work" while
  slices 02–05 had closed and 06/07 were committed. Caused by recon-first
  scoping: every slice after 02 was scoped against recon output, so nobody
  re-read the plan.
- **How found:** `cdc-review` · **Kind:** `systemic` · **Status:** `routed` →
  arc-plan v1.3, lesson in §2 (re-reconcile at each slice close, not only at arc
  close).

---

## Held for design

Discoveries whose *fix* is a language decision, parked pending the language-design
discussion. **Logged so the pending conversation is durable, not to pre-empt it.**

### `D-2612-WHER` — future `:where` constraints, type classes, traits and bounds

2026-12-20 · Operator · Kind: gap · Severity guess: low for the first
rank-1 release · Status: held-for-design.
See the [canonical Project11 note](../project11-adt-research/artifacts/where-constraints.md)
for the clause position, SortedSet, HashMap, search, maximum, JSON and
multi-parameter conversion examples. Reopen with a concrete consumer
and an explicit-argument comparison. No global keyword reservation.

### `D-2607-K9RT` — the flagship `->>` example cannot run

- **What:** `(->> items (filter even?) (map double))` expands to
  `map(double, filter(isEven, items))`. **`filter`, `map` and `reduce` do not
  exist** — no prelude, no stdlib. Compiles clean, throws `ReferenceError`.
  *(Corrected 2026-07-25: this row said `evenQMARK`, transcribed from
  `dogfooding-friction-log.md` F-1. The mapping is `isEven`, verified in both
  compilers. See `D-2607-V8DM` — the row was transcribed, not re-run.)*
- **Where:** `docs/guides/00-lykn-surface-forms.md:678` and `:697`;
  `examples/surface/threading.lykn:33-37`.
- **2026-12-14 runtime confirmation:** Before the datum-last example
  can run, `lykn run examples/surface/threading.lykn` exits 1 at the
  first thread-first exercise with `ReferenceError: str is not defined`.
  The generated line begins `const greeting = str.slice(str.toUpperCase(str.trim(...))`.
  CDC reproduced the same failure with the real release CLI at
  `fede5999b6b40bc4e35637e7edf95ae759445345` and the scoped-let
  source candidate `b26a9877eae6f6bf3d20bf257d5c5fa713807b7b`.
  The failing form is byte-identical in both versions. The scoped-let
  slice retained the whole release example at final pin `92b9854d`.
  This adds an earlier failure witness to the existing example debt.
- **How found:** `dogfooding` — asked "where does `filter` come from?" while
  writing the first fold in `fences.lykn`.
- **Guess:** High. Not stale — *never true*. Teaches Clojure muscle memory to
  people writing JavaScript, in the most-read reference guide.
- **Kind:** `trap` · **Status:** `held-for-design`
- **Caused by:** `D-2607-P4WQ`, `D-2607-3VXM`
- **The design question:** JS collection APIs are methods on the receiver, so
  `->` + method-threading is the real idiom and `->>` has little natural to point
  at. Ship a collection prelude (making `->>` earn its place), or demote `->>` in
  the docs? The doc fix is 0.6.0-cheap either way; the prelude is a language call.
- **EVIDENCE BASE, 2026-07-25 — this row now has one.**
  `project03-language-evolution/slice03-threading-macros/` (on `release/0.7.x`) censused all
  **489** ES2025 built-ins and **214** host callables. Headline: **417 of 489
  (85%)** cannot distinguish `->` from `->>` at all; of the **48** that can, it
  is **37 datum-first : 2 datum-last** (the two being `BigInt.asIntN/asUintN`).
  The host tier is where thread-last actually lives — 18 operations, all either
  *configured operators* (WebCrypto) or *keyed sinks* (`Deno.writeTextFile`,
  `Headers.set`). Conclusion: `->>` has a real but **terminal, one-step** domain,
  not a pipeline one. Recommendation is *keep `->>` and re-scope the docs; ship
  `as->` (`D-2607-3KTP`); do **not** ship a datum-last prelude* — the last is
  coupled to `01-treeshake-audit`, since a prelude needs runtime functions in
  compiled output. **Still `held-for-design`:** the unit supplies evidence, the
  language-design conversation owns the call.
- **Also settled:** `->>` *is* implemented, correctly, in **both** compilers
  (14/14 byte-identical parity). The "not implemented" reading was a retelling
  artifact — `D-2607-V8DM`.
- **2026-12-26 follow-up** · [Project21 Arc01 S04](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/s04-composition.md)
  repaired the named examples locally at 154f9fca. All four routes
  produced HELLO, 300 for the transformed evens and TULSA for the
  address. The data-last functions are local definitions. The guide
  and Book check observable argument order. A collection prelude and
  wider style policy remain separate design decisions.

### `D-2607-W7KD` — no idiomatic answer for accumulate-over-a-sequence

- **What:** The most common shape in text processing has no documented spelling.
  `bind` is immutable, `cell` is discouraged, `reduce` doesn't exist, no guide
  shows a fold. Worse: the SKILL's own generator example uses
  `(for (let i start) …)` — kernel `let` — while its anti-patterns table bans
  exactly that. **The guides model the thing they prohibit.**
- **How found:** `dogfooding` · **Guess:** Medium-high — every non-trivial
  program hits this in its first hour. **Kind:** `gap` ·
  **Status:** `held-for-design`
- **Note:** The *doc* half (an "Iteration and accumulation" section ranking
  method `:reduce` → recursion → `cell` → kernel loop) can land without the
  design call. The design call is whether a fold primitive should exist.
- **2026-12-26 follow-up** · The local `sum-from` in the repaired
  [threading lesson](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/s04-composition.md)
  demonstrates a receiver-based reduce with an explicit initial value.
  This leaves the wider accumulation guidance and fold decision open.

### `D-2607-XXXX` — PLACEHOLDER: further `fences.lykn` discoveries pending

- **What:** The operator has additional discoveries from the `fences.lykn`
  dogfooding work that he wants to raise **after** a language-design discussion.
  This row exists so the *existence* of that pending conversation is durable.
- **How found:** `dogfooding` · **Status:** `held-for-design` ·
  **Owner:** the language-design chat
- **Source material:** `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/design/dogfooding-friction-log.md`
  (relocated 2026-07-25 from the book repo's gitignored `workbench/book-audit/`;
  the `fences.lykn` tool it came from is tracked in the book repo)
- **Replace this row** with real IDs once the discussion happens. Do not close it
  until they exist.

### `D-2608-XPRT` — inline exports plus `mod.lykn` exports need one coherent story

- **What:** CC's external-library dogfood project followed the current SKILL
  guidance and wrote exported definitions inline, e.g. `(export (func
  collect-valid-records ...))`. The operator rejected that as the long-term
  module style: Lykn modules should put their exports at the top, so the public
  API is visible before implementation bodies. A follow-up read of the same
  dogfood project found a second export list in `mod.lykn`:
  `(export "./record-shape.js" (names ...))`. The design task must explain
  whether definition-site exports plus entrypoint re-exports are both required,
  duplicated by accident, or intentionally separate concepts.
- **Where:** `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/design/dogfooding-friction-log.md`
  F-7 records the dogfood example and the desired top-of-module shape.
- **How found:** `operator` + `dogfooding` — CC's generated utility-library code
  exposed the current style in realistic module code.
- **Guess:** High for the book surface. This may be a large language/compiler
  change, but the decision must happen before arc16 writes the 0.6.0 book
  examples; otherwise the book will normalize a shape the operator does not want
  to teach and may accidentally teach two export declarations where one should
  be enough.
- **Kind:** `gap` · **Status:** `held-for-design`
- **Design question:** choose the top-of-module export syntax and semantics
  before the book pass. Candidate shape: `(exports name other-name predicate?)`
  followed by ordinary `(func ...)` / `(bind ...)` definitions. The final design
  needs to specify ordering, duplicate/missing export diagnostics, whether
  `mod.lykn` re-exports are a package-entrypoint layer or redundant with module
  export declarations, JS emitted names for predicates, and whether inline
  `(export (func ...))` remains accepted, deprecated, or rejected.
- **Routing:** arc16 must include this as a pre-draft language-surface decision.
  If the chosen syntax is not supported, route the compiler work to arc10 or a
  new 0.6.0 language-surface slice before arc16 closes. Do not close this row by
  rewriting examples around the current inline wrapper.
- **Active route:** arc16 slice04
  `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice04-language-surface-runway/`
  is open to land or explicitly defer this for 0.6.0.

### `D-2608-LBND` — repeated local binds need a grouped let-style binding surface

- **What:** CC's external-library dogfood project used several consecutive
  local `(bind name value)` forms to normalize one record. The operator rejected
  that as the only durable local-binding shape: when a module needs several
  derived locals, Lykn should support a grouped let-style binding surface.
- **Where:** `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/design/dogfooding-friction-log.md`
  F-8 records the example and candidate grouped form.
- **How found:** `operator` + `dogfooding` — realistic normalization code made
  the repeated-binding shape visible.
- **Guess:** High for the book surface. Validation, parsing, and normalization
  examples will hit this constantly; without a grouped form, the book either
  teaches verbose sibling binds or invents prose around a missing Lisp idiom.
- **Kind:** `gap` · **Status:** `held-for-design`
- **Design question:** choose the grouped local-binding syntax and semantics
  before the book pass. Candidate shape: `(bind name expr name2 expr2 ...)`, but
  the final design must settle simultaneous vs sequential binding, body
  placement, shadowing and duplicate-name diagnostics, whether this extends
  `bind` or introduces `let`/`let*`, and how it interacts with the existing
  "bind for all values" rule.
- **Routing:** arc16 must include this as a pre-draft language-surface decision.
  If the chosen syntax is not supported, route the compiler work to arc10 or a
  new 0.6.0 language-surface slice before arc16 closes. Do not close this row by
  telling authors to keep writing repeated sibling binds.
- **Active route:** arc16 slice04
  `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice04-language-surface-runway/`
  is open to land or explicitly defer this for 0.6.0.

### `D-2608-COND` — nested validation conditionals need a flatter branch surface

- **What:** CC's external-library dogfood project expressed ordered validation
  as deeply nested `?` forms: check one invalid case, return `ShapeErr`, else
  nest the next invalid case, and so on until the final `ShapeOk`. The operator
  flagged the deep repetition as a syntax smell: repeated nesting of the same
  branch form indicates the surface likely needs a flatter construct.
- **Where:** `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/design/dogfooding-friction-log.md`
  F-9 records the nested validation example and a candidate `cond`-style shape.
- **How found:** `operator` + `dogfooding` — realistic validation code exposed
  the readability cost.
- **Guess:** High for the book surface. Validation and parsing examples are core
  teaching material; nested `?` ladders are technically valid but too hard to
  scan as the default idiom.
- **Kind:** `gap` · **Status:** `held-for-design`
- **Design question:** choose the flatter branching syntax and semantics before
  the book pass. Candidate shape: `cond` with ordered predicate/result pairs and
  `:else`, but the final design must settle naming, required/default else
  behavior, expression vs statement positions, exhaustiveness diagnostics, and
  interaction with existing `?`, no-else `if`, and `match` guidance.
- **Routing:** arc16 must include this as a pre-draft language-surface decision.
  If the chosen syntax is not supported, route the compiler work to arc10 or a
  new 0.6.0 language-surface slice before arc16 closes. Do not close this row by
  teaching nested `?` ladders as the permanent validation idiom.
- **Active route:** arc16 slice04
  `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice04-language-surface-runway/`
  is open to land or explicitly defer this for 0.6.0.

### `D-2608-SOWN` — Lykn-owned generated manifests need a source ownership boundary

- **What:** CC's external-library dogfood project exposed that `lykn new`
  scaffolds a package-level `deno.json` beside `.lykn` source. The operator
  clarified the desired rule: user-owned project resources may include any file
  type, but files generated, configured, or owned by Lykn's build/publish
  pipeline should not be made to look like author-owned source. Generated JSON
  manifests and publish/build metadata need a generated home such as `target/`,
  `dist/`, or another explicitly generated artifact directory.
- **Where:** `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/design/dogfooding-friction-log.md`
  F-10 records the dogfood `deno.json` example and the clarified source-tree
  ownership rule.
- **How found:** `operator` + `dogfooding` — CC's fresh external project used
  the scaffolded package layout and made the source/package boundary visible.
- **Guess:** High for the book and for scaffolding. Existing docs and tool
  behavior still treat source package `deno.json` as package config and export
  metadata, while newer build/dist guidance says generated publish manifests are
  staged outside the source tree. The contradiction must be resolved before the
  book teaches project structure.
- **Kind:** `gap` · **Status:** `held-for-design`
- **Design question:** choose the source-tree ownership model for Lykn-built
  package artifacts before the book pass. The final design must distinguish
  user-owned non-Lykn source files from Lykn-owned generated/configured files,
  decide whether package metadata remains in source `deno.json`, moves to
  `project.json`, lives in a Lykn-native package manifest, or is generated from
  `.lykn` declarations, and specify how `lykn new`, `lykn build`, `lykn dist`,
  macro metadata, exports, and publish staging all interact.
- **Routing:** arc16 must include this as a pre-draft project-structure decision.
  If the chosen model changes current behavior, route implementation to the
  relevant scaffold/build/publish/docs slice before arc16 closes. Do not close
  this row by banning user-authored JSON/assets/resources from source trees.
- **Partial closure:** arc16 slice03 implemented the 0.6.0 floor: user-authored
  non-Lykn files remain allowed in source trees, generated build/test/dist output
  stays under `target/lykn/`, and runtime build/dist does not copy arbitrary
  non-Lykn package source. The broader package-metadata ownership model remains
  `held-for-design` before final book project-structure prose.

### `D-2608-BINW` — fresh projects lack the local `bin/lykn` guides expect

- **What:** arc16 slice02 used `lykn new` to create a scratch utility library.
  The generated project did not include a project-local `bin/lykn`, while the
  current guides, slice prompts, and standing release workflow prefer
  `./bin/lykn` so commands exercise the checked-out compiler rather than
  whatever is on `PATH`. CC had to add a scratch-only symlink before following
  the normal workflow.
- **Where:** `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice02-dogfood-implementation-runway/closing-report.md`
  records the failed `./bin/lykn --version` probe and scratch symlink fix.
- **How found:** `dogfooding` — fresh scaffold run through the current
  SKILL/guides.
- **Guess:** Medium-high for DevX and guide truth. New users will hit the first
  command in the guides and either fail, use a global binary, or drift away from
  release-branch reproducibility.
- **Kind:** `gap` · **Status:** `closed` →
  `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice03-cli-scaffold-package-runway/closing-report.md`
- **Routing:** arc16's next implementation-routing slice must decide whether
  `lykn new` creates a project-local shim or whether the guides/prompts change
  their default command shape. Do not let book examples assume `./bin/lykn`
  unless the scaffold makes that true.
- **Closure:** arc16 slice03 made `lykn new` create project-local `bin/lykn`,
  updated scaffolded commands to `./bin/lykn`, and added fresh-scaffold
  regression coverage. CDC reproduced the scratch workflow in
  `slice03-cli-scaffold-package-runway/cdc-verification.md`.

### `D-2608-TDSL` — scaffolded Lykn tests cannot load the testing macros

- **What:** The scratch project's scaffold-style Lykn tests failed before any
  assertions ran: the macro module `jsr:@lykn/testing` had no
  `lykn.macroEntry` field and no `mod.lykn` fallback. CC switched to JS tests to
  finish the project, so the scaffold's advertised Lykn testing route was not
  usable in the fresh-project path.
- **Where:** `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice02-dogfood-implementation-runway/closing-report.md`
  records the failed test command and the JS-test workaround.
- **How found:** `dogfooding` — using the scaffold's normal test shape in a
  fresh project.
- **Guess:** High for teaching and package readiness. A testing DSL that is
  present in guidance but cannot expand in a new project will push the book
  toward JavaScript tests or manual demos, which hides a 0.6.0 tooling defect.
- **Kind:** `bug` · **Status:** `closed` →
  `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice03-cli-scaffold-package-runway/closing-report.md`
- **Routing:** route through arc16's implementation runway or the package/testing
  owner before book chapter work. Either make the macro package resolvable from
  scaffolded Lykn tests, or change the scaffold/guides so their first-class test
  path is the one that actually runs.
- **Closure:** arc16 slice03 switched scaffolded tests to the bare `testing`
  import, added `lykn.macroEntry` metadata to `packages/testing/deno.json`, and
  uses a gitignored `project.local.json` overlay for source-checkout dogfood.
  CDC reproduced fresh scaffold `./bin/lykn test` and targeted testing-DSL
  gates in `slice03-cli-scaffold-package-runway/cdc-verification.md`.

### `D-2608-BREC` — `lykn build` skips nested package source directories

- **What:** The scratch package originally placed a helper module under a nested
  package source directory. `lykn build` succeeded but did not emit the nested
  helper, so the JS test path failed looking for the built helper module. CC had
  to flatten the helper into the package root to get a working build.
- **Where:** `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice02-dogfood-implementation-runway/closing-report.md`
  records the missing built helper and the flattening workaround.
- **How found:** `dogfooding` — realistic package organization in a fresh
  utility library.
- **Guess:** High for package structure. Nested modules are a normal library
  shape; silently skipping them creates a green build with missing runtime
  files, exactly the kind of output-quality defect arc16 should catch before the
  book teaches package layout.
- **Kind:** `bug` · **Status:** `closed` →
  `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice03-cli-scaffold-package-runway/closing-report.md`
- **Routing:** arc16's implementation-routing slice must either make `lykn build`
  recurse into package source directories or document and enforce a flat-package
  rule with an explicit diagnostic. Do not teach nested helper modules as
  supported until the build owns them.
- **Closure:** arc16 slice03 made build/dist traversal recursive for `.lykn`,
  `.lyk`, and handwritten `.js` package source while preserving relative paths.
  CDC reproduced nested helper emission and the Rust regression in
  `slice03-cli-scaffold-package-runway/cdc-verification.md`.

### `D-2608-RIMP` — source-file `lykn run` resolves relative imports from temp output

- **What:** Running the scratch project's source entrypoint with `./bin/lykn run`
  compiled it to a temporary file, then resolved `./mod.js` relative to the temp
  directory rather than the source file/package directory. The built-JS
  entrypoint ran successfully, so this is a source-run import-resolution
  problem, not an application failure.
- **Where:** `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice02-dogfood-implementation-runway/closing-report.md`
  records the failed source run and successful built-JS demo.
- **How found:** `dogfooding` — running a fresh package demo through the current
  CLI workflow.
- **Guess:** High for examples and debugging. `lykn run packages/.../main.lykn`
  is the natural command to teach during development; if it only works for
  import-free files, the book needs either an implementation fix or a deliberately
  narrower command story.
- **Kind:** `bug` · **Status:** `closed` →
  `project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice03-cli-scaffold-package-runway/closing-report.md`
- **Routing:** arc16's implementation-routing slice should choose between fixing
  source-run relative import resolution and steering all package demos through
  `lykn build` plus built entrypoints. Do not let book examples imply the source
  command works for package modules until this is settled.
- **Closure:** arc16 slice03 routes workspace source-file `lykn run` through the
  generated package build output so relative imports resolve beside nested
  helpers. CDC reproduced source and built entrypoint runs in
  `slice03-cli-scaffold-package-runway/cdc-verification.md`.

---

## Language & docs

### `D-2612-ESTZ` — esbuild changes the top-level forward-alias TDZ error

- **What:** The Lykn forward-alias witness prints `tdz ReferenceError 0`
  as native ESM. esbuild 0.27.4 prints `tdz TypeError 0` for the same
  source. The qualifier fails before the argument effect in every run.
  The ordinary and opt-in minified bundles are byte-identical. The
  function-local TDZ control retained the original error in all routes.
- **Where:** [Pinned native bundle-removal receipt](../project03-language-evolution/arc04-qualified-adts/slice13-trusted-initialization-purity/artifacts/native-bundle-removal-gate.md#runtime-checks)
  and the [exact TDZ fixture](../project03-language-evolution/arc04-qualified-adts/slice13-trusted-initialization-purity/artifacts/bundle-removal-fixtures/runtime/packages/gate/tdz.lykn).
  The pinned compiler is `720c9027`. Readable bundle output changes
  the generated top-level `const Later` into `var Later`; the
  [esbuild FAQ](https://esbuild.github.io/faq/#top-level-var) documents
  this bundling behavior and its implications for TDZ side effects.
- **How found:** `probe` — ordinary and stable builds, readable and
  minified outputs, and independent Deno runs.
- **Guess:** High for applications that depend on early-read error class
  or ordering. Scope of other top-level early reads is unmeasured.
- **Kind:** `gap` · **Status:** `open`.
- **Re-entry:** Decide the supported bundling contract separately before
  promotion or teaching that route. Preserve the native ESM requirement,
  the pinned esbuild counterexample, and the function-local control.

### `D-2612-FRJS` — byte-equal authored JS can remain falsely stale after build

- **What/where:** At source156e3822, CLI dist.rs `copy_js_to_build` copies only
  differing bytes. main.rs `check_cross_compiler_freshness` still compares source
  and built mtimes. Rebase-restamped identical authored JS can stay newer than
  cached output after normal `lykn build`, so normal test replay refuses it.
- **How found:** `dogfooding`, Project08 Arc06 final integration validation04.
  One unchanged full make gate returned2 (Rust101), generated hygiene17/18;
  `actual_lyk_policy_and_test_preflight_use_exact_source_root_names` failed with
  stale-build diagnostic. New dist live-output tests4/4 passed separately.
- **Causal evidence:** macro-imports-deno.js source mtime1797220658 versus built
  1797211266, native cmp0. Root inspected exact copy/guard/test interaction;
  no plugin semantic or book setup defect is inferred.
- **Guess:** High for normal validation/developer usability; **Kind:** `bug`.
- **Status:** `resolved` — 2026-12-14, [sole final exact-product PASS](../project08-cli-plugins/arc06-uat/artifacts/initial-batch-composition-review.md#final-exact-product-platform-disposition--pass)
  accepts the transported C5 repair at7d. Real equal-byte/source-newer warm-build
  regression plus opposite takeover control, Mac successful full output,
  independent39 and actual Ubuntu49233551524 pass. Initial one-test RED is
  tool-receipt attestation only; missing final Mac scalar exits stay qualified.
  [Preserved repair05](../project08-cli-plugins/arc06-uat/artifacts/final-integration-cc-prompt-iteration05.md)
  retains exact two-path scope and earlier failure; no new project/slice.
- **Approved repair:** copy if bytes differ OR source newer; retain upstream
  current-source staging, old-source/different-byte takeover and unchanged
  freshness guard. No touch/cache-purge/stamp architecture. Actual regression,
  current full-platform proof and independent affected review now discharge
  the earlier route's closure conditions; separate D-2612-DWRT remains open.

### `D-2607-N8RP` — surface `try` cannot produce a value; SKILL teaches kernel-only

- **What:** DD-57's W-2 (position-aware `try`, D-2.γ, approved 2026-05-14) never
  shipped. `"try"` is still in `STATEMENT_FORM_HEADS`
  (`crates/lykn-lang/src/emitter/forms.rs:2583`); `is_valueless_last_expr`
  (`:445-455`) special-cases only `if` and the control transfers.
  `assets/ai/SKILL.md` still teaches try as kernel-statement-only.
- **How found:** `dogfooding` + `audit` · **Guess:** High — error handling has no
  expression-position spelling, so it can't live in pipelines.
- **Kind:** `blocker` · **Status:** `routed` → operator decided 2026-07-24 to
  **ship W-2 in 0.6.0**; new gating arc + DD-57 W-4a/b/c doc updates.

### `D-2607-8QVL` — DD-18's `->>` example documents the wrong expansion, and it is `final`

- **What:** `project01-mvp/arc03-surface-language/artifacts/design/06-final/0023-dd-18-threading-macros-and-conditional-binding.md`,
  §`->>` thread-last, states that `(->> items (filter even?) (map double) (take 5))`
  compiles to `take(map(filter(items, even?), double), 5)`. That is the
  **thread-first** nesting. Both compilers produce
  `take(5, map(double, filter(isEven, items)))`. The DD's stated *kernel
  expansion*, `(take (map (filter items even?) double) 5)`, is wrong the same way.
  **The code is correct; the DD is wrong.**
- **Where:** `docs/design/06-final/0023-dd-18-…md`, §`->>` thread-last — the
  Syntax JS block and the kernel-expansion block.
- **How found:** `audit`, confirmed by **executing both compilers**
  (`project03-language-evolution/slice03-threading-macros/data/parity-transcript.txt`, case 1).
- **Guess:** High. `final`-state DD, normative description of the macro, and it
  teaches the reader that `->>` does what `->` does — the exact confusion
  `D-2607-V8DM` records spreading informally.
- **Kind:** `trap` · **Status:** `open`
- **Note:** `D-2607-3VXM`'s shape one level up. There, tests asserted a shape
  nobody executed; here the *specification* did.

### `D-2607-3KTP` — `as->` does not exist and fails silently

- **What:** `(as-> x $ (f $ 1) (g 2 $))` compiles clean, no diagnostic, to
  `asTo(x, $, f($, 1), g(2, $));` — a call to an undefined `asTo` plus an
  undefined `$`. `ReferenceError` at runtime. Identical in both compilers.
  `asTo` comes from the `->` → `To` rule at `compiler.js:405`
  (`MULTI_CHAR_ESCAPES`) rewriting an unrecognised head.
- **Where:** `packages/lang/classifier.js` — registered threading heads are
  `->`, `->>`, `some->`, `some->>`; no `as->`. Same set on the Rust side.
- **How found:** `audit` — probing the threading surface during
  `03-threading-macros`.
- **Guess:** Medium-high. Strictly an instance of `D-2607-P4WQ`'s class, but a
  **high-traffic** one: `as->` is the third threading macro a Clojure user
  reaches for, and the guides teach the other four.
- **Kind:** `gap` · **Status:** `routed` → `project03-language-evolution/BACKLOG.md` §A7
- **Why it matters beyond the missing macro:** the survey found `as->` is the
  *general* form — one macro covers datum-last, datum-**middle**, and
  operator-receiver, including the datum-in-the-middle shape that has **no**
  spelling in lykn today (`Reflect.set(target, key, V)` threading `V`; the six
  `SubtleCrypto` datum-middle signatures). A dedicated `->>` serves two ES2025
  built-ins; `as->` serves all the residue.

### `D-2607-W4RC` — `->` and `->>` are byte-identical across 85% of the ES surface

- **What:** DD-18.1's keyword-step rule fires *before* the position check in
  **both** compilers, so a `(:method args)` step threads the receiver regardless
  of macro. With unary functions (first and last coincide), **417 of 489 ES2025
  built-ins cannot distinguish the two macros.**
- **How found:** `audit` + execution — `03-threading-macros` R-2, R-6, R-11.
- **Guess:** Medium as a defect (it is correct behaviour), **high as a docs
  finding.** A reader arriving from Clojure assumes the choice is meaningful
  everywhere; it is meaningful in 48 of 489 core cases and 71 of 214 host cases.
- **Kind:** `gap` · **Status:** `open` → arc07 (guides) / book
- **Suggested:** say it outright in the threading guide — *"for method steps the
  two macros are the same; the choice only matters for free and namespaced
  functions"* — and give the rule for picking.

### `D-2607-5MJC` — record types and multi-field constructor layout undocumented

- **What:** Every `type` example is a sum type. Declaring a plain record is never
  shown, and **the field layout of a multi-field constructor is never shown** —
  the SKILL documents `(Some v)` → `{tag, value}` and stops.
- **How found:** `dogfooding` — could not determine whether `s:blocks` reads a
  constructor field. **Guess:** High for anyone modelling data.
- **Kind:** `gap` · **Status:** `open` → arc07 + book
- **Suggested:** one worked record example *including the compiled JS*. Records
  before sum types is also the friendlier teaching order for the book.

### `D-2607-T2FB` — no examples of JS method names needing lisp-case conversion

- **What:** Every method-call example in the guides is single-word, so
  `str.startsWith` → `(:starts-with)` has to be trusted rather than seen.
- **How found:** `dogfooding` · **Guess:** Low-medium · **Kind:** `gap` ·
  **Status:** `open` → arc07

### `D-2607-4WGT` — a swallowed validation error hides the local compiler's message

- **What:** `compile_lykn_test_files` swallows the Rust validation error, so the
  local binary's (now good) macro-resolution diagnostic never reaches the
  operator on the `lykn test` path — even when the local compiler produces it.
- **How found:** `cc-implementation` — CC found it while fixing `D-2607-7RQD` and
  routed it rather than expanding scope into `cmd_test` control-flow.
- **Guess:** Medium. Close cousin of the green-means-nothing family: a real error
  exists and is discarded before anyone sees it.
- **Kind:** `gap` · **Status:** `open` — routed as a follow-up to
  `01-macro-entry-diagnostics`

### `D-2607-9PLC` — `lykn add`'s resolve failure leaks deno's crash into a user-facing error

- **What:** A 404 on `lykn add` prints the lykn wrapper *and* the raw deno crash:

  ```
  error: could not resolve @std/does-not-exist-xyz: error: Uncaught (in promise) Error: registry returned 404 ...
      at file:///private/tmp/.../$deno$eval.js:1:93
  ```

  `Uncaught (in promise)` and a `$deno$eval.js:1:93` frame — a generated script the
  user cannot act on — are concatenated into what should be a clean CLI error.
- **Where:** the `lykn add` resolve path (deno-eval driver), `crates/lykn-cli/src/add.rs`
  + `main.rs`.
- **How found:** `downstream-friction` — operator running arc06 runsheet Part A6.
- **Guess:** Medium. **Same root as `01-macro-entry-diagnostics` M-5, different
  call site** — that fix caught the compile-driver; this path still leaks. Compare
  the bar set two rows over in the same runsheet: *"run 'lykn build' in <path>
  first"*.
- **Kind:** `gap` · **Status:** `open`
- **Note:** the ledger row **passed** — the runsheet expected "registry returned
  404, rc=1" and that is what happened, with `project.json` correctly unchanged.
  The *behaviour* is right; the *diagnostic* is below the bar. Worth a sweep for
  other deno-eval call sites rather than a third one-off fix.

### `D-2607-Q3TV` — `lykn link` behaves differently for a package name than a specifier

- **What:** `lykn link <package-name>` writes **two** overlay entries — the exact
  key → the entry *file*, the slash key → the *directory*:

  ```
  localdep  = /tmp/.../target/lykn/build/localdep/mod.js
  localdep/ = /tmp/.../target/lykn/build/localdep/
  ```

  `lykn link <jsr:/npm: specifier>` writes **one**, directory-valued
  (`cmd_link_specifier`: `let entries = [(specifier.to_string(), val)]` with a
  trailing slash forced). That single-entry shape is exactly why a *runtime*
  import of a linked specifier doesn't resolve.
- **How found:** `downstream-friction` — visible in the operator's Part B output.
- **Guess:** Low-medium as a defect; **high as an estimate correction.** The routed
  0.7.0 "full runtime override" item is **not new design** — it is bringing the
  specifier path to parity with the package-name path, which already does the
  right thing. Re-estimate accordingly.
- **Kind:** `gap` · **Status:** `routed` → 0.7.x BACKLOG (row 3, sharpened
  2026-07-24). Related: `D-2607-Z5KN`'s theme, one scale down — *two sibling code
  paths in one command drifted, and nothing compared them.*

---

## Guides (arc07)

### `D-2608-W2HF` — no-else `if` in expression position emits invalid JS at rc=0

- **What:** `docs/guides/00-lykn-surface-forms.md:797-802` says a no-else `if`
  in expression position is a compile error. Today `lykn check` and
  `lykn compile` return success for `(bind label (if (> 1 0) "items"))`, while
  compile emits invalid JavaScript: `const label = throw new TypeError(...)`.
  `lykn run` fails only later when Deno parses the generated JS.
- **How found:** arc07 slice02 current-drift recon; CDC reproduced during
  `project02-language-toolchain-alignment/arc07-docs/slice02-current-drift-recon/cdc-verification.md`.
- **Guess:** High. This is the same "rc=0 but generated JS is invalid" class the
  release has been killing before broader documentation/book work builds on the
  final surface semantics.
- **Kind:** `bug` · **Status:** `routed` →
  `project02-language-toolchain-alignment/arc10-compiler-completion/slice04-no-else-if-expression-error/slice-plan.md`
  before arc07/arc16 teach the no-else expression case as settled.

### `D-2607-6BQX` — `lykn publish`'s dirty-check gate is shipped and undocumented
Originally found: `main.rs` enforced the dirty-tree gate and exposed
`--allow-dirty`, but the guides did not document either surface. `audit` ·
Medium · `gap` · `closed` → arc07

**Closed 2026-08-08 in arc07 slice03.** Guide 15 now documents the dirty-tree
gate, `--allow-dirty`, and `--no-build`; guide 12-04 points readers at that
workflow. Verification: `./bin/lykn publish --help` exposes `--allow-dirty` and
the `target/lykn/dist/` `--no-build` assumption; docs gates passed at slice
close.

### `D-2607-J3HV` — `.d.ts` generation is shipped and near-invisible
`emitter/dts.rs` ships; the guides mention `.d.ts` once, generically, at
`05-type-discipline.md:529`. `audit` · High (flagship capability, undiscoverable)
· `gap` · `open` → arc07

### `D-2607-V5DK` — the guides teach a deprecated command and contradict themselves
Originally found: `16-testing.md` used `target/lykn/*` as present tense while
guide 15 and guide 10 still taught `lykn build --dist` / repo-root `dist/`;
the CLI also printed "Did `lykn build --dist` complete successfully?" in a
user-facing publish error. `audit` · Medium · `trap` · `closed` → arc07

**Closed 2026-08-08 in arc07 slice03.** SKILL, guides 10/12-04/15, and the
publish error string now use `lykn dist` and `target/lykn/{build,dist}` as the
current workflow, with `lykn build --dist` retained only as a deprecated alias
where useful.

### `D-2607-Y9GS` — the `compileBoth` guide row is superseded, not outstanding
`main.rs:52-62` documents the flags as harness-only, *explicitly not for
authoring*; doing the row would manufacture new drift. Must be closed as
**superseded**, not silently dropped. `audit` · Low · `polish` · `open` → arc07

### `D-2607-2FHM` — legacy repo-root `dist/` is stale debris that corroborates a stale doc
Originally found: legacy root `dist/{lang,testing,browser}` debris could
corroborate stale docs even though publish reads `target/lykn/dist/`.
`audit` · Low · `trap` · `no-op` → arc07, same root as `D-2607-V5DK`
*(Correction: this was first logged as an arc09 publish precondition. That framing
was wrong — see the bootstrap's "a consequence is a claim about a path you have
not walked.")*

**Closed 2026-08-08 as no-op in arc07 slice03.** `git ls-files dist` returned
empty output and `test ! -e dist` passed in the slice worktree, so there was no
tracked or filesystem root `dist/` debris to delete. The stale guide corroborator
was removed by the guide refresh.

---

## Book (arc16)

Book *findings* live here — they are facts about the language and its docs.
Chapter rewrites live in the book repo.

### `D-2612-BDOC` — current book-root doctests require a missing project manifest

- **What/where:** From the intentionally nonproject book root, the documented
  `lykn test --docs src --fence lisp` gate extracts178 files/429 blocks/19 skipped,
  then exits1 while Deno tries to read missing `book/project.json`. Cause beyond
  that observed symptom is unestablished; this is not an inherited/regression claim.
- **How found:** `dogfooding`, Project08 Arc06 S04 author baseline2026-12-13.
- **Guess:** High for current book acceptance; **Kind:** `gap`.
- **Status:** `CLOSED` — validation setup corrected, no demonstrated product
  defect. Original hold and copied-binary failure remain historical evidence.
- **Evidence/re-entry:** Book inputee850eab, source36279014/copied binaryfe89dc11…57ea8e;
  existing raw `/private/tmp/arc06-s04-lisp-fence-baseline.raw`.
  [S04 ledger](../project08-cli-plugins/arc06-uat/slice04-consumer-onboarding-book/ledger.md)
  originally held07/09 while corrected chapterc29c39c0 passed content/reader
  review. Operator then authorized diagnosis and corrected execution of the
  documented gate from actual book cwd. No fake manifest, old binary,
  source-cwd substitution or accepted-as-repaired disposition. Historical
  `D-2607-R4NW`/Arc16 acceptance remains unchanged.
- **2026-12-13 diagnosis:** Same actual book cwd, owned cache namespace and
  four existing fences: copiedfe89 exits1; byte-identical checkout-residentfe89
  passes4/0. `doctest.rs:258–291,403–406` deliberately finds the invoked binary's
  checkout for nonproject docs. This was our pinned-copy validation setup error,
  not a demonstrated Lykn defect. Root approved corrected S04 docs gates with
  frozen repo-local executable; status stays held until independent acceptance.
- **Closure2026-12-13:** [Sole final S04 PASS](../project08-cli-plugins/arc06-uat/slice04-consumer-onboarding-book/cdc-verification.md#final-s04-independent-acceptance--pass)
  accepts author affected3/0, whole431/0/19skips and own affected3/0 using identical
  checkout-residentfe89, actual book cwd and frozen source/outputs with unchanged
  hashes. Our explicit prompt's copied location was wrong; no product/book
  manifest repair, new slice or gate weakening. S04 closes9/9.

### `D-2612-DWRT` — doctest output write failures can report success with no tests

- **What/where:** `crates/lykn-cli/src/doctest.rs:711–726` prints each generated
  file write error and continues, then exits0 if no generated files remain.
  An actual protected-codehome run reported `Operation not permitted` writing
  its test file followed by `No testable lykn blocks found.` and process exit0.
- **How found:** `dogfooding`, S04 corrected validation transport attempt2026-12-13.
- **Guess:** Medium-high reporting/false-green risk; **Kind:** `bug`; **Status:**
  `open`. No investigation or implementation is authorized in this checkpoint.
- **Evidence:** `/private/tmp/arc06-s04-c01-affected-docs.raw` and
  `/private/tmp/arc06-s04-c01-affected-docs.exit`. That attempt executed zero
  fences and is excluded from acceptance.
  Root directs proper-permission execution with expected nonzero counts; this
  separate reporting defect does not block a genuinely executed valid gate or
  alter the pinned-copy setup diagnosis in `D-2612-BDOC`.

### `D-2607-R4NW` — `lykn test --docs` could not see any of the book — **CLOSED (route implemented)**
`extract_blocks` formerly matched only ` ```lykn ` and
` ```lykn,<annotation> `. The book authors in ` ```lisp `. Census: **444
`lisp`, 170 `javascript`, 3 `lykn`** — and the only three default-visible
blocks are in `part6/chapter29/6-markdown-testing.md`, the chapter that
*teaches the doctest feature*. `audit` · High (hard prerequisite for any book
compile pass) · `blocker` · **Status:** `closed`
*Disposition: arc16 slice06 implemented the opt-in, repeatable route
`lykn test --docs PATH --fence TAG`. With no `--fence`, Markdown doctests still
extract only `lykn` fences. From the book repo, the current gate is
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/bin/lykn test --docs src --fence lisp`.
The first slice06 run generated 176 doctest files from 444 `lisp` blocks and
reached Deno execution (`417 passed / 27 failed`); the mixed run with
`--fence lisp --fence lykn` generated 177 files from 447 blocks (`420 passed /
27 failed`). Remaining book example failures re-enter through arc16 slice07
`current-book-drift-refresh` or new Discovery rows if triage proves an
implementation/tooling defect.*

### `D-2607-C7LZ` — Chapter 9.1 states something now simply false
*"Lykn's `if` is a kernel form that maps directly to JavaScript's `if`
statement."* Post-DD-50, surface `if` is position-aware.
`src/part2/chapter9/1-conditionals.md:3`. Flagged by DD-57 §1.4.3 on 2026-05-14;
unchanged since. `audit` · High (foundational chapter, known 14 months) · `trap`
· `open`

### `D-2607-F6PA` — six book sites use `try` as an expression and will not compile
`part3/chapter17/4-error-handling.md:11,47`; `part5/chapter25/2-json.md:26`;
`part6/chapter27/5-fetch.md:35`; `part8/chapter37/5-routes.md:29`;
`part8/chapter38/3-api.md:11,24`. The book teaches the idiomatic error pattern
using a form that does not compile. `audit` · High · **Status:** `routed` →
resolved when W-2 ships (`D-2607-N8RP`).

### `D-2607-M2XE` — Chapter 9.5 contradicts five later chapters
*"`throw`, `try`, `catch`, `finally` are kernel forms with no surface
transformation"* — currently accurate, contradicted by every chapter in
`D-2607-F6PA`. `src/part2/chapter9/5-exceptions.md:3`. `audit` · Medium-high ·
`trap` · **Status:** `routed` → DD-57 W-4a, after W-2.


### `D-2609-FNRT` — JS compiler rejects `func` returning `fn` that the Rust CLI accepts
The current book fence gate exposes three closure examples where a `func` with
`:returns :function` ends with an `fn` expression. The generated doctest path
uses the JS compiler and fails with `body ends with fn (a statement-only form
which cannot produce a value)`. A focused Rust CLI probe on the same shape using
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/bin/lykn check` and `lykn
compile` succeeds and emits a return-checked closure. Current guides also teach
`fn` as a value-producing anonymous function. `probe` . High . `bug` .
**Status:** `closed` ->
`project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice08-js-fn-return-parity/closing-report.md`.
Source fix: release/0.6.x commit `8c66469`; JS now accepts direct `fn`/`lambda`
returns under `:returns :function`, with cross-compiler regression coverage.


### `D-2609-FOVL` — JS API doctest path does not compile-reject overlapping `func` clauses — **CLOSED (fixed)**
The slice10 book pass rechecked `src/part2/chapter8/4-overlap.md` after marking
intentional overlap examples as `lisp,compile-fail`. The doctest-generated JS
API path did not throw at compile time; under the release config,
`packages/lang/mod.js` emitted two compatible clause checks followed by a
fall-through `TypeError`. The CLI compile path using
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/bin/lykn compile` rejected the
same examples with `clauses 0 and 1 overlap (same arity 1, compatible types)`.
arc16 slice11 fixed the JS API path in source commit `2a0cabf`, restored the
book overlap examples as `lisp,compile-fail` in book commit `43cfebc`, and
recorded the close evidence in
`project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice11-js-overlap-compile-parity/closing-report.md`.
`probe` . High . `bug` . **Status:** `closed`.

---

### `D-2612-BSMI` — browser development run/load cannot execute static package imports

During the consl documentation rollout, exact composed language source dcfed09d
(unchanged by946f61ab) shows packages/browser/compiler.js:24–26 executing
compiled code with indirect eval; scripts.js uses that route for text/lykn tags.
Book Chapters27/34 teach the shim alongside browser snippets now acquiring an
explicit @lykn/consl import. Root's actual built browser/compiler.js run in Deno
logged the old inline-native specimen, then genuinely rejected static import with
`SyntaxError: Cannot use import statement outside a module`. No fake DOM, logger
or compiler was supplied. The actual in-app precompiled ESM consl consumer passes.

`cdc-review` + `probe` · **Guess:** medium onboarding/integration gap · `gap` ·
**Status:** `open`. Runtime module execution remains unimplemented, not repaired
or accepted by a prose workaround. Future browser-module design owner is not yet
assigned; no new arc is dispatched. Current documentation must distinguish the
valid no-import development shim from supported compiled ESM + real import-map
package execution. The concrete current documentation obligation lives in
[Project09 Arc08 Slice05 iteration03](../project09-htmx-port/arc08-consl/slice05-docs-and-examples/cc-prompt-iteration03.md).
Its real probe source/output are preserved in that slice's artifacts/root-preflight/
native-before/. This scoped documentation repair does not close the runtime gap.

## Closed

Kept for trending. `cdc-review` is a "how found" category and must stay
countable against the others.

### `D-2607-D3NL` — the committed corpus cites an ignored tree 353 times, and 40% of it is already gone — **CLOSED (accepted, not repaired)**

> **WHY `workbench/` LOOKS LIKE A LOSS AND MOSTLY ISN'T — operator, 2026-07-25.**
> Read this before the disposition; it is the premise the original row was
> written without. **`workbench/` was designed from the start to hold ephemeral,
> non-code content.** As the project-management methodology matured, work began
> there on the assumption that these artifacts would not live in the codebase
> permanently and that **git history was itself the sufficient record of
> change** — the artifacts captured the *how*. What changed is that the *why*
> turned out to be of interest to others, so the project started tracking it,
> and **the important material did make it into the repo** via `project01-mvp/artifacts/design-index.md/`
> and `docs/dev/` through the `odm` tool. A pruned subset resting there is the
> intended end state, not a shortfall.
>
> **This row was therefore written with an unchecked premise** — that the
> material was *meant* to be permanent — and its severity framing ("the evidence
> base is unrecoverable") inflated accordingly. The counts were right; the
> significance was not. Corrected here rather than quietly softened.
>
> **DISPOSITION — operator, 2026-07-25: option (a), accept and mark.** The 57
> dead paths and the documents citing them are *purely historical*; the evidence
> is not being salvaged and the citations are not being repointed. This is a
> CAP-style accept-with-rationale closure, **not a repair** — the underlying
> condition persists by design, and the title above is left intact so nobody
> reads this row as fixed.
>
> **What that costs, stated plainly:** pre-0.6.0 closing reports whose evidence
> links are dead can be *trusted* but not *re-verified*. They are `asserted`-tier
> permanently. 0.6.0's own tree is unaffected — it is tracked and healthy.
>
> **The one live consequence, routed to a home that exists:** the L-7 gate must
> not fail on this accepted class. Design handed to CC at
> `docs/design-v0.6.0/02-artifact-homes/{ledger.md,cc-prompt.md}` — a **frozen
> census allowlist**, generated once from today's 143 paths × 106 files and
> never appended to. That is what makes the exemption self-closing: a *new*
> `workbench/` citation is absent from the snapshot and therefore fails, which
> is exactly what `AGENTS.md`'s "nothing durable, nothing cited" rule requires.
> Same prefix, opposite verdicts, decided by age rather than by judgement.
>
> **AMENDED same day — the freeze covers `workbench/` only.** The operator
> narrowed it once CC's census showed the corpus is **631 pairs, 306
> `workbench/` : 325 other**: *any citation whose target migrated to a tracked
> location should be **updated**, unless updating it would damage the accuracy
> of the historical record.* So `crates/design/…` → `docs/design/…` and the
> migrated `test/` paths get **repointed**, not frozen; `assets/ai/*` (gitignored
> symlink) and the `workbench/` half stay frozen because they can never resolve.
> The carve-out: repoint a *reference to* an artifact; never rewrite a sentence
> that *narrates the move itself*. Full classification in
> `project02-language-toolchain-alignment/arc16.1-artifact-homes/slice01-artifact-homes/ledger.md`, amendment (4).
>
> **And four cited files are not lost at all** — they are cited at a
> destination inside the tracked planning tree while still sitting in
> `workbench/`: the arc01 build-dir kickoff thread and three arc03 compiler-
> coherence documents. A committed document already decided where each belongs
> and nobody executed the move. Those are migrations to finally perform, not
> citations to freeze. See amendment (4).

- **What:** A sweep of 507 tracked documents found **106 of them citing 143
  distinct `workbench/…` paths across 353 citation sites**. `workbench/` is
  gitignored (`.gitignore:10`), so none of those targets is in git. **57 of the
  143 no longer exist on the operator's disk at all** — closing reports, CDC
  reviews, DD drafts, and verification transcripts (`workbench/verify/m11-m13/
  baseline.txt`, `workbench/M2-guide-drift-inventory.md` ×10 sites,
  `workbench/phase-2-plan.md` ×9). The evidence base those documents rest on is
  unrecoverable from this machine.
- **Where:** repo-wide. Sweep script to be landed as the `02-artifact-homes`
  L-7 gate; census reproducible from it.
- **How found:** `audit` — a verification pass on the register's own relocation,
  which was scoped as a five-document problem and turned out to be a
  106-document one.
- **Guess:** High. Not for the current work — 0.6.0's own planning tree is
  tracked and healthy — but for **provenance**: a closing report whose evidence
  link is dead cannot be re-verified, only trusted. That is precisely the
  `asserted` tier the ledger discipline exists to escape.
- **Kind:** `systemic` · **Status:** `open` · **Parent:** `D-2607-Z5KN`
- **Sub-finding:** several cites are **literal unfilled placeholders** committed
  as-is — `workbench/YYYY-MM-DD-DD-50.7-closing-report.md`,
  `workbench/2026-05-XX-DD-53-closing-report.md`,
  `workbench/2026-MM-DD-M11-M13-closing-report.md`. Those never pointed at
  anything; the template was committed with the slot unfilled.
- **Confidence note:** the `workbench/`-prefixed count is reliable (the prefix is
  unambiguous). A *general* dangling-path sweep over the same corpus returned
  ~436 distinct unresolved paths, but that number is **not** trustworthy — most
  are shorthand fragments (`ast/sexpr.rs` for
  `crates/lykn-lang/src/ast/sexpr.rs`), pre-restructure historical paths
  (`src/surface.js`), or deliberately out-of-repo (`assets/ai/…`, a gitignored
  symlink). **Designing the extractor to tell those four classes apart is the
  hard half of the `02-artifact-homes` L-7 row**, not the checking.
- **Disposition owed:** this is a large, mostly-historical corpus. The realistic
  options are (a) accept-and-mark historical documents as citing dead evidence,
  (b) salvage the 86 paths still on disk into a tracked `docs/archive/`, or
  (c) both, scoped by document age. **Operator call — do not decide by
  implementation.**


### `D-2607-H4TC` — `lykn link` could silently apply nothing — **CLOSED**
The overlay-insertion loop sat inside `if let Some(imports) = …`, so with no
`imports` key in `project.json` no override was written — yet the effective
config was still written, `workspace` still stripped, and `lykn link` printed
`✓ linked`. `config.rs:301-310` (introduced `58e22e8`). `cdc-review` · High ·
`blocker` · **closed** by slice07 iteration 1 (`72a1cfd`) — hoisted, plus four
table tests and a malformed-`imports` warn-and-fall-back. **Parent:** `D-2607-Z5KN`

### `D-2607-B8SY` — a test named for a guard asserted the opposite case — **CLOSED**
`test_resolve_specifier_scheme_target_override_is_not_taken` inserted a
*non*-scheme target and asserted Tier 0 fires — a duplicate of the positive case.
The advertised "never reroute registry→registry" guard had no coverage.
`cdc-review` · Medium · `gap` · **closed** by slice07 iteration 1 — renamed, plus
a direct network-free `test_is_scheme_specifier`. **Parent:** `D-2607-Z5KN`

### `D-2607-7RQD` — a confidently wrong hint for a missing macro directory — **CLOSED**
Neither compiler checked whether `pkg_dir` existed before walking the candidate
chain, so a *missing directory* produced "no macro entry found" plus *"add
`lykn.macroEntry` to the package's `deno.json`"* — instructing the user to edit a
file inside a directory that isn't there. **Well-formed but wrong is worse than
terse.** Found by the operator running arc06's runsheet Part C-bis.
`downstream-friction` · High · `trap` · **closed** by `01-macro-entry-diagnostics`
(`41cf05a`) — distinct message, overlay provenance, and a drift-detecting parity
test. **Parent:** `D-2607-Z5KN` · **Spawned:** `D-2607-4WGT`
*Residual: the end-to-end demo is deferred until 0.6.0 publishes (mycelium's
`lykn test` pins published `@lykn/lang@0.5.2`, whose JS compiler predates the fix).*

---

## Trending (recompute at each triage pass)

| How found | Entries | Of which `trap`/`blocker` | Systemic |
|---|---|---|---|
| `dogfooding` | 6 | 2 | 2 |
| `audit` | 14 | 7 | 2 |
| `cdc-review` | 3 | 1 | 1 |
| `cc-implementation` | 1 | 0 | 0 |
| **`downstream-friction`** | **3** | **1** | **0** |
| **`operator`** | **1** | **0** | **1** |
| **Total** | **28** | **11** | **6** |

*Recomputed 2026-07-25 (+6 from `03-threading-macros`). **`operator` is a new
category**: `D-2607-V8DM` was found by the operator noticing that three accounts
of one feature disagreed — not by audit, dogfooding, review, implementation, or
downstream friction. That is a distinct discovery surface, and it went 1-for-1
on a systemic finding. Same reasoning that made `downstream-friction` worth
separating.*

**Early read (one session — do not over-fit).** `dogfooding` has the highest
severity-per-entry: six entries from writing *one module of one program*, two of
them traps, and **both** of the non-process systemic findings. `audit` produced
more entries but skews toward coverage gaps rather than things actively wrong.
**`downstream-friction` is 3-for-3.** Every time the operator has actually *run*
the toolchain against a real project, it produced a finding: the misleading macro
hint (`D-2607-7RQD`, a trap), the `lykn add` crash leak (`D-2607-9PLC`), and the
link/link-specifier behavioural drift (`D-2607-Q3TV`, which also corrected a
0.7.0 estimate). Three for three on one runsheet.

**This is the strongest signal in the register.** arc06 also produced two
unplanned *slices* (06 and 07) from the same runsheet pass. That is five distinct
pieces of work discovered by one operator sitting down and running the thing —
which is why the arc's closing report records host reconcile as a **discovery
surface, not a formality**, and why future arcs should budget for it rather than
treating it as a checkbox at the end.

If that holds across the next fifty, the conclusion is uncomfortable and useful:
**writing and running real programs in lykn finds more than reading lykn does.**
That would argue the book pass should be structured as *building things while
writing about them*, and that runsheets are a discovery surface rather than a
formality — which arc06 already demonstrated twice, since both slice06 and
slice07 originated in one.

## Project07 baseline findings — 2026-09-12

### `D-2609-PERM` — run injects all Deno permissions despite the repository gate — CLOSED (repaired on release/0.6.x)

- **What:** At release/0.6.x commit `8c66469ba8f290a4bba993157b68a9e0d7716f0d`,
  `crates/lykn-cli/src/main.rs:499,505` builds `deno run --config ... -A ...`
  for both Lykn and JS files. `run --help` on the available 0.6.0-dev binary
  exposes no permission-forwarding option. AGENTS.md forbids injected grants.
- **How found:** `audit` (read-only source inspection, not binary reproduction).
- **Guess:** High — least-privilege and denied-permission trials cannot use the
  source launch route honestly.
- **Kind:** `bug` · **Status:** `CLOSED` — repaired; CDC reproduced 2026-09-12.
- **Owner:** [Project07 Arc03/Slice01 run-permission correction](../project07-core-library-research/arc03-findings-and-integration/slice01-run-permissions/slice-plan.md).
  Arc01/Slice02 previously waited for this correction; CDC closure below
  lifts that dependency. Arc01/Slice04 must still reconcile effective
  permissions. The test runner's separate implicit grants remain Arc03 follow-up.
- **2026-09-12 CC correction:** Source `release/0.6.x` commit
  `d0bb981dae2a4abf6c984406c4b2081a45cc92f8` removes implicit run grants,
  adds explicit scoped options and script-argument separation, and passes
  argv/real Deno denial controls plus canonical validation. See the
  [CC handoff](../project07-core-library-research/arc03-findings-and-integration/slice01-run-permissions/closing-report.md)
  and [RP-B01 build receipt](../project07-core-library-research/arc03-findings-and-integration/slice01-run-permissions/artifacts/build-receipt.md).
  At CC handoff status remained routed pending independent CDC reproduction;
  JSON execution was still gated. Test-runner grants remain a separate correction.
- **2026-09-12 CDC closure:** [Independent verification](../project07-core-library-research/arc03-findings-and-integration/slice01-run-permissions/cdc-verification.md)
  reproduced all six criteria, canonical gates, source/binary identity and
  release-binary denial controls. The launcher prerequisite for JSON is lifted.
  The repair is verified on release/0.6.x only; no release propagation is claimed.
  Arc01/Slice04 still owns full runtime/graph reconciliation and Arc03/Slice02
  still owns test-runner permissions. Four other baseline discoveries remain open.
- **Source material:** [baseline](../project07-core-library-research/arc01-format-runtime-evidence/slice01-baseline-and-protocol/artifacts/baseline.md),
  [protocol](../project07-core-library-research/arc01-format-runtime-evidence/slice01-baseline-and-protocol/artifacts/research-protocol.md).

### `D-2609-LINT` — the same skill forbids and requires generated-output lint/format

- **What:** At release/0.6.x `8c66469`, `assets/ai/SKILL.md:76-79` says users
  must not run Deno lint/format on compiled output; `:709-715` prescribes the
  pipeline with MUST. Guide `docs/guides/14-no-node-boundary.md` ID-22 repeats
  the latter route. These are conflicting instructions, not an executed
  compiler failure.
- **How found:** `audit` · **Guess:** Medium-high for authoring consistency.
- **Kind:** `trap` · **Status:** `open`
- **Owner:** Project07 Arc02 capture and Arc03 guide correction when opened.
  Re-entry: retain affected task, amend authoritative guide, replay task.
- **Source material:** [findings](../project07-core-library-research/arc01-format-runtime-evidence/slice01-baseline-and-protocol/artifacts/findings.md).
  Distinct from D-2607-V5DK's earlier dist-command correction.

### `D-2609-NPMB` — npm boundary wording conflicts with guide examples and tooling

- **What:** At release/0.6.x `8c66469`, `assets/ai/SKILL.md:21` says strictly
  no npm in development workflows; guide `docs/guides/14-no-node-boundary.md`
  ID-07/24 teaches npm dependencies (`:103`, `:304-315`), while project.json:11
  maps astring to `npm:astring@^1.9.0`. Compiler tooling, new-library runtime
  policy and registry/source ancestry need separate, explicit scopes.
- **How found:** `audit` · **Guess:** Medium-high — invites accidental policy
  exceptions in new libraries.
- **Kind:** `trap` · **Status:** `open`
- **Owner:** Project07 Arc01/Slice04 dependency policy and Arc03 guide correction
  when opened. Existing dependency does not authorize new npm adoption.
- **Source material:** [source register](../project07-core-library-research/arc01-format-runtime-evidence/slice01-baseline-and-protocol/artifacts/source-register.md).

### `D-2609-JSER` — book serialization summary omits the BigInt throwing case

- **What:** Separate book repository cnbbooks/lykn at
  `6aa379d1534b3cf680bc5a0eb5c344c99f975c16`,
  `src/part5/chapter25/2-json.md:44` lists BigInt among unsupported values and
  says such values are dropped or converted to null. ECMAScript 2025
  §25.5.2.2 requires a TypeError for a remaining BigInt value. The summary
  needs cases rather than one blanket loss behavior.
- **How found:** `audit` (book/spec comparison).
- **Guess:** Medium-high — wrong failure expectations for file serialization.
- **Kind:** `bug` · **Status:** `open`
- **Owner:** Project07 Arc02 J-09/AT-05 reproduction, Arc03 book correction
  coordinated with Project02 arc16; no book edit or new route claimed here.
- **Source material:** [findings](../project07-core-library-research/arc01-format-runtime-evidence/slice01-baseline-and-protocol/artifacts/findings.md),
  [ECMAScript 2025](https://tc39.es/ecma262/2025/multipage/structured-data.html#sec-serializejsonproperty).

### `D-2609-YNOD` — JSR YAML document candidate has live Node API imports

- **What:** Published `@eemeli/yaml` 2.9.1 imports `node:process` in
  `src/compose/composer.ts:1`, `src/parse/parser.ts:1`, and `src/log.ts:1`.
  Public `src/index.ts` exports Composer and Parser. The imports are runtime
  source edges, not just upstream development dependencies. JSR availability
  is therefore insufficient to satisfy Project07's Node-API exclusion.
- **How found:** `audit` (all 77 published TS files fetched and their checksums
  matched to the pinned manifest; static imports inspected).
- **Guess:** High for dependency-selection correctness; no vulnerability or
  requirement for the Node executable is asserted.
- **Kind:** `trap` · **Status:** `open`
- **Owner:** Project07 Arc01/Slice04 alternatives/policy decision; after the
  JSON CDC decomposition, Slice03 prepares the full YAML matrix and Slice07
  owns the retained Y-14 document-fidelity requirement. Execution of this
  candidate remains gated. No fork, shim, npm fallback or acceptance inferred.
- **Source material:** [source register](../project07-core-library-research/arc01-format-runtime-evidence/slice01-baseline-and-protocol/artifacts/source-register.md),
  [published composer](https://jsr.io/@eemeli/yaml/2.9.1/src/compose/composer.ts).

### `D-2609-NZRO` — negative-zero literal loses its sign in emitted JavaScript

- **What:** Selected release/0.6.x compiler at `d0bb981` emits
  `Object.is(value, 0)` from `(Object:is value -0)` in the JSON research
  observer. The sign-sensitive test changes meaning before JSON executes.
- **Where:** Project07 Arc01/Slice02 raw transcript, SOURCE cases.lykn attempt3
  and GENERATED cases.js attempt3; [authoring evidence](../project07-core-library-research/arc01-format-runtime-evidence/slice02-json-behavior/artifacts/authoring-observations.md).
- **How found:** `probe` (emitted-source inspection, CC-attested).
- **Guess:** High for numeric correctness. **Kind:** `bug` · **Status:** `open`.
- **Owner:** Proposed Project07 Arc03 compiler correction; no correction slice
  or source repair is claimed. Re-entry: reduce retained source, reproduce
  sign-sensitive output/runtime behavior, then verify an authorized correction.
  The research spelling `(Number "-0")` preserves the experiment, not the compiler.

### `D-2609-JSCF` — composed control/constructor forms compile successfully to invalid JS

- **What:** Selected release/0.6.x compiler at `d0bb981` returns0 for retained
  cases attempt3 while emitting `return while`, `return try`, `return throw`
  and `new await import(...)[...]()`. Unsupported source forms must reject
  honestly; supported forms need valid output. These are emitted-output
  observations, not JSON package failures or a completed root-cause diagnosis.
- **Where:** [Raw source and output](../project07-core-library-research/arc01-format-runtime-evidence/slice02-json-behavior/artifacts/raw-transcript.txt),
  SOURCE/GENERATED cases attempt3; [attribution](../project07-core-library-research/arc01-format-runtime-evidence/slice02-json-behavior/artifacts/authoring-observations.md).
- **How found:** `probe` (CC-attested). **Guess:** High. **Kind:** `bug`.
- **Status:** `open`; related to existing `D-2608-W2HF`'s no-else expression
  symptom, but this broader set has not been reduced to the same root cause.
- **Owner:** Proposed Project07 Arc03 compiler correction. Re-entry: retain
  original task, reduce each shape, check earlier W2HF disposition, and validate
  compiler rejection or valid emitted code. No generated JS edits allowed.

**2026-12-15 native value-match reproduction.** During Slice 26, the sealed
`release/0.6.x` compiler at `5718221306e695cb4cc4d126e5c3e570d6d1f2a7` and the
early Slice 26 candidate both accepted the following complete source with
`lykn compile`. Both emitted `return throw new Error(...)` inside the match
wrapper. Deno 2.9.6 then exited 1 with `SyntaxError: Expression expected` before
the successful arm could run.

```lykn
(func inspect :args (:any value) :returns :number
  :body (match value
          ((obj :code code) code)
          (_ (throw (new Error "inspect: unexpected value")))))

(console:log (inspect (obj :code 7)))
```

Wrapping the fallback body in `(do (throw ...))` compiled and ran in both
ordinary and assertion-stripped builds. This isolates a value-match emission
case for the existing discovery. Slice 26 uses that source form for its
migrations. The discovery remains open.

### `D-2609-UNUS` — compiler warns that referenced research bindings are unused

- **What:** Final JSON research source compiles and runs while compiler warnings
  mark referenced `encoder`, `op`, `a`, `b`, `c`, and supervisor `CLI`/helpers
  unused. Warning order varies between otherwise deterministic executions.
- **Where:** [Retained sources and command stderr](../project07-core-library-research/arc01-format-runtime-evidence/slice02-json-behavior/artifacts/raw-transcript.txt);
  [source-shape record](../project07-core-library-research/arc01-format-runtime-evidence/slice02-json-behavior/artifacts/authoring-observations.md).
- **How found:** `probe` (CC-attested). **Guess:** Medium, obscures useful
  diagnostics. **Kind:** `bug` · **Status:** `open`.
- **Owner:** Proposed Project07 Arc03 diagnostics correction. Re-entry: reproduce
  reference analysis on reduced source before fixing; do not mechanically add
  underscore names or suppress warnings. Root cause remains unresolved.

### 2026-09-12 JSON runtime supplement to `D-2609-JSER`

J-09 on pinned Deno2.7.7 through the corrected Lykn launcher produced TypeError
for BigInt in all three positions (top level, object property, array slot),
twice each. [Results](../project07-core-library-research/arc01-format-runtime-evidence/slice02-json-behavior/artifacts/results.md)
retain the wider omission/null/toJSON table. This strengthens the existing
historical book finding with runtime evidence; it does not assert the current
book is unchanged or close a book correction.

### 2026-09-12 CDC supplement — JSON compiler and evidence findings

[Independent JSON CDC](../project07-core-library-research/arc01-format-runtime-evidence/slice02-json-behavior/cdc-verification.md)
replayed all 354 format attempts and recompiled retained attempt3 from immutable
d0bb981 source in isolation. NZRO/JSCF emitted defects and UNUS diagnostics
reproduced; their repair status remains open and root causes remain unresolved.
JSER's BigInt/cycle position evidence reproduced without a book repair claim.
The review also records CC's Python aggregation deviation and replaces the
independent audit with retained Lykn; future YAML preparation includes evidence
tooling explicitly. The YAML split preserves all families and the YNOD gate.

### `D-2609-DARG` — Deno 2.9.6 loses the script after Lykn's pre-script separator

- **What:** The pinned d0bb981 Lykn CLI emits `deno run ... -- SCRIPT ARGS`.
  After the operator upgraded from Deno 2.7.7 to 2.9.6, two fresh no-import
  launches exited 1 with a missing-script/task-list message before printing the
  program marker. Two explicitly requested `--allow-all` controls failed the
  same way. The exact emitted minimal program succeeds through the later
  operator-suggested `deno eval` route; this does not verify the wrapper.
- **Where:** d0bb981 `crates/lykn-cli/src/main.rs`, cmd_run's pre-script separator;
  upstream Deno v2.9.6 `libs/cli_parser/src/defs.rs:611`, `parse.rs:164–187`,
  `convert.rs:1415–1465`. Source analysis explains the observed missing script_arg;
  no upstream patch or direct-Deno file A/B trial is claimed. Stdin was closed,
  so this is not evidence that stdin support disappeared.
- **How found:** probe; operator runtime upgrade during Project07/Arc01/Slice04.
- **Guess:** serious — blocks the required research launcher and evidence-tooling
  route; this is compatibility failure, not a permission-denial observation.
- **Kind:** bug / compatibility gap.
- **Status:** closed as repaired — source 4dded883bbd321d19635e6fce233343f33803f9e independently verified on Deno 2.9.6, 2026-09-13.
- **Correction CDC:** [Independent verification](../project07-core-library-research/arc03-findings-and-integration/slice06-deno-launch-compatibility/cdc-verification.md)
  reproduced a fresh parent failure, 16 regressions, full gates and eight fresh
  corrected runtime captures using the selected release binary. No fresh
  removed-Deno-2.7.7 or Windows runtime result is claimed. Other discoveries,
  test-runner grants and package-adoption decisions remain separately owned.
- **CDC evidence review, 2026-09-13:** [Independent replay](../project07-core-library-research/arc01-format-runtime-evidence/slice04-dependency-and-runtime-boundary/cdc-verification.md)
  reproduced four minimal wrapper failures and eval success at the same binary
  identities. The blocker is confirmed; implementation and correction CDC remain
  pending. Packet/static verification does not close the discovery.
- **Owner:** Project07/Arc03/Slice06, narrow script selection/path/argument safety
  correction with actual permission regressions and traceable new build.
- **Destination:** [Slice06 plan](../project07-core-library-research/arc03-findings-and-integration/slice06-deno-launch-compatibility/slice-plan.md).
- **Evidence:** [Slice04 blocked handoff](../project07-core-library-research/arc01-format-runtime-evidence/slice04-dependency-and-runtime-boundary/closing-report.md)
  and its lossless packet, original/revised source, actual argv and version hashes.
- **Re-entry:** full Slice04 preparation resumes under its verified 4dded88/Deno
  2.9.6 condition. Preserve all R families, 36 unsupported resource
  cells, 28 document cases and original PERM closure provenance. No silent grants,
  installation/downgrade, source-pin mutation, PATH shim or package adoption.

### `D-2611-RDEO` — public reader accepts EOF inside an ordinary list

- **What:** At source `685bbe1d`, `packages/lang/reader.js:166–221`
  allows readList to reach EOF without requiring a closing parenthesis.
  The unchanged original AT-02 source fails native check and compile at
  line64, while the public compiler accepts it. Its generated module moves
  the four demonstrations inside an uncalled function and runs with empty
  stdout. Exit zero therefore conceals the missing demonstrations.
- **How found:** probe and independent review of Project07 Arc02/S01.
- **Guess:** correctness-grade, because malformed source can silently change
  statement placement and differ between the compilers.
- **Kind:** bug. **Status:** routed, correction open.
- **Owner and destination:** Project07 CDC, language correction under
  [Arc03 A3-04](../project07-core-library-research/arc03-findings-and-integration/arc-plan.md).
  Detail a bounded reader repair with the original source and balanced
  neighbors, then validate both readers and normal public/native callers.
- **Evidence:** [Independent unchanged-source report and raw packet](../project07-core-library-research/arc02-lykn-authoring-evidence/slice01-json-value-and-decoder/artifacts/at02/independent-original/metadata/stage1-report.md).

### `D-2611-NPAT` — nested constructor patterns emit unbound references

- **What:** At `685bbe1d`, a balanced explicit Option/InnerValue source
  matches `Some(InnerNumber(7))` and selects the inner field. Both compilers
  accept it and both runtime paths raise ReferenceError. Native output
  omits the inner tag check and field binding. Public output checks an
  inner temporary outside the block that declares it.
- **How found:** independent balanced L-03 control after AT-02 authoring.
- **Guess:** correctness-grade, because documented nested matching fails
  on a known valid constructor input. The two emitted causes are retained.
- **Kind:** bug. **Status:** routed, correction open.
- **Owner and destination:** Project07 CDC, language correction under
  [Arc03 A3-04](../project07-core-library-research/arc03-findings-and-integration/arc-plan.md).
  Prepare ordered nested check/binding lowering with positive and negative
  patterns, guards and caller-scope validation. The research specimen's
  sequential matches leave this correction obligation open.
- **Evidence:** [Independent exact source, JS and runtime report](../project07-core-library-research/arc02-lykn-authoring-evidence/slice01-json-value-and-decoder/artifacts/at02/independent-original/nested-control/report.md).

### `D-2611-RTCK` — guide return-check timing is contradictory

- **What:** At `685bbe1d`, guide05 ID-02 lines67–68 describes compile-time
  return checking, while lines90–93 describe an inserted runtime check.
  A function declared to return number with literal string body compiles
  in default and stripped modes. Default execution throws a return-type
  TypeError and stripped execution prints the string. The original AT-02
  answer repeated an overly broad static-check claim. Typed bind literals
  have their own static behavior and are outside this witness's conclusion.
- **How found:** guide/answer review and independent discriminating control.
- **Guess:** serious, because users can infer an absent static guarantee.
- **Kind:** trap. **Status:** routed, guide correction open.
- **Owner and destination:** Project07 CDC, guide consistency under
  [Arc03 A3-03](../project07-core-library-research/arc03-findings-and-integration/arc-plan.md).
  Clarify exact static and runtime guarantees and retest the retained source
  before any claim that the guide or the original authoring task is repaired.
- **Evidence:** [Independent typed-return witness and classification](../project07-core-library-research/arc02-lykn-authoring-evidence/slice01-json-value-and-decoder/artifacts/at02/independent-original/metadata/stage1-report.md).

### `D-2611-ZVAR` — public parenthesized zero-field variants become functions

- **What:** At `685bbe1d`, guide00 lines497–516 documents `(Point)` in
  a type declaration as a zero-field constant. A balanced independent
  ZeroForms type with both `(ListZero)` and bare `BareZero`
  compiles and runs in both paths. Native emits two tagged
  constants. Public emits a function for ListZero and a constant for
  BareZero, changing typeof and serialization when the values are used
  according to the guide. Bare syntax remains usable in both paths.
- **How found:** authoring trial and independent isolated syntax control.
- **Guess:** correctness-grade, because using the documented value form
  changes serialization despite successful compilation. Further matching
  effects are a risk inferred from the constructor/value discrepancy.
- **Kind:** bug. **Status:** routed, correction open.
- **Owner and destination:** Project07 CDC, ADT language correction under
  [Arc03 A3-04](../project07-core-library-research/arc03-findings-and-integration/arc-plan.md).
  Reconcile constructor declaration forms and validate value use, matching
  and serialization in both compilers. This differs from NE-D02's
  erroneous call of an already declared zero-field constant.
- **Evidence:** [Independent exact source, outputs and report](../project07-core-library-research/arc02-lykn-authoring-evidence/slice01-json-value-and-decoder/artifacts/at02/independent-original/zero-control/report.md).

### 2026-11-10 ADT engineering destination

The operator approved qualified constructor/match forms and the associated
scope, identity and emission design work. D-2611-NPAT and D-2611-ZVAR now
have their source-correction home in Project03
[Arc04 qualified ADTs](../project03-language-evolution/arc04-qualified-adts/arc-plan.md),
which explicitly contains both findings and the existing NE-T02 design input.
Project07 Arc03 retains its research/correction coordination. Earlier owner
entries remain provenance. RDEO and RTCK retain their reader/guide destinations.
All source corrections remain open.

### `D-2611-RDCL` — public reader makes no progress on an unmatched close

- **What/where:** At `759567f92bd145b5fbd0fbd4273aef368e52aeba`,
  `packages/lang/reader.js:344–349` returns null for `)` without advancing
  the input position; the top-level loop at393–397 repeats while input remains.
  An unmatched top-level close therefore has a nonterminating source path.
  The native reader already returns `unexpected ')'` in
  `crates/lykn-lang/src/reader/parser.rs:88–91` and has the negative test at498.
  Source home is `.worktrees/contract-predicate-lowering`,
  `codex/qualified-adt-core`; the public reader is unchanged during S03/21.
- **How found:** cdc-review during Project03/Arc04/S03 public discard tests,
  following an incomplete CC focused invocation containing malformed source.
  Root inspected the source path; root has not run a separately supervised
  minimal witness. The incomplete invocation is not a numeric runtime result.
- **Guess:** serious — a malformed input can hang public compilation and differs
  from native rejection. Exact runtime supervision/reproduction remains due.
- **Kind:** bug. **Status:** routed, correction open.
- **Parent:** `D-2611-RDEO`, the separately preserved unclosed-list acceptance.
  These are distinct malformed-input failures; neither closes the other.
- **Owner/destination:** Project07 CDC, existing reader correction under
  [Arc03 A3-04](../project07-core-library-research/arc03-findings-and-integration/arc-plan.md).
  Include an externally bounded original witness, precise rejection and
  balanced list/quote/comment/dispatch neighbors, both readers and actual
  public/browser/materialized consumers. No reader edit is authorized by
  Project03's thirteen-path discard assignment; detail the repair separately.
- **Evidence:** The pinned source above and the retained
  [public CC record](../project03-language-evolution/arc04-qualified-adts/slice03-local-qualified-nominal-core/artifacts/increment-b2b3/public/cc/index.md).
  Root later [identified and terminated the exact stalled child](../project03-language-evolution/arc04-qualified-adts/slice03-local-qualified-nominal-core/artifacts/increment-b2b3/root/public-process-cleanup.md);
  the wrapper then recorded143 after external TERM. The earlier incomplete
  observation and source snapshot remain intact.
  Source inspection and CC's incomplete observation are not independent
  software reproduction or repair acceptance.

## D-2611-NUMI — native integral-number formatting range risk

- **2026-12-26 follow-up** · At 6e5a5513 the
  [Project21 controls](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/s04-baseline.md#literal-representation)
  reproduce this at runtime. Multiplication by a literal of magnitude
  10²⁰ with input 1 prints ±9223372036854776000 in native checked and
  stripped, ±100000000000000000000 in Public and browser. Inspect the
  positive, negative, 9007199254740994 and decimal controls together.
  The original risk assessment below is preserved. The emission fix
  remains with Project03.

- **Discovered:**2026-11-13 during Project03 Arc05 S02 numeric alias readiness.
- **Source:** assigned contract-predicate-lowering worktree,
  codex/qualified-adt-core, baseline49982409,
  crates/lykn-lang/src/codegen/emit.rs:180–189 (`emit_number`). Finite values
  with zero fractional part are cast from f64 to i64 before printing. The
  comment assumes they are within i64 range, but the condition checks finiteness
  and fractional part only. Root and separate Sol both inspected this source.
- **Strength:** source-grounded risk; no new numeric-range runtime trial or
  independent behavioral reproduction was performed. Do not count it as an
  accepted repair or general numeric-formatting diagnosis.
- **Boundary:** S02 refinement01 fixes alias-key syntax using the existing
  number writer unchanged. It does not fix or prove large-integral precision/
  range behavior, and makes no new signed-zero guarantee.
- **Owner/destination:** Project03 root/CDC, existing
  [Arc02 maintenance](../project03-language-evolution/arc02-ad-hoc-maintenance/arc-plan.md)
  candidate. Re-entry is a separately detailed source-ready numeric-emission
  repair: confirm the intended number contract and writer callers, reproduce
  representative finite integral values outside i64 range with neighboring
  controls, preserve fractional/negative-zero/nonfinite behavior and verify
  native/public/JSON output as applicable. No slice, trial or source expansion
  is opened by this discovery record.

## D-2611-MPVR — native method-call validation mistakes typed parameter structure for an expression

- **Discovered:**2026-11-14 during Project03 Arc05 S04 declaration-consumer
  authoring, after an actual CLI fixture failed before declaration emission.
- **Where/source:** c60dea62, contract-predicate-lowering task branch and the
  independently integrated release/0.6.x. Native
  crates/lykn-lang/src/classifier/forms.rs check_method_on_expression98–116 and
  walk_method_calls375–390, invoked by crates/lykn-cli/src/validation.rs.
  The prevalidation walk traverses structural parameter-list containers as
  expressions. A first destructuring list followed by a type keyword is then
  mistaken for a parenthesized receiver followed by a method keyword.
- **Observed witness:** a Func :args list beginning with an object parameter
  followed by named typed parameters rejects with `method call on a
  parenthesized expression is not supported`. CC reproduced the exact source
  using the existing c60 release-WORKTREE default/debug CLI
  (`.worktrees/0.6.x/target/debug/lykn`), exit1; this is not an optimized-binary
  execution claim. Retained
  [input and raw release receipts](../project03-language-evolution/arc05-binding-semantics-and-hygienic-emission/slice04-discard-aware-declarations/artifacts/cc/classifier-boundary/).
  Root and separate Sol traced the unchanged code path. This is CC-reproduced
  behavior plus independent source inspection, not independent repair acceptance
  or a reader/parser diagnosis. Broader first-default/structured-parameter
  exposures are a source-grounded risk, not an executed population census.
- **S04 disposition:** no validator edit. Later named default parameters are
  still ParamShape::Simple names and exercise the same declaration-reservation
  producer through an admitted CLI/TypeScript path; a required named parameter
  before the destructured slot supplies an opposing source control. Low-level
  shape tests cover the required-after declaration producer. None establishes
  that the rejected ordinary Source signature is repaired or supported.
- **Owner/destination:** Project03 root/CDC, existing
  [Arc02 maintenance](../project03-language-evolution/arc02-ad-hoc-maintenance/arc-plan.md)
  unopened candidate. Detail a bounded role-aware validation repair before
  execution: distinguish structural parameter containers from real executable
  defaults/bodies, reuse actual function/member layouts where applicable, retain
  real method-on-expression and guarded-match behavior, and verify actual CLI/
  compiler/lint/delivery routes rather than keyword exemptions. Inspect public
  applicability instead of assuming backend parity. Arc06 LI-04 owns resulting
  API/guide/book impact accounting. No repair slice, source expansion or new
  investigation matrix is authorized by this discovery record.

## D-2611-AWEX — native awaited threading inside a call emits a statement block as an expression

- **Discovered:**2026-11-14 during Arc05 S05 correction01 CLI/JSON fixture
  authoring. This is a distinct observed generated-code failure, not proof that
  the accepted Lykn source is invalid or that S05 introduced a regression.
- **Observed:** in the named contract-predicate-lowering task worktree,
  codex/qualified-adt-core, correction01 working tree overfa6562a, actual CLI
  check0 and compile0 accepted `(console:log (some-> (await (Promise:resolve
  await__gensym0.child)) (+ 1)))`. Generated output instead contains
  `console.log({ const await__gensym3 = await ...`, a statement block in call
  argument position. Deno exited1 with SyntaxError; exact complete source,
  generated module, commands and streams are retained in
  [attempt08](../project03-language-evolution/arc05-binding-semantics-and-hygienic-emission/slice05-native-generated-name-hygiene/artifacts/cc/correction01/attempt08-focused-cli.log).
  Root inspected that actual receipt. This is CC runtime evidence, not fresh
  independent reproduction or an established baseline/version comparison.
- **Independent source disposition:** separate Sol compared the retained log
  and current/baseline delta. Some-thread's awaited initial returns its statement
  block through unchanged forms.rs3579–3647; S05 changes names, not that block/
  call-argument construction or codegen block lowering. The inspected S05 change
  does not introduce that structural path. This remains a source comparison,
  not fresh baseline runtime reproduction or a public/compiler version matrix.
- **S05 boundary:** no nested-await lowering repair. Existing top-level
  `(some-> (await ...) (+ 1) (console:log))` fixtures exercise the same name
  reservation producer and pass actual CLI/native/kernel-JSON consumers.
  Substituting that shape does not repair or reject the nested source above.
  Do not classify the failed module as a successful name-collision oracle.
- **Owner/destination:** Project03 root/CDC,
  [Arc02 maintenance](../project03-language-evolution/arc02-ad-hoc-maintenance/arc-plan.md),
  unopened candidate. Re-entry requires pinned baseline/candidate comparison,
  actual completion/effect/await-context design, checked/stripped values and
  failures, actual native/CLI/JSON consumers and independently assessed public
  applicability. Preserve the current failure and investigate before selecting
  lowering or a diagnostic contract. Arc06 LI-04 retains resulting API/guide/book
  impacts. This record opens no source repair, new matrix or release action.

## D-2612-TPKG — generic third-party tool packaging needs an explicit contract

2026-12-09: [Arc02](../project08-cli-plugins/arc02-packaged-plugin-dependencies/arc-plan.md)
now owns the selected JSR provider subset under explicit whole-arc authority;
its [concrete package contract](../project08-cli-plugins/arc02-packaged-plugin-dependencies/artifacts/package-contract.md)
resolves descriptor/assets/exports and consumer graph/override ownership before
assignment. Source dacb retains the observed gaps until implemented/reviewed.
This is not closure of the generic publishing finding: npm plugin export/
asset parity and broader cross-project distribution remain held for design.
S01's selected repair deliberately derives the JSR map only in workspaces
advertising a plugin, including ordinary runtime/tooling helper packages in
that workspace. No-plugin workspace output remains a compatibility control;
its generic namespace assumptions and npm export/assets parity are not claimed
repaired. This same held-for-design item owns those residuals: re-enter with
an independently authored no-plugin package, actual scope/public-key graph and
separate npm payload/export/asset witnesses before assigning a broader fix.
S01's selected publisher subset is independently accepted atbcffe4ce with
actual root/helper maps, compiled metadata/assets and normal provider lock;
its [verification](../project08-cli-plugins/arc02-packaged-plugin-dependencies/slice01-publishable-provider/cdc-verification.md#final-acceptance--bcffe4ce)
does not close generic publishing or establish registry consumption.
The no-plugin route also retains the legacy whole-text import rewriter.
S01's actual unrelated-literal mutation was reproduced in the plugin route
before that route switched to faithful byte copying; the unchanged legacy
function's no-plugin applicability is source-attested, not a separate new CLI
reproduction. Broader repair re-entry must include literal/comment preservation
alongside namespace/export/npm witnesses. No-plugin snapshot preservation is
compatibility evidence, not a claim that this semantic risk is repaired.

- **What:** Project08's author/consumer walkthrough found current staging
  assumptions that cannot simply be inherited as a generic third-party tool
  distribution contract: recognized workspace imports rewrite to `@lykn/`,
  generated npm metadata exposes only `.` → `./mod.js`, and runtime/tooling
  deno metadata and data-file handling do not preserve a future plugin
  descriptor automatically. Scope and export issues also affect non-plugin
  third-party library publishing, so their disposition may cross projects.
- **Where:** `release/0.6.x` at
  `82f1b65b92529979afd6c624183912ca31453927`,
  `crates/lykn-cli/src/dist.rs`: `rewrite_imports` (77), `stage_runtime` (108),
  `stage_tooling` (166), `copy_js_files` (324), `write_deno_json` (493),
  `write_package_json` (532). See the immutable source links and qualified
  findings in the workflow assessment below.
- **How found:** `cdc-review` of source during operator-requested workflow
  analysis. **Guess:** correctness-grade for the proposed external-author
  workflow; not a reproduced third-party publication failure.
- **Kind:** `gap` · **Status:** `held-for-design`.
- **Evidence:** Attested: [Project08 workflow analysis](../project08-cli-plugins/artifacts/research/workflow-thought-experiments.md#what-source-establishes-today).
  Source/snapshots were inspected; no publication, new fixture execution or
  package round-trip test was performed. Future descriptor omission is a
  missing feature contract, not proof an existing accepted schema is broken.
- **Owner/disposition:** Project08/CDC design discussion owns the plugin
  requirements; general publishing ownership/source implementation remains
  unassigned. Re-enter after deciding supported distribution targets and
  descriptor format, with a separate non-`@lykn` author/consumer fixture and
  applicable artifact/runtime witnesses. Do not infer npm/JSR parity, route
  to an unopened implementation arc, or expand into a publishing audit/repair
  from this record. No project/release gate is closed or newly made a
  whole-project blocker.

## D-2612-M6CI — canonical Ubuntu M6 needs declared dependency and output prerequisites

- **What:** unchanged M6 executes seven public files with strict `--cached-only`
  and asserts a literal plain Deno summary. Ordinary CI does not explicitly
  prepare the locked assertion/type graph or plain output before the canonical
  gate; a warm local cache/plain terminal concealed these prerequisites.
- **Where:** source `codex/cli-plugins-local` at
  `dacb3a7968c367995a6ed15f0cfff75694019cb8`,
  `crates/lykn-cli/tests/macro_dependencies.rs`1133–1163, root Makefile and
  `.github/workflows/ci.yml`. These relevant test/library/lock paths are
  unchanged from release/0.6.x82f1b65b; no claim about every historical branch.
- **How found:** `cdc-review` of two actual separately approved Ubuntu jobs,
  then bounded native cache and color controls. **Guess:** correctness-grade
  CI reproducibility gap; no demonstrated plugin/compiler product defect.
- **Kind:** `gap` · **Status:** `routed`.
- **Evidence:** [Project08 precise first prerequisite/receipts](../project08-cli-plugins/arc01-local-plugins/artifacts/ubuntu-witness-iteration02.md),
  [second failure and color control](../project08-cli-plugins/arc01-local-plugins/artifacts/ubuntu-witness-iteration03.md).
  First actual Ubuntu M6 misses internal/types.ts; second frozen preparation
  succeeds and inner70/70 passes, but ANSI breaks the unchanged outer literal
  assertion. Faithful local GITHUB_ACTIONS/no-FORCE_COLOR control reproduces
  that failure; NO_COLOR=1 alone passes with the same source/prepared cache.
- **Owner/destination:** existing [Project03 Arc02 maintenance intake](../project03-language-evolution/arc02-ad-hoc-maintenance/arc-plan.md#d-2612-m6ci--unopened-canonical-ci-prerequisite-intake).
  Later finite design/authority must declare precise graph/plain-output
  prerequisites for the actual canonical CI owner and independently witness a
  cold Ubuntu full gate, preserving frozen lock, strict cache/assertions and
  all populations. Arc01's validation-only workflow does not repair ordinary
  main/release CI. Existing hosted-ci-repair owns two unrelated fixture tests,
  not this M6 issue; no pending fix is imported. This routing opens no source
  repair, remote retry, release propagation or maintenance slice.

## D-2612-ASYNCGUIDE — terminal await and rejection-handler wording differ

- **What:** source03-error-handling ID13 is MUST and says every Promise chain
  ends in catch or await inside try/catch; runtime12 ID05 and async07 ID10
  demonstrate direct top-level await. ID13 states no terminal-entry exception.
  The distinction between floating async work and deliberate failed module
  evaluation is not expressed consistently.
- **Where:** unchanged guides at product1f2a84f3, docs/guides/03-error-handling.md
  352–408,12-deno/12-01-runtime-basics.md ID05 and07-async-concurrency.md ID10;
  current provider CLI awaits its work and the host preserves numeric status.
- **How found:** CDC loaded fetch-specific guide routes during Arc02 readiness,
  then requested bounded independent applicability review from the approved
  fresh CDC context. **Guess:** guidance clarification, not a reproduced runtime
  failure or permission to weaken error handling.
- **Kind:** ambiguity · **Status:** routed, unopened.
- **Evidence:** [S01 contextual disposition](../project08-cli-plugins/arc02-packaged-plugin-dependencies/slice01-publishable-provider/cdc-verification.md#guide-applicability--terminal-await).
  Both reviewers judge terminal CLI propagation acceptable under the accepted
  process-status contract; this is contextual reasoning, not a literal ID13
  exception. Future fetch RPC helper explicitly catches/logs rejection and
  accepts a finite signal; no prototype is retroactively production-compliant.
- **Owner/destination:** existing [Project03 Arc02 maintenance intake](../project03-language-evolution/arc02-ad-hoc-maintenance/arc-plan.md#d-2612-asyncguide--unopened-guide-clarification).
  Re-entry needs a finite source-guide clarification distinguishing terminal
  failure propagation from lost/dangling promises, preserving examples and
  rejection obligations. No source repair, new slice or investigation starts
  from this routing; no universal exception is adopted.

## D-2612-DCOM — Deno scoped-permission comma regression

- **What:** Deno's documented doubled-comma path escaping can fail during
  argument parsing before program entry. This prevents exact scoped grants for
  comma-containing resource or destination paths; unescaped commas can split
  into unintended grants and are not a safe substitute.
- **Where:** Project08 Arc03 S01 native bundled-create adapter and selected
  installed Deno2.9.6. The owning unchanged deno-compat.yml declares2.3.1 floor;
  permission-set config needs2.5+ and is not introduced as an incidental workaround.
- **How found:** CC's first real comma-path create and isolated native same-
  program permission-flag controls; CDC/root inspect source/primary docs.
  First focused population0passed/2failed remains retained, alongside later
  plain/space/Unicode outcomes. Exact local version/argv and original tool-only
  versus raw-log provenance belong in the owning slice's execution evidence.
- **Kind:** dependency/runtime limitation; **Status:** watched, no repair opened.
- **Evidence:** [current scoped disposition](../project08-cli-plugins/arc03-plugin-create-reference/arc-plan.md#binding-creation-contract)
  and [S01 history](../project08-cli-plugins/arc03-plugin-create-reference/slice01-bundled-create/slice-plan.md#assignment-history).
  [Primary upstream37114](https://github.com/denoland/deno/issues/37114) reports
  the same startup error on2.9.8/Ubuntu, with2.9.4 working. This is separate from
  our installed2.9.6 observation; no merged-fix or complete version-range claim.
- **Owner/re-entry:** Lykn CLI/runtime maintainer, watched through Project08
  Arc03 closure. Once an upstream-fixed compatible runtime is actually selected,
  rerun the same bounded exact-flag/startup/create/no-destination-write controls
  and update the documented limit only on actual results. Preserve correct
  escaping, --no-config and exact grants meanwhile. No runtime install/change,
  wider grants, generic plugin repair, new maintenance slice or external action
  is authorized by this record. This corrects an author-added positive edge
  promise explicitly; it does not waive the unchanged full gate or required
  space/Unicode creation.

## D-2612-RSIF — native reset! value-if emits a statement in JavaScript expression position

- **Discovered:**2026-12-14 during Project09 Arc03 S02 real package/IIFE work.
- **How found:** dogfooding plus independent review. **Guess:** serious, because
  accepted source can be staged with syntactically unusable generated output.
  **Kind:** bug. **Status:** open.
- **Where/pin:** actual native CLI from released opening
  `fede5999b6b40bc4e35637e7edf95ae759445345`, binary SHA
  `419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034`.
  Source form is `reset!` whose value is an `if`; emitter cause/location is not
  traced. This is not a reader diagnosis or a public/JS compiler matrix.
- **Observed:** Project09's initial S02 working package built/dist-staged with
  exit0, but real pinned Deno bundling rejected emitted `result.value = if ...`
  at runtime.js:112:22. The vanished original Lykn working form is explicitly
  reconstructed, not claimed as a committed exact source witness.
- **Independent reproduction:** separate Luna reviewer compiled that labeled
  reconstructed form in a fresh scratch module: native compile0, then pinned
  Deno check1 with SyntaxError at compiler-candidate.js:3:16. A bind-with-if
  value control compiled/checked0 as a ternary. This is an exact fresh
  reproduction of the recorded form, with the original-input caveat retained.
  [Source, generated excerpt, commands and attributed receipts](../project09-htmx-port/arc03-full-core-parity/slice02-dom-queries-and-inheritance/artifacts/reproduction.md#preserved-early-compiler-output-failure).
- **Port disposition:** ordinary Lykn conditional branches with separate reset!
  statements compile and bundle; generated JS was never hand-repaired. This
  workaround does not repair or close the compiler finding and is not currently
  an Arc03 blocker.
- **Owner/destination:** retained at Project09 Arc03 S02 pending compiler
  maintenance triage. No destination record yet contains an assigned repair, so
  this row remains open, not routed. No compiler implementation, broader inquiry,
  remote ticket or release action is authorized by this record. Before repair,
  establish the intended expression-role contract and native/public applicability
  with real receipts; preserve this narrow failure and its successful control.

## D-2612-IFAR — extra if operands accepted while later fixture arms disappear

- **Discovered:** 2026-12-14 during Project09 Arc03 S03 native wildcard/disable
  verification. **How found:** dogfooding plus root generated-output inspection.
  **Guess:** correctness-grade diagnostic gap: malformed source can compile
  successfully while author-intended statements are absent. **Kind:** gap
  candidate. **Status:** open; not a diagnosed compiler implementation defect.
- **Exact input:** source branch codex/project09-arc03-core-parity-verified,
  commit `74ab0828c58e6b0feb7678bb743fc5941559c501`,
  `examples/htmx/arc03-config/observer.lykn:196–214`. A missing close leaves the
  later innerHTML/static-security/dynamic-security conditionals inside the
  earlier cleanup `if` as extra operands. The user-authored fixture shape is
  erroneous; this candidate concerns its acceptance without an arity diagnostic.
- **Observed evidence:** pinned native CLI SHA
  `419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034`
  compiled the fixture successfully. Root's real browser run reached the expected
  static0/dynamic1 HTTP counts but eight guard actions timed out before Complete;
  root inspected generated observer.js and found the later completion arms
  missing. CC inspected the corrected generation, and CDC inspected the exact
  frozen input. This is attributed actual-run evidence, not a fresh isolated
  minimal reproduction, public-compiler matrix or emitter-cause diagnosis.
  [Preserved failure and correction receipts](../project09-htmx-port/arc03-full-core-parity/slice03-configuration-and-startup/artifacts/reproduction.md#iteration02-observer-completion-arm-repair-current-native-batch-pending).
- **Port disposition:** correctly close the independent conditionals in source;
  never patch generated JS. Corrected fixture commit
  `8fbb9b4e8217bed3c930ed03bc80e8aadc8c4d29` emits both guard branches and root's
  fresh native guard sequences completed. This repairs the fixture, not the
  compiler diagnostic candidate. It is not an Arc03 product blocker.
- **Owner/destination:** retained in this register pending compiler-maintenance
  triage; no committed destination assigns a repair, so not routed. Re-entry
  needs the intended if-arity/diagnostic contract and a tiny real exact-pin
  reproduction/control before deciding whether and where a diagnostic belongs.
  No compiler implementation, broad inquiry, external ticket or release action
  is authorized by this record.

## D-2612-BEIL — Book EPUB retains unresolved Markdown chapter links

- **Discovered:** 2026-12-14 in Project09 Arc08 Slice05 rendered Book review.
  **How found:** producer disclosure, independently confirmed by root and the
  distinct Luna reviewer on actual archives. **Kind:** Book delivery gap.
  **Status:** open; no backend repair is assigned by this record.
- **Observed boundary:** original Book c76ab71 EPUB already retains .md# hrefs
  (for example the Chapter2 surface sidebar reference from 1-bind), contains
  only corresponding .html chapter entries, and has no target section ids.
  Candidate9e36/cacd likewise renders the newly added Installing/Browser .md#
  references without resolving their archive targets. HTML output correctly
  rewrites the links and supplies the expected anchors. This is observed output
  of the real mdBook/EPUB0.5.4 toolchain with untouched Book config, not a mock
  reader or a diagnosed preprocessor cause.
- **Slice disposition:** root and reviewer agree to replace ONLY six newly
  added references with exact chapter/section names reachable through the EPUB
  TOC. Existing links remain a disclosed baseline limitation. Recipes, native
  code, config/backend and source publication scope stay unchanged. See the
  [preserved scoped disposition](../project09-htmx-port/arc08-consl/slice05-docs-and-examples/cc-prompt-iteration13.md).
- **Owner/destination:** Book maintenance triage; not routed to a committed
  repair arc. Re-entry needs an actual supported shared-format linking policy
  and real HTML/EPUB archive/control checks before choosing source or backend
  work. No new dependency, preprocessor, external ticket, other arc dispatch,
  Book integration or publication is authorized here.

- **2026-12-17 reproduced in Project03 Arc04 Slice11:** the paired Book
  4e4ef4c6 EPUB retained new Chapter 10 and Chapter 14 .md hrefs although
  their archive targets were .html. Independent Sol review checked both
  actual renderers. Book 385e35fa replaces only ten newly added chapter
  and section links with precise TOC reference text. The corrected exact
  upstream composition rendered and passed EPUB archive integrity.
  Older EPUB links and the renderer remain with this open discovery.
  [Slice 11 joined verification](../project03-language-evolution/arc04-qualified-adts/slice11-local-qualified-nominal-activation/artifacts/d08-d10-joined-verification.md).

## D-2612-ADTT — payload tag overwrites the current ADT discriminant

- **Discovered:** 2026-12-14 during Project03 Arc01 S25 closure-evidence scoping.
  Root found the concrete counterexample; distinct CDC reproduced it on the real
  promoted native compiler. **Kind:** current representation hazard / future
  acceptance witness. **Status:** open reproduction; no repair is assigned here.
- **Pinned input:** release `d5dba507541ceca8a9615d9040c53ef8338bbe6b`, debug CLI
  SHA-256 `7df01d2ad09873ab5e1ea55fcaa92fbed904357301970925417878af626bc51f`.
  [Exact source](../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/artifacts/fixtures/tag-field.lykn):

  ```lisp
  (type Shape (Filled :string tag) Empty)
  (match (Filled "Foreign")
    ((Filled value) (console:log value))
    (Empty (console:log "empty")))
  ```

- **Actual result:** ordinary native `lykn check` exit0; ordinary `lykn compile`
  exit0, with only unused Shape warning1:7. Complete emitted JS contains
  `return { tag: "Filled", tag: tag };`. The second property replaces the
  discriminant with `"Foreign"`. Real Deno2.9.6 exits1 with
  `match: no matching pattern`, despite the fresh producer and both family arms.
  CDC output is under `/private/tmp/lykn-s25-cdc/target/tag-field.mjs`; source
  home is the clean dedicated promotion branch `codex/promote-p03-s24-structural`
  at `/private/tmp/lykn-p03-a01-s24-source`. Native emission begins at
  `crates/lykn-lang/src/emitter/forms.rs::emit_type` (3806 at this pin).
- **Existing decision, not a new remedy:** focused duplicate search found no
  separate backlog reproduction. The accepted prospective
  [Arc04 qualified ADT contract](../project03-language-evolution/arc04-qualified-adts/slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md)
  already reserves `tag` as payload and specifies non-writable discriminants
  and frozen zero-field singletons (naming/representation sections). Those are
  future nominal representation obligations, not implemented guarantees of this
  release. Preserve this as an Arc04 S11 acceptance witness and discuss it with
  that owner; do not invent another representation decision or choose a repair.
- **S25 disposition:** do not certify current closure when emitted payload keys
  collide with the discriminant. Keep legacy diagnostics/acceptance for that
  unproved subject. S25 does not reject the declaration, rewrite emission or
  activate nominal/ABI semantics. Re-entry for repair requires explicit owner
  scope, current native/public applicability, source diagnostic/migration choice
  and real paired tests. No Arc04 implementation, publication or broader audit
  follows from this note. The candidate remains in this backlog until a committed
  destination actually assigns the concrete work.

## D-2612-SOME — ADT example calls an unbound Some constructor

- **What** — `examples/surface/data-types.lykn` passes native checking
  and then throws `ReferenceError: Some is not defined` at the first
  `Some(42)` call. The example describes the Option runtime as
  auto-imported. Its constructor metadata is available to analysis.
- **Where** — [Release source at 57182213](https://github.com/lykn-lang/lykn/blob/5718221306e695cb4cc4d126e5c3e570d6d1f2a7/examples/surface/data-types.lykn#L14).
- **How found** — Reproduced during the Slice 26 migration census
  and again before enforcement using Deno 2.9.6 and the built
  `@lykn/consl` package.
- **Guess** — Blocks the first runtime example in this module.
- **Kind** — Bug.
- **Status** — Routed to the existing [Project 11 runtime prelude and optional combinators record](../project11-adt-research/arc01-adt-capability-audit/slice01-current-support/artifacts/deferred-work.md#runtime-constructor-reproduction-from-slice-26).

## D-2612-OBKY — Object-pattern presence and selection use different key spellings

- **Observed** — A record built with `(obj :created-at 41)` reads as
  `41` through Lykn member access. An object pattern for
  `(obj :created-at time)` on the same record selects its fallback.
  Real native checked and stripped, public Source, and browser
  compiler outputs each print `41` then `fallback` in Deno 2.9.6.
- **Pin and cause** — At `124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb`
  in the clean `release/0.6.x` source checkout, both compiler routes
  construct and fetch `createdAt`, but test presence with the literal
  `"created-at"`. [Exact minimal Lykn input](../project03-language-evolution/arc04-qualified-adts/slice11-local-qualified-nominal-activation/artifacts/witnesses/dashed-structural-pattern.lykn).
- **Disposition** — S11's paired example uses explicit `createdAt`
  wire keys with an actual Deno KV control. Route the general compiler
  behavior to a future compiler semantics intake that can preserve
  literal foreign keys and audit source key normalization. No repair
  or policy change is assigned here.
  [Book boundary evidence](../project03-language-evolution/arc04-qualified-adts/slice11-local-qualified-nominal-activation/artifacts/book-boundary-disposition.md).

## D-2612-AWGR — Native emission applies member access before await

**Status** — Open runtime reproduction. Found while checking the async
generator observer in Project 03 Arc 04 Slice 10.

```lykn
(async (func load-record :args () :returns :object :body (obj :value 7)))

(console:log "inline" (get (await (load-record)) "value"))
(bind loaded (await (load-record)))
(console:log "bound" loaded:value)
```

Native compilation and Deno 2.9.6 execution exited zero at release
`425d4c2d` and at the Slice 10 composition `70db112d`. Both printed
`inline undefined` and `bound 7`. The inline form emitted
`await loadRecord()["value"]`, which reads the property of the promise.
The actual public compiler emitted `(await loadRecord())["value"]` and
printed `7` in both positions using the same runtime.

The Slice 10 observer binds the resolved iteration record before reading
its property. A later compiler fix can use this independent example to
verify grouping without involving generators.

## D-2612-AROB — native zero-argument fn object body emits invalid arrow syntax

- **Discovered:**2026-12-15, Project09 Arc03 Slice05 B08 actual full HTTP graph
  preflight. **How found:**dogfooding. **Kind:**bug candidate.
  **Guess:**correctness-grade, because successful native compilation can yield
  JavaScript which the real browser bundler cannot parse. **Status:**open.
- **Exact pin:**native CLI from compilerfede5999b6b40bc4e35637e7edf95ae759445345,
  SHA419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034.
  This records that pin, not current release or public compiler applicability.
- **Input caveat:**the original uncommitted fixture callback excerpt is preserved
  in the committed [B08 reproduction](../project09-htmx-port/arc03-full-core-parity/slice05-request-values-and-validation/artifacts/reproduction.md#preserved-preflight-failure-and-repair),
  checkpoint92d26763. It is not claimed as an immutable original source commit:
  `(set! window:foo (fn () (obj :v1 "test" :v2 42)))`.
- **Observed:**CC's first actual served ESM5 and global3 graph links both failed
  before any browser action. Emitted runner.js:211 was
  `window.foo = () => { v1: "test", v2: 42 };`; pinned Deno2.9.6 reported
  `SyntaxError: Expected ';', '}' or <eof>` at211:40. This is an attributed real
  link failure, not an independently rerun minimal compiler probe or traced
  emitter diagnosis. No claim about the single-property or typed-function
  variant is inferred.
- **Port disposition:**same object is returned through source-authored native
  `Object:assign` call in the callback. Actual corrected fixture1e1c932d compiles
  and links both complete HTTP graphs, then passes native B08 in all three
  modes. Generated JavaScript was never hand-repaired. This workaround does
  not repair the compiler finding and is not a current port blocker.
- **Owner/destination:**unassigned compiler-maintenance triage; no committed
  destination yet accepts a repair, so open/unrouted. This record authorizes no
  compiler implementation, extra inquiry, remote ticket, integration or release.
  Establish intended object-expression/function-body lowering and exact backend
  applicability with real receipts before repair; retain original-input caveat.

2026-12-19 · Arc10 S01 adds a [typed one-argument control](../project03-language-evolution/arc10-adt-subject-evidence/slice01-evidence-model-and-census/artifacts/review/review-note-typed-arrow-object.md).
At native release/0.6.x 746202ca the object-returning callback in a map
compiles but Deno 2.9.6 rejects the unparenthesized output at 2:55.
CDC and arbiter reproduced this independently. Keep the original
zero-argument observation and the new typed example distinct. The
diagnosis and repair remain open outside the ADT work.

2026-12-23 · [Arc20](../project03-language-evolution/arc20-immutable-adt-default/slice01-construction-and-imports/closing-report.md)
adds a silent single-property case. Both native `9640eba2` and
`438fdc2a` compile `(fn (:any value) (obj :value value))` to
`value => { value: value }`. This parses as a labelled statement and
returns undefined. See lead/shadow.lykn, shadow-m3.js, shadow-m3.log
and shadow.js in the rebuild packet. Include runtime return values
alongside syntax checks when repairing this.

2026-12-23 · [Project21 preflight](../project21-functional-composition/artifacts/inventory.md)
at c69dbae3 extends D-2612-AROB. The shipped collection-folds.lykn and
a minimal two-field callback fail to parse on native stripped. A one-field
callback silently returns undefined. The same three inputs return the
expected values on native checked and Public/browser checked under Deno.
[FP-01](../project21-functional-composition/ledger.md) requires a single
coordinated repair and replay. No implementation or closure yet.

2026-12-23 · Routed to [Project21 Arc01 S01](../project21-functional-composition/arc01-reusable-typed-functions/slice01-callback-expression-bodies/ledger.md)
in planning c91c6afc. Preserve all three earlier reports and the shipped
fold. Track branch verification separately from release integration.

2026-12-23 · D-2612-AROB verified fixed on codex/p21-a01-callbacks
at f388e149. [S01 evidence](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/s01-integration.md)
replays all three earlier shapes and the shipped fold. Release integration
remains pending.

## Full-stack intake — 2026-12-16

From Mycelium Project07, planning commit `c578864`. Native lang baseline:
`release/0.6.x` at `c12e0da7373079be16b7f06a6cf45687a486242c`, Deno 2.9.6,
macOS ARM64, Turso 0.8.4. [Handoff](full-stack-2026-12-16/handoff.md),
[repros and evidence](full-stack-2026-12-16/README.md),
[provenance and limits](full-stack-2026-12-16/provenance.md),
[rerun exits](full-stack-2026-12-16/receipts.tsv).
These are author reruns and preserved observations, not independent acceptance
or repairs. No npm/Node executables or Elixir were used.

### `D-2612-ADCF` — add's cache subprocess can select a different project config

- **What:** `lykn add` edits root `project.json` but its `deno info` child does
  not select that config. With the owning project set to `nodeModulesDir: auto`
  and a deliberately constructed parent `deno.json` set to manual, add writes
  the pins then exits 1. A local discovery symlink makes the same command pass.
  The clean cached case also passes without a symlink; this is conditional.
- **Where:** pinned source `crates/lykn-cli/src/add.rs:152-153`;
  [controlled repro](full-stack-2026-12-16/repros/add/config-control/project/project.json)
  and [failure](full-stack-2026-12-16/evidence/add-conflicting-discovery.log).
- **How found:** `dogfooding`, followed by explicit config-selection controls.
- **Guess:** Medium onboarding failure for native npm dependencies.
- **Kind:** `bug` · **Status:** `open`.
- **Owner:** unassigned CLI maintenance; select a concrete destination before
  routing. DX01. The original failing stderr was not retained; the intake's
  controlled failure is new evidence, not a relabelled original run.

### `D-2612-DIST` — root-only runtime dependency mappings are absent after dist

- **What:** the app uses a root Turso import added through `lykn add`;
  `lykn dist` exits 0 but staged Deno imports omit Turso and npm dependencies
  are empty. Running the entire relocated output fails resolving Turso before
  native loading. The retained source workflow passed 35 assertions.
- **Where:** pinned `crates/lykn-cli/src/dist.rs:1969,2079-2086`;
  [source root](full-stack-2026-12-16/repros/staging/project.json),
  [staged metadata](full-stack-2026-12-16/evidence/staged-metadata/project.json),
  [relocated rerun](full-stack-2026-12-16/evidence/relocated-dist-recheck.log).
- **How found:** `dogfooding`.
- **Guess:** High for deployability of this successful development configuration.
- **Kind:** `gap` · **Status:** `open`.
- **Owner:** unassigned CLI/dependency-staging maintenance. DX02. Resolve package
  versus app staging and root/package import ownership before choosing a repair;
  no claim that all dist configurations fail or that native deployment is solved.

### `D-2612-TGRD` — a non-tail no-else guard inside try is rejected as an expression

- **What:** native check rejects `(if (not ok) (throw ...))` inside `try`, even
  with a following `true` result and a catch returning false. Preserve the
  intended statement/try contract while deciding whether this rejection is wrong.
- **Where:** [six-line guard location](full-stack-2026-12-16/repros/compiler/minimal-guard-in-try.lykn)
  line 6; [check rerun](full-stack-2026-12-16/evidence/guard-recheck.log).
- **How found:** `probe`, reduced from application authoring failure.
- **Guess:** Medium control-flow authoring obstacle.
- **Kind:** `bug` candidate · **Status:** `open`.
- **Owner:** unassigned compiler maintenance. DX03. Related `D-2608-W2HF`
  concerns a genuinely expression-position no-else case, not automatically
  this non-tail statement classification. No new repair assignment is inferred.

### Supplement to `D-2609-JSCF` — typed tail throw, DX04

At the intake's native baseline, the reduced
[typed function](full-stack-2026-12-16/repros/compiler/minimal-tail-throw.lykn)
ends in `(throw error)`. Its generated result assertion declares
`const result__gensym0 = throw error;`; `lykn run` exits 1 with a syntax error
before the intended Error can be thrown. [Original generated witness](full-stack-2026-12-16/evidence/minimal-tail-throw.generated.js.txt),
[rerun](full-stack-2026-12-16/evidence/tail-throw-recheck.log).
**How found:** `probe`. **Guess:** High correctness impact. Retain the existing
open bug/owner; this is additional reduced evidence, not a duplicate ID or fix.

### Supplement to `D-2609-UNUS` — member receiver false warning, DX05

[Two-line source](full-stack-2026-12-16/repros/compiler/member-reference.lykn)
binds person, then prints `person:name`. Native `lykn run` exits 0, warns person
unused and prints Ada. [Log](full-stack-2026-12-16/evidence/member-reference.log).
The original [preservation log](full-stack-2026-12-16/evidence/preservation-check.log)
also warns about referenced helper inputs while passing 22 comparisons.
**How found:** `probe`. **Guess:** Medium diagnostic trust impact. Existing bug
remains open with its existing proposed owner. Root cause is untraced; do not
suppress the warnings by renaming used bindings or duplicate the discovery.

**2026-12-16 P12 native Book-control residual:** the
[retained four-line source](../project12-language-workflow-hardening/arc01-compiler-control-and-references/slice03-member-reference-diagnostics/artifacts/top-level-if-reference.lykn)
reads person:profile:name into display-name, then reads that plain identifier
only inside top-level if. CDC independently compiled/executed it with exact
native97e959a4: compile0 warns person1:1 and display-name2:1; runtime0. P12 S03
owns the receiver warning, while the separate structural plain-reference gap
is concretely received by [P07 Arc03 UNUS-IF-01](../project07-core-library-research/arc03-findings-and-integration/ledger.md#dated-receiving-queue--2026-12-16)
under A3-04, with source/Book assignment and regression re-entry trigger. It
remains open; CC's S03 after observation is not yet independently accepted.
This supplement preserves the wider D-2609-UNUS identity and does not imply
that altered teaching examples repair the remaining structural defect.

### `D-2612-NAPI` — native dependency setup lacks a clear scoped diagnostic recipe

- **What:** loader fallback noise obscures an actual scoped FFI denial; native
  resolution paths depend on effective config. The final workflow passes with
  appropriate grants. Consider explaining resolved native library/config paths,
  platform and missing grants before suggesting a generic package reinstall.
- **Where:** [failed app attempt](full-stack-2026-12-16/evidence/workflow-attempt02.log)
  includes `NotCapable` for the actual library; [passing workflow](full-stack-2026-12-16/evidence/workflow-validated.log).
- **How found:** `dogfooding`.
- **Guess:** Medium onboarding friction.
- **Kind:** `gap` · **Status:** `open`.
- **Owner:** unassigned CLI doctor/setup design. DX07. Third-party loader text
  recommends npm; that was neither followed nor adopted. No Lykn native-runtime
  bug, automatic permission grant, lifecycle-script policy or implemented doctor
  feature is claimed. Distinct historical paths do not establish binary causation.

### `D-2612-PTST` — generated plugin provider's testing pin needs compatibility evidence

The bullets retain the original intake; current bounded disposition follows.

- **What:** the 0.6.0 host generates testing imports pinned to 0.5.2.
  Creation/build/consumer dispatch pass; provider tests were not run.
- **Where:** pinned source
  `crates/lykn-cli/bundled/plugin-create/packages/plugin-create/templates/project.json:6-7`;
  [generated config](full-stack-2026-12-16/repros/plugin/project.json).
- **How found:** `dogfooding`.
- **Guess:** Low until intended compatibility and actual provider tests are checked.
- **Kind:** `gap` · **Status:** `open`.
- **Owner:** unassigned CLI plugin-template maintenance. DX08. Treat this as a
  verification question, not proof of incompatibility or authority to bump a pin.

**Current2026-12-17: closed as a bounded verification gap by Project12 Arc04S01.**
Source6564824f/Bookc34ff52 delivered unchanged0.5.2/four programs and accurate
paired guidance. Actual fresh four named tests4/4, warm runtime frozen4/4/lock0,
consumed primary-byte identity, complete local route, independent8Book fences/
normal formats, exact CI/public/integrated and actual planning checkpointdb3e1a3d
support the [accepted result](../project12-language-workflow-hardening/arc04-verified-adopter-recipes/slice01-provider-testing-contract/cdc-verification.md).
This does not prove other versions/platforms/all-phase offline acquisition or
close CLI-plugin architecture/conversion/human UAT. Re-enter on a concrete
different host/library tuple or actual named-test incompatibility.

### `D-2612-BDIR` — book deployment page passes a directory to single-file compile

The bullets retain original intake; current bounded disposition follows.

- **What:** book chapter38 teaches `lykn compile --strip-assertions
  packages/shortn-ui/ -o dist/`; same input shape exits 1, `Is a directory`.
- **Where:** book commit `28d1e050a36a82c6ee5f4fc3f08737a522fae30d`,
  `src/part8/chapter38/6-deploy.md:4`, [copied page](full-stack-2026-12-16/evidence/book-ch38-deploy.md);
  [repro package](full-stack-2026-12-16/repros/book/packages/shortn-ui/mod.lykn),
  [log](full-stack-2026-12-16/evidence/book-directory-compile.log).
- **How found:** `dogfooding`, followed by minimal command replay.
- **Guess:** Medium tutorial deployment blocker.
- **Kind:** `bug` · **Status:** `open`.
- **Owner:** proposed existing Project02 Arc16 / separate book owner, pending
  concrete committed assignment. DX10. Verify the replacement recipe; no broad
  chapter validation or new book project is implied.

**Disposition2026-12-17: closed bounded teaching trap.** [Project12 Arc04S03](../project12-language-workflow-hardening/arc04-verified-adopter-recipes/slice03-supported-deployment-recipe/closing-report.md)
delivered sourcee407/Book16d and actual planning0d0b8a64 receipt: explicit three
FILE commands/whole-site copy, current debug versus strip/native relocation and
four HTTP resources, paired Book23/normal formats/actual publication all verified.
P02 Arc16 receives separately from historical edition; Mycelium retains full
app/browser/Chapter39 and project-scale original workflow acceptance. Re-enter
on an exact newly taught command/input/layout mismatch, not an assumed app bundler.

### `D-2612-HDRS` — document literal HTTP header names instead of keyword object keys

The bullets retain the original intake; current bounded disposition follows.

- **What:** keyword `:content-type` intentionally becomes `contentType`;
  Headers then lacks `content-type`. Literal string pairs preserve the name.
  The book's analogous CORS keyword object deserves clarification; the shown
  response helper also sets literal headers, so no live server failure is claimed.
- **Where:** book commit `28d1e050a36a82c6ee5f4fc3f08737a522fae30d`,
  `src/part8/chapter37/5-routes.md:8-11`;
  [probe](full-stack-2026-12-16/repros/book/headers.lykn),
  [output](full-stack-2026-12-16/evidence/header-spelling.log).
- **How found:** `dogfooding`.
- **Guess:** Low documentation trap; chapter38 already has a correct recipe.
- **Kind:** `trap` · **Status:** `open`.
- **Owner:** proposed existing Project02 Arc16 / separate book owner, pending
  concrete committed assignment. DX06. This is not a keyword compiler defect.

**Current2026-12-17: closed documentation trap by Project12 Arc04S02.**
Source22c7a070/Booka1c11e92 delivered accurate literal Headers teaching. Exact
actual Book helper15controls, existing keyword16, Book6/2existing exclusions,
normal formats and exact CI/public/integrated/planning58cb9450 receipt support
the [accepted result](../project12-language-workflow-hardening/arc04-verified-adopter-recipes/slice02-literal-http-headers/cdc-verification.md).
Keyword semantics and correct Chapter38 API remain; no old live failure or
comprehensive browser CORS-policy claim. Re-enter on a concrete protocol-name
or actual taught-helper mismatch, without broadening a keyword compiler change.

### Scoped trending update

This intake adds seven IDs: six dogfooding-origin discoveries (one trap) and
one probe-origin discovery, plus probe supplements to two existing IDs. The
earlier Trending table explicitly remains the historical 2026-07-25 census;
this delta is not a current whole-register count. The concrete repeated shape
here is a successful development command without equivalent relocated/runtime
acceptance. Existing `D-2607-Z5KN` and `D-2607-3VXM` are relevant; no new
systemic ID is needed. Mycelium findings remain with its Project06; DX09's
Deno cancellation warning is app/runtime guidance, not a new lang bug.

## Project12 receiving mandate and scoped audit — 2026-12-16

Later Operator instruction requested a finite new lang hardening project and
Lykn Book updates for every change. The [Project12 plan](../project12-language-workflow-hardening/project-plan.md)
and four arc ledgers are the concrete receiving homes. This dated routing
update supersedes the earlier full-stack intake's unassigned routing fields
for the seven new IDs below once committed with those destinations. Routing is
not repair, independent acceptance, release selection or permission to ship.
The original intake, source pins and earlier discovery wording remain history.

| Permanent ID | Current bounded destination | Disposition |
| --- | --- | --- |
| D-2612-TGRD | [Arc01 C02](../project12-language-workflow-hardening/arc01-compiler-control-and-references/ledger.md) | routed; non-tail try guard, preserving W2HF genuine expression rejection |
| D-2612-ADCF | [Arc02 D01](../project12-language-workflow-hardening/arc02-dependency-config-and-native-setup/ledger.md) | routed; explicit add/config boundary, wider maintenance lifecycle stays owned there |
| D-2612-NAPI | [Arc02 D02](../project12-language-workflow-hardening/arc02-dependency-config-and-native-setup/ledger.md) | routed; setup/guidance design gap, no adopted general doctor or runtime bug claim |
| D-2612-DIST | [Arc03 S01](../project12-language-workflow-hardening/arc03-portable-staging/ledger.md) | routed; root runtime mappings and explicit package/app staging contract |
| D-2612-PTST | [Arc04 R01](../project12-language-workflow-hardening/arc04-verified-adopter-recipes/ledger.md) | routed; verify actual provider tests/support before choosing a pin |
| D-2612-HDRS | [Arc04 R02](../project12-language-workflow-hardening/arc04-verified-adopter-recipes/ledger.md) | routed; literal HTTP names, intended keyword mapping unchanged |
| D-2612-BDIR | [Arc04 R03](../project12-language-workflow-hardening/arc04-verified-adopter-recipes/ledger.md) | routed; executable taught deployment recipe and P02 Arc16 coordination |
| D-2609-JSCF DX04 and retained value-match supplement | [Arc01 C01](../project12-language-workflow-hardening/arc01-compiler-control-and-references/ledger.md) | bounded abrupt-tail/fallback subset routed; broader discovery remains open with Project07 Arc03 |
| D-2609-UNUS DX05 supplement | [Arc01 C03](../project12-language-workflow-hardening/arc01-compiler-control-and-references/ledger.md) | member receiver subset routed; wider research references remain open with Project07 Arc03 |

Mycelium Project07 retains the app and Chapter39, Project06 the renderer.
Project02 Arc16 receives paired Book results without reopening historical
edition acceptance. No source correction has been made by this routing.

### `D-2612-PIMP` — ordinary dist drops package-local Deno imports

- **What:** a package-local alias to a staged helper disappears from the
  generated Deno config. Dist exits0; entry fails resolving local-helper, while
  the relative-import control prints42, including after whole-dist relocation.
- **Where:** source `release/0.6.x` at
  `c12e0da7373079be16b7f06a6cf45687a486242c`,
  `crates/lykn-cli/src/dist.rs:1214-1221,1946-1947,2079-2086`;
  [reproducer](../project12-language-workflow-hardening/artifacts/repros/staging/packages/local-map/deno.json),
  [audited cause and receipts](../project12-language-workflow-hardening/artifacts/assessment-and-design.md#d-2612-pimp--ordinary-staged-packages-lose-their-own-import-map).
- **How found:** `audit`, followed by minimal native CLI/relocation replay.
- **Guess:** High; a successfully staged alias-based package cannot run.
- **Kind:** `bug` · **Status:** `routed`.
- **Owner:** [Project12 Arc03 S02](../project12-language-workflow-hardening/arc03-portable-staging/ledger.md),
  with paired Lykn Book delivery. Distinct from root-only DX02; no external
  dependency/native addon required. Planner-attested, no repair or independent
  acceptance; public/later-release runtime applicability untested.

### `D-2612-NDEP` — npm prefix aliases become slash-suffixed dependency versions

- **What:** package imports containing bare/prefix npm:astring@1.9.0 and
  npm:astring@1.9.0/ generate dependencies as astring1.9.0/. The prefix row
  overwrites the correct bare dependency after both are parsed as versions.
- **Where:** same pinned source, `crates/lykn-cli/src/config.rs:470-476` and
  `crates/lykn-cli/src/dist.rs:1969-1973`;
  [reproducer](../project12-language-workflow-hardening/artifacts/repros/staging/packages/local-map/deno.json),
  [cause/actual artifact observation](../project12-language-workflow-hardening/artifacts/assessment-and-design.md#d-2612-ndep--npm-prefix-aliases-overwrite-the-dependency-with-a-slash-version).
- **How found:** `audit`, followed by actual native staging/metadata inspection.
- **Guess:** High; generated consumer dependency identity/version is wrong.
- **Kind:** `bug` · **Status:** `routed`.
- **Owner:** [Project12 Arc03 S03](../project12-language-workflow-hardening/arc03-portable-staging/ledger.md),
  with paired Lykn Book delivery. No npm/Node execution, publication or measured
  registry rejection claimed. Planner-attested; independent repair verification
  and scoped/subpath/conflict controls remain required.

### `D-2612-NEXP` — npm metadata ignores non-mod and subpath exports

- **What:** a package declares default entry.js and ./helper exports. Deno
  exports and actual staged files preserve them; npm main/default is hardcoded
  to absent mod.js, and ./helper is omitted, while dist exits0.
- **Where:** same pinned source, `crates/lykn-cli/src/dist.rs:1976-1988`;
  [reproducer](../project12-language-workflow-hardening/artifacts/repros/staging/packages/local-map/deno.json),
  [cause/actual manifest and file observation](../project12-language-workflow-hardening/artifacts/assessment-and-design.md#d-2612-nexp--npm-exports-advertise-modjs-regardless-of-declared-entrypoints).
- **How found:** `audit`, followed by actual native staging/metadata inspection.
- **Guess:** High; advertised default entry is absent and public subpaths lost.
- **Kind:** `bug` · **Status:** `routed`.
- **Owner:** [Project12 Arc03 S04](../project12-language-workflow-hardening/arc03-portable-staging/ledger.md),
  with paired Lykn Book delivery. No npm install/publish claimed; nested files
  admission is a required follow-up boundary check, not another observed bug.
  Planner-attested; later branches/runtime package-consumer proof remain open.

### 2026-12-17 bounded Arc03 repair disposition

This dated disposition supersedes the historical open/unassigned/routed state
of D-2612-DIST, D-2612-PIMP, D-2612-NDEP and D-2612-NEXP above within the
adopted [Project12 Arc03 contract](../project12-language-workflow-hardening/arc03-portable-staging/arc-plan.md).
All four child slices independently close10/10 with paired Book and actual
normal source/Book/planning publication. Source final
`4bd75e45b7dea4abb7a06ebde0183b8b158ac8c7`, Book
`51ae10d9b8454d318ef01663be4bca8c68844326`; source50168897141 all6 jobs and
Book50168910927 Pages/latest are successful. Earlier intake text/pins remain
history, not a claim of current failure.

| ID | Bounded repaired result / independent receiving proof |
| --- | --- |
| D-2612-DIST | Raw owning root externals/registered live local edges and explicit nodeModulesDir survive whole-workspace relocation; original native workflow35 and exact denied/scoped FFI controls pass |
| D-2612-PIMP | Member-relative exact/prefix maps and precedence survive; retained root7/member42 and generator controls execute from unchanged relocated output |
| D-2612-NDEP | One typed fallible normalizer preserves exact identity/version, coalesces equal bare/prefix/subpath requests and rejects conflicts; real generated app dependency is astring1.9.0 |
| D-2612-NEXP | Current owned source exports normalize into Deno/npm metadata; actual literal-only admitted consumer prints42/7, denies shipped private.js and rejects omitted public target through the same oracle |

[Fresh assembled proof and limits](../project12-language-workflow-hardening/arc03-portable-staging/artifacts/independent-composition.md)
are distinct from child pointers; final fresh actual arc close/retrospective/
planning-receipt assessment ACCEPTS published e11198fd. This is warm macOS ARM64/Deno2.9.6 evidence,
not npm pack/publish, registry readiness, crossplatform/native deployment or
general transaction/write-safety proof. Two local conditional npm bodies are
unrun; earlier prohibited launches remain rejected history. Plugin/macro
boundaries remain protected. P07 UNUS/JSCF, P08 AD-SP01/CLI-04/EC-01/RD-01 and
Arc04 PTST/HDRS/BDIR retain their actual open owners/re-entry; no wider repair
or Arc04 assignment follows.

### Scoped audit trend delta

Within the explicitly bounded intake/audit population: original seven new IDs
plus three audit-origin bug IDs now have concrete destinations; the two existing
IDs retain supplementary bounded routes and their broader open populations.
This adds three audit-origin findings, no traps and no new systemic ID. All
three expose successful staging without equivalent consumer metadata/behavior;
the existing Z5KN/3VXM structural observations remain relevant. The historical
2026-07-25 whole-register census is not recomputed or relabelled current by
this super-tight audit. No broader-register audit or defect-free claim follows.

## Project12 Arc01 bounded repair follow-through — 2026-12-16

Source release/0.6.x c1b83f6447b218b747432f16ab1e0fb44c5e91d0 and paired
Book main8fa1a55dc674a17c0eeb6069ce3cb2b8faed0199 are normally pushed/read
back with successful exact-SHA source CI and Pages/latest EPUB. All three
slice ledgers close10/10; fresh independent technical arc composition passes.
Final assembled arc verification remains separate. These are reproduced bounded
repair dispositions, not a new register-wide triage or census.

- D-2612-TGRD/DX03 is repaired for the original non-tail try guard and mapped
  statement/result/catch/finally roles, with both outcomes/effects once and
  genuine consumed no-else rejection retained. [S02 verification](../project12-language-workflow-hardening/arc01-compiler-control-and-references/slice02-try-guard-roles/cdc-verification.md)
  records the exact native/public/cold and Book proof.
- D-2609-JSCF/DX04 typed abrupt-tail and throwing value-match fallback subset is
  repaired, preserving actual Error identity, effects, normal contracts and
  maintained routes. [S01 verification](../project12-language-workflow-hardening/arc01-compiler-control-and-references/slice01-abrupt-tail-completion/cdc-verification.md)
  retains the original/rebased paired receipts. Wider constructor/control
  populations remain open under existing Project07 Arc03 ownership.
- D-2609-UNUS/DX05 supported member/get/standalone receiver subset is repaired,
  with property/key/shadow/namespace negatives and accurate paired teaching.
  [S03 verification](../project12-language-workflow-hardening/arc01-compiler-control-and-references/slice03-member-reference-diagnostics/cdc-verification.md)
  distinguishes native diagnostic proof from public runtime parity. Wider
  transformed/research reference populations remain open. Both CDC contexts
  independently reproduce UNUS-IF-01 before/after: the member initializer warning
  disappears at c1b, but display-name2:1 inside top-level structural if remains.
  [Concrete receiving row](../project07-core-library-research/arc03-findings-and-integration/ledger.md#dated-receiving-queue--2026-12-16)
  stays open with its unchanged bounded source/Book assignment trigger.

No historical discovery row/ID is deleted or globally closed by these subset
repairs. No generic walker, ADT/reader, dependency/stager, application/Chapter39
or later-release applicability claim is made. Historical late reading and the
explicitly accepted loss of rejected initial rendered formats remain disclosed;
their disposition does not waive current technical, Book or delivery gates.

## Arc02 incidental add-editor receiving note — 2026-12-17

### `D-2612-ACSP` — compact project imports are corrupted by the text splicer

- **What:** valid one-line project.json is accepted, then adding an import
  repeats the non-whitespace prefix before imports inside the object, producing
  invalid JSON. This precedes and is independent of the ambient Deno config bug.
- **Where:** sourcec1b83f64 crates/lykn-cli/src/add.rs splice_imports/render_imports;
  [exact executed input/output and source cause](../project12-language-workflow-hardening/arc02-dependency-config-and-native-setup/slice01-owning-project-resolution/artifacts/baseline-and-residual.md#p08-ad-sp01--d-2612-acsp-receiving-witness).
- **How found:** `probe`, incidentally during Arc02 author baseline controls.
- **Guess:** Medium project-manifest integrity impact. **Kind:** `bug`.
- **Status:** `routed` to the committed [P08 AD-SP01 receiving row](../project08-maintenance/slice01-dependency-add-reconciliation/ledger.md#dated-receiving-queue--2026-12-17)
  under existing AD-02/03, with exact witness and bounded source/Book assignment
  re-entry trigger. No new broad audit, rollback policy or immediate repair
  assignment is inferred. P12 S01 retains the residual explicitly while fixing
  owning configuration and preserving its unrelated-file/settings controls.

## Arc02 hosted gate receiving note — 2026-12-17

### `D-2612-KRAC` — kernel-only test siblings share destructively cleaned output

- **What:** existing parallel kernel-only integration controls use the same
  cwd/default output; each actual Lykn invocation removes/recreates that tree.
  Hosted publishing failed the classification assertion with an output-parent
  creation ENOENT, while the sibling and all7 new add controls passed.
- **Where:** sourcec0b5acde `crates/lykn-cli/tests/lyk_runner_kernel_only.rs`,
  shared cwd and assertion43; native `command_host/native/test.rs` cleanup421–427
  and parent creation461–467. Both files are unchanged from pre-Arc02c1b.
- **How found:** `cdc-review`, actual CI50004838050/job154139645552.
- **Guess:** Medium validation reliability impact. **Kind:** `bug`.
- **Status:** `routed` to [P08 CLI-04 receiving/reentry](../project08-maintenance/arc03-cli-cleanup/arc-plan.md#dated-receiving-queue--2026-12-17)
  and its explicit open ledger row. Three unchanged default-parallel local
  reruns passed2/2; local failure was not reproduced. One unchanged failed-job
  retry is separate evidence, not a repair. No assertion/grant/gate weakening
  or runner redesign is authorized by this receiving note.

## Arc02 native tutorial UNUS receiving note — 2026-12-17

Existing D-2609-UNUS retains a distinct concrete [P07 UNUS-CALL-01 receiver](../project07-core-library-research/arc03-findings-and-integration/ledger.md#dated-receiving-queue--2026-12-17):
complete native tutorial helper assert-person has real calls inside both typed
async create/reopen bodies, yet standalone compilation warns unused4:7. The
preserved c1b preflight log already contains this warning; current124945c1
logs/native runtime preserve calls and passing assertions. [Exact witness](../project12-language-workflow-hardening/arc02-dependency-config-and-native-setup/slice02-native-setup-guidance/artifacts/native-assert-person-reference.lykn)
is unchanged from the committed Mycelium10ea program. This is direct retained
evidence, not a new warning audit, global cause claim or Arc02 compiler repair.
The open receiving row has explicit bounded source/Book reentry and negatives;
do not suppress/rename a used helper or close wider UNUS by native success.

## Arc04 Slice 11 direct-call baseline discovery — 2026-12-17

### `D-2612-MRPT` — repeated public compilation retains local macro names

- **What:** The default public Source and browser compiler entrypoints accept
  each of two source units independently. Compile both in a single process
  and the second fails with `duplicate macro definition: 'd03-construct'`
  because both declare that name. Retrying the first also fails in the same
  process. A macro-free success/recovery control passes.
- **Where:** Compiler task commit `c8a04caa`, based on `release/0.6.x`
  `124945c1`. Both routes invoke `registerMacroForm` in
  `packages/lang/expander-core.js:622`, which tests the shared `macroEnv`
  before definition. [Real replay and limits](../project03-language-evolution/arc04-qualified-adts/slice11-local-qualified-nominal-activation/artifacts/d03-baseline-controls.md).
- **How found:** `probe`, isolating qualified-case owner state across public
  compilation requests.
- **Guess:** Medium for long-lived public compiler users compiling independent
  units with overlapping local macro names.
- **Kind:** `bug` · **Status:** `open`.
- **Owner:** Unassigned public expander/session lifecycle work. Establish the
  compiler entrypoint lifecycle contract before repair. Slice 11 keeps using
  a fresh process for the macro occurrence witness and macro-free inputs
  for same-process owner-context recovery.
- **Contract note:** The
  [accepted S01 design](../project03-language-evolution/arc04-qualified-adts/slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md)
  already distinguishes the explicit `resetMacros` API from automatic
  isolation. This replay adds concrete public and browser observations.
  It is a documented integration limitation and a potential maintenance
  follow-up, not a new S11 acceptance condition.

## Portable staging composition cache discovery — 2026-12-17

### `D-2612-ECAC` — same-version embedded compiler bytes can stay stale

- **What:** Current d91e3ba6 native check succeeds but an isolated copy of an
  earlier extracted compiler retains old JavaScript when version and metadata
  match; fresh empty XDG extracts current bytes instead.
- **Where:** `crates/lykn-lang/src/expander/embedded.rs:17–65`, readiness checks
  version plus deno.json/lock, with no JavaScript content comparison.
- **How found:** `cdc-review`, S01 mechanical composition after incoming
  same-version grouped-mutation compiler changes.
- **Guess:** Medium cache coherence impact; no additional functional failure
  demonstrated. **Kind:** `bug`.
- **Status:** `routed` to [committed P08 EC-01 receiver](../project08-maintenance/ledger.md#dated-receiving-queue--2026-12-17).
- **Owner/re-entry:** P08 maintenance MP-03/04 before same-version embedded
  payload or CLI cache-lifecycle changes; [exact hashes, commands and limits](../project12-language-workflow-hardening/arc03-portable-staging/slice01-root-runtime-imports/artifacts/embedded-cache-residual.md).
  P12 current proof uses empty attempt-owned materialization caches, distinct
  from warm Deno/npm package caches. No Arc03 compiler/cache repair is inferred.

## S02 public error-doc validation receiving note — 2026-12-17

`D-2612-RDLK` records three observed Rustdoc warnings, not runtime failure:
config.rs226 literal HOST[:PORT] and two main.rs206 pkg[@version] spans are
parsed as broken links. Cargo doc at90c exits0; new build_dist error links
resolve. Those files are unchanged across the doc-only4e→90 correction; no
pre-arc executable baseline or broad link audit was performed. **Kind:** doc
gap, **Guess:** Low, **Status:** routed to the actual open [P08 RD-01 receiver](../project08-maintenance/ledger.md#dated-receiving-queue--2026-12-17).
Re-enter when editing these comments or enforcing Rustdoc warnings; exact raw
log and scoped correction proof are linked there. No unrelated cleanup or
source/Book acceptance waiver follows.

## Arc03 retained helper reference witness — 2026-12-17

D-2609-UNUS wider ownership receives exact [P07 UNUS-CALL-02](../project07-core-library-research/arc03-findings-and-integration/ledger.md#dated-receiving-queue--2026-12-17):
the unchanged tracked literal-payload helper reports require-public-target18:7
unused despite actual top-level conditional/for-of calls. Immutable8510 pre-S04
and currentaf/f2a6 logs agree; actual copy/negative controls execute those calls.
This is a direct retained witness, not a new warning survey or an asserted
typed/async subclass diagnosis. A3-04 remains open; its concrete reentry requires
this exact input/lexical negatives and a bounded source/Book assignment before
any wider repair claim. P12 keeps calls/assertions and its current proof; no
suppression, Book-runtime change or broader compiler work is authorized here.

## D-2612-QLTM — native statement let can select the wrong qualified arm

2026-12-19 · **Kind** bug · **Guess** high, silent incorrect result ·
**How found** CDC review and independent release probes · **Status** fixed locally, integration pending.
At lang release/0.6.x 746202ca a statement-position surface let containing
a complete qualified match on Beta prints the Alpha result in both native
modes when another use activates the namespace. A wildcard also loses.
Without the outer use the namespace can be absent. Strict Public selects
correctly. See the [pinned inputs and replay](../project03-language-evolution/arc10-adt-subject-evidence/slice01-evidence-model-and-census/artifacts/statement-let.md).
Project03 Arc10 AE-02 must resolve this prerequisite before accepting
scoped transfer. Project11 parametric tests must distinguish wrong dispatch
from missing static evidence. No claim of a general let failure.

2026-12-19 · Operator approved a focused prerequisite in
[Project03 Arc10 S01a](../project03-language-evolution/arc10-adt-subject-evidence/slice01a-statement-let-dispatch/slice-plan.md),
committed at 656d8e02. QL-01 through QL-05 own the repair and independent
runtime evidence. Preserve S01 and the expanded evidence boundary for S02.

2026-12-19 · [Independent review and local close](../project03-language-evolution/arc10-adt-subject-evidence/slice01a-statement-let-dispatch/closing-report.md)
at compiler `4c39dd12` and Book `948f2436`. Qualified dispatch, payloads,
wildcard and checked annotation owners now pass. The original release
still requires integration. Value-flow exhaustiveness remains with AE-02.

## D-2612-QKEY — literal keyword in a quasiquoted object

2026-12-26. [Arc22 S02](../project03-language-evolution/arc22-required-constructors/slice02-modules-and-generation/slice-plan.md)
preserves keyword nodes during macro compilation at task revision
`2400fa8b`. The original object witness, syntax argument and a typed
function header ran on all four routes. The typed header previously
compiled to free names on native and failed during expansion on Public.
Verified locally, pending integration.

2026-12-20. [Arc11](../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/arc-plan.md)
also observes a function-header example on `c2fdff16`. A quasiquoted
`(func f :args () :returns (:Reading :number) :body 1)` emits ordinary
identifiers for the clause names in native output. Public reports an
unexpected undefined node. Passing the complete source form as a macro
argument preserves its syntax. Track this alongside the object witness.
The common cause still needs confirmation.

2026-12-20 · **Kind** macro and diagnostic gap · **How found** CDC review
of Project03 Arc10 S02 shared-span controls, minimized independently ·
**Guess** medium, pre-existing behaviour with a working alternative · **Status** open.

On private lang 4c39dd12, run `lykn check` then `lykn compile` on this file.

```lisp
(macro make-box () `(obj :count 1))
(console:log (make-box))
```

Check accepts it. Native compile in both modes reports
`0:0: error: obj: expected keyword at position 0`. Strict Public reports
an expected keyword at the same position. A direct object works. Passing
the keyword as syntax works in both compilers and prints `{ count: 1 }`.

```lisp
(macro make-box (key) `(obj ,key 1))
(console:log (make-box :count))
```

Determine whether this needs keyword preservation during expansion, an
earlier diagnostic or a documented restriction. Earlier
[Arc04 observations](../project03-language-evolution/arc04-qualified-adts/slice11-local-qualified-nominal-activation/artifacts/d07-independent-preflight.md)
mention literal type keywords. No ADT is needed to reproduce this example.
Keep it separate from Arc10 and use a runnable macro for the binding test.

## D-2612-MIXZ — bare singleton reference beside a qualified pattern

2026-12-20 · Open · Project03 Arc04 qualified activation follow-up.
Found while isolating the Arc10 singleton control on the repaired private
compiler `4c39dd12`. This needs a separate mixed-layout diagnostic or
compatibility decision. Keep the legacy and qualified controls distinct.

```lisp
(type Reading (Value :number amount) Missing)
(bind x Missing)
(console:log (match x (Reading:Missing 23)))
```

Native check accepts. Native ordinary and stripped, strict Public and the
browser entry all emit code that raises `ReferenceError: Missing is not
defined` on line 2 of the source when run with Deno 2.9.6. The qualified
namespace exists in native output, but there is no bare singleton binding.
Changing the pattern to `(Missing 23)` in this otherwise legacy module
prints 23 on all four paths. Using `Reading:Missing` consistently also
works. This local declaration distinguishes it from D-2612-SOME. Check
ordinary lexical shadows, mixed fielded cases and the existing case-export
policy before deciding whether to reject an unresolved reference.

## D-2612-LTHR — statement throw in a let initializer

2026-12-20 · Open · Project03 Arc07 scoped let follow-up, both emitters.
Reproduced on the Arc10 S03 private predecessor `1cd0abf8` during the
S04 abrupt branch review. No ADT is needed.

```lisp
(if false
  (let (stopped (throw (new Error "abort"))) stopped))
```

Both native compile modes and strict Public accept the source and emit
`const let_init__gensym0 = throw new Error("abort");` on line 2.
Deno 2.9.6 reports `SyntaxError: Expression expected` before the false
condition can protect the branch. Choose between a source diagnostic
and supported expression lowering. Test selected and skipped branches,
exceptions and evaluation order in both compilers. This is separate from
the supported statement throw in a conditional branch body in Arc10.

## D-2612-RSET — native accepts a non-symbol reset! target

2026-12-20 · Open · Project03 binding semantics (Arc05 follow-up).
Found by Arc10 S05 independent review. Reproduced without ADTs on the
private S04 predecessor `a38dcf43`.

```lisp
(bind holder (cell 0))
(reset! (do (console:log "target") holder) 7)
(console:log (express holder))
```

Strict Public rejects the first argument with `reset!: first argument
must be a symbol`. Native check and both compile modes accept it, but
the emitted `["value"] = 7;` is a separate invalid assignment. Deno
2.9.6 reports `SyntaxError: Invalid destructuring assignment target`
at 6:2. Align native validation with the supported symbol grammar or
decide explicitly to support expression targets in both compilers.
Retain positive tests for normal cell variables and effectful values.
Arc10 covers escape through storage using a named cell.

## D-2612-MVAL — native mutation expressions inherit statement context

2026-12-20 · Open and blocking Project03 Arc10 S05.
[Diagnosis, receipts and proposed prerequisite](../project03-language-evolution/arc10-adt-subject-evidence/slice05-mutation-and-escape/dispatch-gate.md).
The normal symbol-target form `(reset! holder (if true 1 null))`
produces invalid JavaScript in both native modes. Strict Public runs
correctly. Reproduced on S04 and the S05 draft. Value positions in
`set!`, `set-symbol!` and `swap!` share the failure. Both grouped
mutation controls run correctly. Hold new escape decisions until this
has a verified repair. Keep D-2612-RSET and D-2612-LTHR separate.

2026-12-20 · [Resolved locally by S04a](../project03-language-evolution/arc10-adt-subject-evidence/slice04a-mutation-value-emission/closing-report.md)
on compiler `e699e8ee`. The 42 cross-route outcomes, 69 mutation
challenges and isolated composition with the held S05 change all pass.
The original witness prints 17 then 41. Delivery remains separate.

## D-2612-RLST — list-shaped function returns lose their annotation

2026-12-21 · [Resolved on release/0.6.x](../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/artifacts/promotion-receipt.md)
at `ee48ef22`. [Return-slot verification](../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/slice01-list-return-diagnostics/closing-report.md).
Original evidence follows.

2026-12-20 · Probe · Kind: trap · Severity guess: high for migration.
Status: routed to [Project11 Arc04 PA-01/03/04](../project11-adt-research/arc04-local-parametric-adts/ledger.md)
for the Project03 receiving compiler scope. [Inputs and observations](../project11-adt-research/arc03-parametric-type-contract/slice02-type-constructors-and-parameters/artifacts/release-controls.md).

At `c2fdff16`, a non-keyword return annotation is ignored by native
`classifier/forms.rs:2790` with a compatibility test at line 5458.
Public `packages/lang/classifier.js:1180` takes the list and builds
a fallback check for an undefined type name. Both accept a foreign tag
where the active named owner rejects it. This concerns unsupported
syntax that a proposed application form would occupy. It does not
establish a defect in a valid generic program. Require an explicit
migration policy and test the negative controls before changing it.

## D-2612-FHED — list-shaped function names panic in the native binder

2026-12-21 · [Resolved on release/0.6.x](../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/artifacts/promotion-receipt.md)
at `ee48ef22`. [Function-head verification](../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/slice02-function-head-diagnostics/closing-report.md).
Original evidence follows.

2026-12-20 · Probe · Kind: bug · Severity guess: medium now, high for
callable syntax migration. Status: routed to
[Project11 Arc05 PG-01/05](../project11-adt-research/arc05-parametric-callables-and-modules/ledger.md)
for the Project03 compiler intake. On `c2fdff16` change just `f` to
`(f A)` in an uncalled numeric function. Native check and both compiles
exit 101 at `crates/lykn-lang/src/binding.rs:207`. Public rejects the
function name. [Minimal pair and route evidence](../project11-adt-research/arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/release-controls.md).
Require a diagnostic for malformed heads independent of the eventual
generic syntax choice. No current generic support is implied.

## D-2612-FATM — an atom can emit an invalid JavaScript function name

2026-12-20 · Probe · Kind bug · Severity guess medium · Status open.
At `c2fdff16`, `(func || :args () :body 1)` compiles successfully to
`function ||()`. Deno 2.9.6 rejects the emitted module at 1:10 with
`SyntaxError: Expected ident`. Reproduced during the
[L0b census](../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/slice02-function-head-diagnostics/slice-plan.md).
This is an atom and reaches emission without the non-atom binder panic.
Scope identifier legality after name conversion separately, including
supported operator spellings, escapes, reserved names and Public parity.
No change to accepted atom spellings in the non-atom repair.

## D-2612-FSCN — five unsupported Scan annotations in the Book audit tool

2026-12-20 · CDC review and probe · Kind gap · Severity guess low for
readers, medium for tool reuse · Status open. At Book main `262e1d3e`,
`tools/book-audit/fences.lykn` uses `:returns (Scan)` at lines 39, 46,
55, 60 and 67. This unverified tool predates the new diagnostics.
Release `c2fdff16` already rejects four parenthesized method receivers
before checking the returns. Review the complete module, including
parameters and constructors. Run the repaired reader on real Book
sources and preserve opening lines, tags, bodies and fence boundaries.
Keep this separate from the [L0a correction](../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/slice01-list-return-diagnostics/slice-plan.md).

## D-2612-IMFN — native emission reads an import list as a declaration

2026-12-20 · CDC review and probe · Kind bug · Severity guess medium · Status open.
At `c2fdff16`, `(import "./dependency.js" (func)) (console:log func)`
passes native check. Both native compilation modes report `func requires
at least a name` at the import list. Public and the browser compiler
execute against the [real export](../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/artifacts/independent/dependency.lykn)
and print 42. See `import-name` in the [release results](../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/artifacts/independent/roles-release.json).
Scope the emission traversal independently of validating function
declarations. Keep the import check valid. Include named imports,
aliases, re-exports and same-spelled calls when repairing emission.

## D-2612-FBRK — a bracketed loop binder reaches invalid JavaScript

2026-12-21 · Dogfooding · Kind bug · Severity guess medium · Status open.
On `ee48ef22` native `check` accepts
`(for-of [index expected] (items:entries) (console:log index expected))`
as one expression. Native compilation succeeds and writes
`for (const [index of expected]) {`. Real Deno 2.9.6 rejects it at 1:19.
An invalid binder should receive a source diagnostic. Review together
with D-2612-FATM when scoping identifier legality. The L1 replay uses
one ordinary binder and explicit indexing. It requires no new loop syntax.

## D-2612-GTHR — direct throw in a match guard emits invalid JavaScript

A direct `(throw ...)` in a match guard compiles on promoted
`release/0.6.x` at `b6f4a512`. The emitted `if (throw ...)` fails
JavaScript parsing, including when the match sits inside `try` and has
an unguarded fallback. The native CLI reproduced the compile and Deno
rejected the emitted expression. The Slice 02 CDC also reproduced the
invalid output through strict Public and the browser API.

- **How found** · probe during L3 Slice 02 guard verification, 2026-12-21.
- **Kind / guess / status** · bug / invalid output for a bounded guard
  placement / open.
- **Evidence** · [Lykn source](../project03-language-evolution/arc14-applied-adt-matching/slice02-nested-evidence-guards/artifacts/direct-throw-guard.lykn).
- **Disposition** · check match guard completion and expression placement
  in a separate compiler correctness slice. L3 Slice 02 uses a guard
  that calls a throwing function to test exception propagation.

### `D-2612-UMIN` — unary minus loses the sign of Infinity in Public and browser

The probe `(console:log (- Infinity))` prints `-Infinity` in native
output and `Infinity` through strict Public and browser on `5b895dcd`.
Strict Public already printed the positive value on `36da0b14`.
Constructing the negative number with `(Number "-Infinity")` preserves
its sign across the routes and isolates the Book's numeric guard.

- **How found** · CDC review of the Chapter 14 examples, 2026-12-22.
- **Kind / guess / status** · bug / silent numeric disagreement / open.
- **Evidence** · [independent observations](../project03-language-evolution/arc14-applied-adt-matching/slice03-producer-boundaries/artifacts/closure/independent/initial-review.md).
- **Disposition** · compare unary subtraction lowering with finite,
  infinite and signed-zero operands in separate compiler work.

### `D-2612-MCON` — an unrelated generic declaration changes conditional checking

Declare `(type Choice Good Bad)`, bind `recorded` to true and bind
`choice` to `(if recorded Choice:Good Choice:Bad)`. Strict Public
accepts the initializer on its own. Add an unrelated
`(type (Option T) (Some :T value) None)` and it rejects the same
initializer because the normal branches do not agree on one
constructor instance. Native accepts it. The Public difference
predates the match-result change, on both `36da0b14` and `5b895dcd`.

- **How found** · CDC review of the first §10.8 example, 2026-12-22.
- **Kind / guess / status** · bug / valid local programs become
  sensitive to an unrelated declaration / open.
- **Evidence** · [first fence](../project03-language-evolution/arc14-applied-adt-matching/slice03-producer-boundaries/artifacts/teaching-close/fences.log)
  and [independent isolation](../project03-language-evolution/arc14-applied-adt-matching/slice03-producer-boundaries/artifacts/closure/independent/final-review.md).
- **Disposition** · test monomorphic conditional producers with and
  without a generic family in native, strict Public and browser before
  changing the applied construction checker.

### `D-2612-BTAL` — a bare declaration ends an expression match arm

In a match used as a call argument, end the selected arm with
`(bind :number good grams)`. Native prints `undefined` and strict
Public emits `return const good = grams;;`, which fails to parse.
Both the monomorphic and generic versions reproduce on `5b895dcd`
and `9c5e45cf`. The working value-producing form is
`(do (bind :number good grams) good)`.

- **How found** · Arc14 typed-prefix regression tests, December 22, 2026.
- **Kind / status** · inherited expression lowering defect, open.
- **Evidence** · [before and after](../project03-language-evolution/arc14-applied-adt-matching/artifacts/typed-prefix/first-pass.tar.gz)
  under `before/` and `first/after/`. See `mono-tail.lykn`, `valid-tail.lykn`,
  their emitted modules and `*-runtime.log`.
- **Disposition** · settle the statement-only arm result across native,
  Public and browser lowering. Test valid JS or a deliberate diagnostic,
  including grouped declarations. Preserve the static error for an
  incompatible selected payload regardless of binding position.

### `D-2612-UGEN` — unused generic owners leak duplicate case names

On `release/0.6.x` at `64b8b2e8`, declare two unused parameterized
types with the same fielded case. Public and browser produce two flat
functions with that name. The ESM parser rejects the entire module.
Using both qualified cases hides the problem.

- **Where** · `packages/lang/surface-type-context.js`, activation of
  private declarations in the Project03 compiler and its embedded copy.
- **How found** · cdc-review and replay of a declaration-only case in
  Project11 Arc04 on December 22, 2026.
- **Guess** · high for affected consumers. Valid Source can prevent any
  of the program from running.
- **Kind / status** · bug, routed to [Arc04 correction 01](../project11-adt-research/arc04-local-parametric-adts/artifacts/acceptance/candidate.md).
  Task commit `7afe1df8` removes the inactive generic forms. Keep release
  integration separate. Free JS identifiers still require real bindings.

### `D-2612-UIMP` — an unused static import retains the receipt owner

- **Where** · Lykn `6f2774dd`, generated shop and receipt in the
  [current graph measurement](../project03-language-evolution/arc19-module-compatibility/slice02-costs-and-teaching/slice-plan.md).
- **How found** · probe on 2026-12-23. With Deno 2.9.6 a minified
  log-only entry was 24 bytes. An unused static import of sell produced
  808 bytes with the frozen receipt, retaining producer initialization.
- **Guess** · small for one example, relevant for micro deployments.
- **Kind / status** · gap, open for tree-shaking review. Compare an
  omitted import and an unused import with required initialization
  effects before considering any purity annotation.

### `D-2612-FRST` — workspace builds cannot select the frozen trial

- **Where** · Lykn `6f2774dd`, `lykn build` and the filesystem
  companion staging path, [M3 trial](../project03-language-evolution/arc19-module-compatibility/slice01-package-selection-and-composition/slice-plan.md).
- **How found** · dogfooding. The explicit single-owner producer option
  works in compile mode. The workspace build rejects that option. A
  manually staged frozen Role works through the filesystem macros.
- **Guess** · high before activation. A successful manual trial says
  nothing about a normal clean build selecting the same policy.
- **Kind / status** · gap, held-for-design. Integrate the chosen
  default across normal build and package paths. Test real workspaces
  and regenerated artifacts. No legacy distribution required.
- **2026-12-23** · [Arc20 rebuild](../project03-language-evolution/arc20-immutable-adt-default/slice02-rebuild-and-teaching/closing-report.md) resolved ordinary workspace selection privately at `438fdc2a`. No trial flag is required for the normal build. Release integration remains separate.

### `D-2612-OIMP` — a wrong imported owner exposes internal names

- **Where** · Lykn `6f2774dd`, Public and browser module entries in
  [M3](../project03-language-evolution/arc19-module-compatibility/slice01-package-selection-and-composition/slice-plan.md).
- **How found** · probe. Assigning Receipt to the separately imported
  Other fails with `expected '$importedOwner1', found '$importedOwner0'`.
- **Guess** · low for correctness, confusing for callers.
- **Kind / status** · polish, open. Use the actual local names and
  import paths in the diagnostic while retaining owner identity.

### `D-2612-MIXB` — mixed constructor spellings lose a bare binding

- **Where** · Public JS, reproduced at `9640eba2` during
  [Arc20 review](../project03-language-evolution/arc20-immutable-adt-default/slice01-construction-and-imports/closing-report.md).
- **How found** · compiling and executing
  `(type Box (Item :number value) Empty) (bind bare (Item 4) qualified (Box:Item 4)) (exports bare qualified)`
  raised `ReferenceError: Item is not defined`. Reproduce with the
  compiler packet's cdc/baseline-mixed.lykn against the M3 source.
- **Guess** · the qualified use selects a namespace while the bare use
  still asks JavaScript for a local constructor. Verify the language rule
  and enforce a coherent binding or a clear source diagnostic.
- **Kind / status** · compiler defect, open. Check both backends and
  singleton spellings. Retain the default outer freeze.

### `D-2612-UAWT` — bindings used in nested calls reported as unused

- **Where** · native `9640eba2` and `438fdc2a`, during the
  [distribution smoke test](../project03-language-evolution/arc20-immutable-adt-default/slice02-rebuild-and-teaching/closing-report.md).
- **How found** · both compilers warn that browser, lang and source
  are unused in lead/dist-smoke.lykn. Both emit identical JS that
  uses all three. Execution of both compiler entry points succeeds.
- **Guess** · inspect nested calls inside await when reducing the
  witness. The precise cause has not been isolated.
- **Kind / status** · diagnostic defect, open. Retain negative controls
  for genuinely unused names.

### `D-2612-EPID` — EPUB link targets lack heading IDs

- **Where** · Book main `d805d824`, [Arc20 promotion](../project03-language-evolution/arc20-immutable-adt-default/promotion.md).
- **How found** · compared generated HTML and packaged XHTML. Links
  to `#try-a-frozen-outer-reading` and
  `#a-frozen-case-crosses-a-module-boundary` have destinations in HTML.
  Both EPUB headings lack IDs in this build and in the earlier
  `4befccc` rolling asset. The ZIP and page XML parse successfully.
- **Guess** · check how the EPUB renderer handles heading IDs before
  changing lesson links. Confirm with a reader after repair.
- **Kind / status** · navigation defect, open. Keep a cross-chapter
  check against actual packaged XHTML alongside HTML links.
- **Arc05 update** · [Promotion](../project11-adt-research/arc05-parametric-callables-and-modules/promotion.md)
  confirms a third affected target, `#a-verified-helper`. The prior
  rolling EPUB and the Book `34fc767` local EPUB lack this ID. The
  existing HTML anchor works.

### `D-2612-TEXP` — native try initializer emits invalid JavaScript

- **Where** · compiler `438fdc2a` and private `c69dbae3`, Project11
  [Arc05 reader trial](../project11-adt-research/arc05-parametric-callables-and-modules/artifacts/acceptance/README.md).
- **How found** · binding `(try (fs:read-file :path path :mode :sync)
  (catch err null))` as raw produced `const raw = try {`. Compilation
  succeeded. Deno rejected the emitted program at line 176. The
  correction packet has lead/try-initializer.lykn and the separate
  compiler and Deno results under lead/try-initializer.
- **Next check** · reconcile with D-2607-F6PA and the control-flow
  contract before propagation work. Cover both an explicit diagnostic
  in unsupported positions and correct JS in admitted positions.
  The working trial uses explicit returns inside ordinary functions.
- **Kind / status** · code generation, open. This is ordinary `try`
  in a binding initializer. The proposed `try!` has separate semantics.

2026-12-23 · [Arc06 S01](../project11-adt-research/arc06-option-result-and-propagation/slice01-local-result-design/cdc-verification.md)
reproduced TEXP on c69dbae3 on native checked and stripped and Public
and browser checked. All four emitted invalid JavaScript. The same
trial reproduced D-2612-SOME separately. Both remain open.

### D-2612-IIFE — match initializer captures source return

- **Where** · c69dbae3, [S01 packet](../project11-adt-research/arc06-option-result-and-propagation/slice01-local-result-design/artifacts/README.md),
  cdc/fixtures/initializer.lykn and statement.lykn.
- **How found** · CDC review. When a value match is a binding initializer,
  a return from its Err branch exits a generated function. All four
  routes ran a downstream effect. Checked construction raised a TypeError.
  Stripped native nested the failure inside success. A statement guard
  returned the original Err and skipped the effect.
- **Guess** · high. Side effects can run on a failed operation.
- **Kind / status** · bug, open. Project03 R2. Preserve actual callback
  boundaries and apply the source return through generated expressions.

### D-2612-RETN — early returns bypass return and postcondition checks

- **Where** · c69dbae3, same S01 packet, cdc/fixtures/contracts.lykn,
  contracts-positive.lykn and return-type.lykn.
- **How found** · CDC review. A checked function returning early accepted
  a string under :number and a negative number under a positive postcondition.
  A value tail ran the postcondition and rejected the negative control.
- **Guess** · high. A checked interface can report false success.
- **Kind / status** · systemic, open. Project03 R2. Verify all normal
  exits exactly once after applicable cleanup and retain stripped effects.

### D-2612-TAIL — explicit typed tail return emits invalid JavaScript

- **Where** · c69dbae3, same S01 packet, lead/tail.lykn line 1 versus
  lead/value.lykn, retained outputs in lead/tail.json.
- **How found** · dogfooding and independent probes. All four routes
  compiled a numeric function ending in (return 42). Native checked
  and both checked JS routes emitted an assignment from return.
  Native stripped emitted return return. Deno rejected all four.
  A plain value tail printed 42 on each.
- **Guess** · high. Valid-looking code fails after successful compilation.
- **Kind / status** · bug, open. Project03 R2. Distinguish value tails
  from already completed paths before constructing return checks.

### D-2612-FSIG — callable guard cannot prove a stored signature

- **Where** · c69dbae3, [Project21 stored function probes](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/stored-signatures.md).
  See incorrect-broad.lykn and host-existing.lykn alongside broad-valid.lykn.
- **How found** · probe. Both native modes accept a string-producing
  function as number-to-number and print a string. Public and browser
  reject the binding form even for a valid lambda.
- **Guess** · high. A precise promise can fail silently in checked code.
- **Kind / status** · bug, resolved within Project21 RF-02 on the task branch at 72d9a31c.
  Keep broad guards and exact stored evidence distinct. Test diagnostics
  at the binding, alias and call. Preserve existing generic specialization.
- **Progress** · [S02b](../project21-functional-composition/arc01-reusable-typed-functions/slice02b-local-stored-signatures/closing-report.md)
  verifies local signatures and ordinary results. The
  [parent review](../project21-functional-composition/arc01-reusable-typed-functions/slice02-stored-function-signatures/closing-report.md)
  closes the remaining module obligation after D-2612-MCAL verification.

### D-2612-EMCF — stale compiler after a same-version rebuild

- **What** · The CLI can embed a stale source mirror and can then reuse
  a stale extracted compiler even after the mirror is corrected.
- **Where** · At c69dbae3, crates/lykn-lang/src/expander/embedded.rs
  keys the cache by version and tests config and lock bytes.
- **How found** · probe. [Two-build reproduction](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/embedded-compiler-freshness.md).
- **Guess** · high. Macro behavior can depend on which CLI ran first.
- **Kind / status** · systemic, routed to Project21 Arc01 S02c, independent
  of the callback change. Preserve standalone Cargo packaging.
- **Disposition** · CLOSED in [S02c](../project21-functional-composition/arc01-reusable-typed-functions/slice02c-compiler-freshness/closing-report.md).
  Release 0.6.x fast-forwarded to 9c69bcb9, with the same tip confirmed on GitHub.

### D-2612-BK29 — Book fence depends on the surrounding compiler project

- **Where** · Book 34fc767, `src/part6/chapter29/7-running-tests.md` line 20.
  The first block imports the generated provider's testing macros.
- **How found** · probe during Project21 Arc01 LS-06 with d1c82ab8.
  At the standalone Book root, `lykn test --docs src --fence lisp` passed
  543 of 544 and failed to resolve `testing`. From the built compiler
  root with the same absolute documentation tree, all 544 passed. The
  generated project's test file matches the block byte for byte. Its
  build, four tests and dist all pass. The docs runner from that child
  also needs the compiler's `astring` mapping.
- **Guess** · moderate. The canonical Book check changes with checkout
  location. The generated example itself works.
- **Kind / status** · gap, open. Book tooling follow-up after Project02
  Arc16. Provide reproducible standalone fence resolution and retain the
  generated project test. Keep the closed edition review intact.

### D-2612-EXBR — exact local callback assigned to bare :function

- **Where** · Project21 Arc01 LS-06, d1c82ab8. See
  `export/target/p21-lead/lesson/inputs/widen-only.lykn` in the
  [lesson evidence](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/ls06-composition.tar.gz).
- **How found** · cdc-review. After an exact number-to-number local
  `add-two`, native check and both compiles reject
  `(bind :function saved add-two)` at the assignment with a constructor
  payload diagnostic. Public and browser accept it and print 42. An
  unannotated alias and an explicitly `:any` alias execute on all four.
  Adding a later attempt to recover the signature makes all routes
  reject, concealing the earlier difference in admission.
- **Guess** · moderate. Portable code can use the ordinary alias. The
  mismatch is visible even without trying to recover a precise type.
- **Kind / status** · gap, open. Settle explicit widening separately from
  stored signature soundness. Preserve rejection of unsupported narrowing.

### D-2612-MCAL — exact calls escape checking in module expressions

- **Where** · d1c82ab8, native parametric construction and Public/browser
  module initializers. [Reproducer and assignment](../project21-functional-composition/arc01-reusable-typed-functions/slice02e-module-stored-calls/slice-plan.md).
- **How found** · probe during LS-06. Removing a surrounding host call
  exposes a missed native argument check. A selected invalid call throws
  only with assertions. In a module binding all compilers miss the skipped
  invalid call. Independent review and a 25-source comparison isolate the
  differences from the ordinary-function and host-argument controls.
- **Guess** · high. A type error can disappear under assertion stripping.
- **Kind / status** · bug, resolved on the task branch at 72d9a31c.
  [S02e verification](../project21-functional-composition/arc01-reusable-typed-functions/slice02e-module-stored-calls/cdc-verification.md)
  resolves the ST-02 hold. Release integration is separate.

### D-2612-QVAL — explicit quote in a module initializer

- **Where** · Project21 Arc01 S02e. See `edges/inputs/quoted.lykn` in
  the [first freeze](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/s02e-match-hold.tar.gz)
  under `final/export/target/p21-lead`.
- **How found** · cdc-review. An initializer `(quote (step "tea"))`
  must not check the enclosed call as executable. After correcting
  that native admission error, all four routes emit a call to
  `quote` and fail with `ReferenceError: quote is not defined`.
  The JS routes already emitted exactly this program on the baseline.
- **Guess** · moderate. A valid compile is insufficient evidence of
  usable quoted data. Establish the intended source contract outside
  macro expansion and check both compilers at runtime.
- **Kind / status** · gap, open. Decide between supporting the value
  and diagnosing unsupported usage. Keep the stored-call exclusion.

### D-2612-GRPF — grouped scalar evidence in a module binding

- **Where** · 48c6660e, Project21 Arc01 S02e
  [order controls](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/s02e-baseline.md).
- **How found** · probe. Given an exact number-to-number `step` that
  adds two, `(bind x 40 answer (? false 42 (step x)))` followed by
  `(console:log answer)` prints 42 in native checked and stripped.
  Public and browser cannot prove the type of `x` at this call.
- **Guess** · moderate. An earlier scalar in the same binding group
  may lose evidence that survives across two separate bindings.
- **Kind / status** · gap, open. Review sequential fact installation
  separately and preserve shadowing and invalidation controls.

### D-2612-UORD — unstable native unused-binding warning order

- **Where** · Project21 Arc01 release replay at 72d9a31c on
  `release/0.6.x`. See the [release receipt](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/release-72d9a31c.md).
- **How found** · probe. Compiling the same `contrast/inputs/incoming.lykn`
  three times with the same native binary gave step/x, x/step, step/x
  warning order and byte-identical JavaScript. Seven of 2,112 release
  comparisons differed only in two complete unused-warning blocks.
- **Guess** · high. In `crates/lykn-lang/src/analysis/scope.rs` both
  scope exit and finalization visit `HashMap` values in iteration order.
- **Kind / status** · reproducibility gap, open. Consider source ordering
  within each unused-warning group. Preserve diagnostic text, locations,
  multiplicity and the relative order of errors. No gate was changed.

### D-2612-FXCT — factory construction effects differ across compilers

- **Where** · Project21 Arc01 S03 at 6e5a5513.
  See the [composition replay](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/s03-composition.md).
- **How found** · In `compose/inputs/returned.lykn`, a second ordinary
  factory returns the result of a direct call to the proved first factory.
  Native checked and stripped print 42. Public and browser reject the
  call as opaque. In `lifetime/inputs/call-once.lykn`, updating an external
  counter in the factory body prints 42, 5 and 1 on native and encounters
  the mutable-operation restriction on the other two routes.
- **Guess** · moderate. Distinguish effects during construction, effects
  deferred until invocation and mutations that invalidate retained evidence.
  Moving the counter to a factory argument proves single evaluation on all
  four routes without requiring general effect analysis.
- **Kind / status** · open composition boundary. Check the explicit S04
  composer against both examples before promising wrapper support. Preserve
  the negative controls for mutable captures and opaque calls.

### D-2612-THAR — a stripped conditional throw becomes an invalid arrow body

- **Where** · Lykn 6e5a5513, native stripped output. See
  [Project21 S04 inputs](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/s04-baseline.md)
  and the captured `use/inputs/ternary.lykn` under `base/export/target/p21-lead`.
- **How found** · A stage raising the original error failed to parse.
  Removing composition entirely still shows the problem. A lambda
  `(fn (:number n) (? (= n 0) (throw cause) (+ n 1)))` produces
  `n => if (...)` without a block after stripping. Native checked,
  Public and browser catch the identical cause, then return 4 for 3.
- **Guess** · high. The compiler accepts a program and writes invalid
  JavaScript for one assertion mode. Compare the statement-prefix
  control `use/inputs/bare.lykn` and expression-only `ternary-good.lykn`.
- **Kind / status** · bug, open. Route to Project03 native emission.
  Require valid output and equal thrown identity, evaluation counts and
  normal return under both assertion settings. No new syntax required.

### D-2612-LNUM — numeric exponent and range disagreement

- **Where** · Lykn 6e5a5513, [four-route captures](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/s04-baseline.md#literal-representation).
- **How found** · A plain lambda multiplying 1 by `1e-10` gives 1e-10
  on both native paths. Public and browser emit `1e10` and give
  10000000000. A separate 340-digit positive decimal emits a reference
  to `inf` in native output and `null` as the JS multiplier. Ordinary
  small decimal notation agrees across all four.
- **Guess** · high. Both the sign of an exponent and a nonfinite
  literal can change program behavior without a compile diagnostic.
- **Kind / status** · open bug. Project03 should determine the supported
  spellings and test parsing, interchange, emitted code and runtime on
  both paths. Keep the finite integral clamp D-2611-NUMI distinct.

### D-2612-GLCB — exact local function binding inside a generic body

- **Where** · Project21 Arc01 S04, Lykn 6e5a5513. See the
  [composition evidence](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/s04-composition.md)
  under `base/export/target/p21-lead/inside` and `correction01`.
- **How found** · A generic function with a concrete local typed
  callback is different from returning a function directly. For
  `(func (scale A) :args (:A tag :number n) :returns :number :body
  (do (bind (:function (:number) :number) scale-local (fn (:number x) x))
  (scale-local n)))`, both native routes print 3 for input 3. Public and
  browser reject the nested binding as an unsupported function
  operation. Addition reproduces this on the same release. A multiplier
  gains native proof in S04 and exhibits the same existing Public limit.
- **Guess** · high. Check the rigid body traversal and local binding
  scope independently of callback result inference.
- **Kind / status** · open parity gap. Project03 should retain both
  accepted controls, reject invalid inputs even on a skipped path, and
  distinguish returned closures from local typed bindings.

### D-2612-LBLR — Public loses the return of a function called label

- **Where** · Lykn 6e5a5513. The
  [Project21 S04 packet](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/s04-composition.md)
  contains five sources under `base/export/target/p21-lead/label`, plus
  the original partials in `correction01/export/target/p21-lead/teaching`.
- **How found** · All processes succeeded but the three partials printed
  undefined instead of `items:0:false`. With a local function
  `(func label :args (:number x) :returns :number :body (+ x 2))`,
  call `(bind step (fn (:number x) (label x)))` on 40. Native checked
  and stripped return 42. Public and browser spell the call
  `\u006cabel(x);` and omit the return. Using `format-label`, a
  `do` body, explicit return or addition of zero restores 42 in all four.
- **Guess** · high for the outcome. Inspect the distinction between a
  lexical reference and a kernel statement in implicit return lowering.
- **Kind / status** · open compiler bug. Route to Project03. Keep the
  genuine statement case working and compare actual output on all routes.

### D-2612-OBST — native statement starts with a bare object literal

- **Where** · Lykn 6e5a5513, checked and stripped native output.
  See the [Project21 S04 packet](../project21-functional-composition/arc01-reusable-typed-functions/artifacts/s04-composition.md)
  at `base/export/target/p21-lead/objstmt` and CC attempt10.
- **How found** · A standalone `(-> (obj :name "Duncan") (get :name)
  (:to-upper-case))` emits `{ name: "Duncan" }["name"].toUpperCase();`.
  JavaScript interprets the initial braces as a block. The array
  has no such method. Two fields in a standalone get yield a syntax
  error even without threading. Both JS routes execute the same
  sources, as do all four on the named receiver and consumed controls.
- **Guess** · high. Inspect native expression-statement emission,
  including a member or call whose leftmost child is an object.
- **Kind / status** · open bug. Project03 should distinguish object
  expressions from genuine blocks and preserve evaluation order.
  The skill uses a named receiver. The S01 arrow-body fix was separate.

### D-2612-KFWD — Public loses the second stage after a nested call

- **Where** · Lykn 692c6bdd, Project21 Arc02 S01, `edge/scalar-forward`.
- **How found** · probe. Native prints 6. Public and browser reject
  argument two in `(relay (start x) finish)` for missing evidence.
- **Guess** · high for checked closures. **Kind** · parity gap.
- **Status** · routed to [Project03](../project03-language-evolution/artifacts/composition-evidence.md).
- **Disposition** · [Verified on task ac262de0](../project03-language-evolution/arc21-lexical-composition/slice01-stable-callback-forwarding/closing-report.md).
- **Status on 2026-12-26** · CLOSED. [Release integration](../project03-language-evolution/arc21-lexical-composition/release-ac262de0.md)
  reproduced the accepted comparison and passed all six hosted jobs.

### D-2612-KMCB — generic callback with a nested signature differs by backend

- **Where** · Lykn 692c6bdd, Project21 Arc02 S01, `contract/named`.
- **How found** · probe. Native accepts a direct generic `join-option`.
  Public and browser require the pre-specialized value in `contract/three`.
- **Guess** · medium. **Kind** · gap.
- **Status** · routed to [Project03](../project03-language-evolution/artifacts/composition-evidence.md).

### D-2612-KLEX — native loses applied evidence across a let alias

- **Where** · Lykn 692c6bdd, Project21 Arc02 S01, `selection/lexical-control`.
- **How found** · probe. The let expression calling the local alias
  fails native typed construction. Both JS compilers accept and execute it.
  Replacing the ordinary name with `>>=` preserves the discrepancy.
- **Guess** · medium. **Kind** · parity gap.
- **Status** · routed to [Project03](../project03-language-evolution/artifacts/composition-evidence.md).

### D-2612-KIMP — passing named functions to a raw module differs by backend

- **Where** · Lykn 692c6bdd, Project21 Arc02 S01, `fixed/alias` and `fixed/plain`.
- **How found** · probe. Numeric composition prints 10 and 20 on native.
  Public and browser reject the named callback escape. Inline works on all
  four. A checked saved output fails everywhere without interface evidence.
- **Guess** · medium. **Kind** · boundary gap.
- **Status** · routed to [Project03](../project03-language-evolution/artifacts/composition-evidence.md).

### D-2612-KSHF — unbound composition spellings already shift values

- **Where** · Lykn 692c6bdd, Project21 Arc02 S01, `edge/unbound-composer`
  and `edge/unbound-bind`.
- **How found** · probe. Two functions passed to unbound `>>>` yield 0.
  A property on the left of unbound `>>=` gets a shift assignment.
  Explicit local and imported bindings can instead make these calls.
- **Guess** · high for accidental use. **Kind** · trap.
- **Status** · held-for-design with [Project21](../project21-functional-composition/arc02-generalised-composition/slice01-context-and-dispatch/artifacts/selection.md)
  and [Project03](../project03-language-evolution/artifacts/composition-evidence.md).
- **Decision** · Duncan selected [lexical opt-in](../project21-functional-composition/arc02-generalised-composition/artifacts/lexical-imports.md).
  Keep both legacy unbound operations. Static selection is still open.

### D-2612-RPAR — a stray closing delimiter stalls the Public reader

- **Where** · Lykn 692c6bdd, `packages/lang/reader.js` in the task
  checkout `codex/p21-a02-composition`, readExpr and top-level loop.
- **How found** · probe after two interrupted test drafts during
  [Project03 Arc21 S01](../project03-language-evolution/arc21-lexical-composition/slice01-stable-callback-forwarding/slice-plan.md).
  On a lone `)` native reports the unexpected token at 1:1. The
  supervised Public process was still running at 1800 ms and was
  terminated, as was the full malformed fixture. A balanced control
  completed. readExpr returns null without advancing at a closing
  delimiter. A list consumes its terminator but the outer loop does not.
- **Guess** · high for editor feedback. **Kind** · bug.
- **Status** · open. Handle at the top-level reader boundary. Preserve
  valid lists, strings and comments. Require a bounded regression.

### D-2612-MDUP — duplicate names escape ordinary ADT validation

- **Where** · Lykn `release/0.6.x` at `ac262de0`, Public declaration
  emission in `packages/lang/classifier.js`.
- **How found** · cdc-review during [Arc22 S01](../project03-language-evolution/arc22-required-constructors/slice01-declaration-grammar/slice-plan.md).
  On that release, `(type Flag (Case :number field :number field))`
  emits duplicate parameters. `(type Flag A A)` emits duplicate constants.
  Both compile, then Deno rejects the emitted modules with syntax errors.
  These cases predate the required constructor list.
- **Guess** · high for author feedback and emitted program validity. **Kind** · bug.
- **Status** · open. Reject duplicates at their source names. Compare
  native, Public and browser, bare and qualified use, and generic owners.
  Keep equal names on distinct owners valid.

### D-2612-RLIT — reader shorthand inside a constructor clause

- **Where** · [Arc22 S01](../project03-language-evolution/arc22-required-constructors/slice01-declaration-grammar/slice-plan.md)
  on `codex/p03-a22-constructors`, native reader `parser.rs` and
  Public `packages/lang/reader.js` at the `ac262de0` starting point.
- **How found** · cdc-review. Both readers turn `#a(Case)` into
  `(array Case)`. S01 therefore sees two names inside the clause.
  Even `#a()` becomes a nonempty list containing `array`. All four
  compiler profiles agree with the equivalent explicit lists.
- **Guess** · medium for source clarity. **Kind** · trap.
- **Status** · CLOSED locally at [Arc22 S02b](../project03-language-evolution/arc22-required-constructors/slice02b-reader-intent/closing-report.md)
  on 4f0a55e1 after independent review. List origin distinguishes the six
  reader prefixes while leaving explicit names legal.

### D-2612-IBDG — ordinary imported owner inside a generic constructor

- **Where** · native resolved modules, release `ac262de0` and Arc22.
- **How found** · cdc-review in [S02](../project03-language-evolution/arc22-required-constructors/slice02-modules-and-generation/slice-plan.md).
  Export ordinary Badge and generic Envelope with a Stamped case
  carrying a Badge. An imported `(bind :Badge badge (Badge:Named "approved"))`
  fails the declared-field check when passed to `Envelope:Stamped`.
  Both checked and stripped compilers reproduce it before and after the
  syntax change. See the proper-import-baseline probes in the S02 packet.
- **Guess** · medium for typed library composition. **Kind** · gap.
- **Status** · open. Investigate evidence for an ordinary imported owner
  in payload position and require rejection for separate installations.

### D-2612-RVAL — lexical names can capture the constructor of a data literal

- **Where** · Native and Public on 2400fa8b and the first
  [S02b](../project03-language-evolution/arc22-required-constructors/slice02b-reader-intent/slice-plan.md)
  candidate. Use `(bind array true) (console:log #a(1 2))`.
- **How found** · probe. Both compilers emit a call to the local boolean
  in place of the array. Native emits `array(1, 2)`. Public escapes the
  initial a but references the same binding. Explicit calls must retain
  lexical resolution. Check object shorthand too before deciding scope.
- **Guess** · medium. **Kind** · bug. **Status** · open. This affects
  literal value dispatch under shadowing. S02b addresses list grouping.

2026-12-26 · [Arc22 integration](../project03-language-evolution/arc22-required-constructors/release-d0ef1e3d.md)
extends RVAL to constructor names. Compare the old positional declaration
of Names with `(type Names :constructors (array object quote))`.
Following either with `(bind ordinary #a(1 2))` and a length read emits
`array(1, 2)` and fails with TypeError. The CDC variant also references
the qualified cases and raises ReferenceError on d0ef1e3d. Keep both
inputs. Check the literal and the lexical name in the same scope.

### D-2612-RKEY — surface-form names as object keys

- **Where** · Native 2400fa8b, `(bind item #o((cond #a(1 2))))`.
- **How found** · cdc-review and lead probe while pairing object properties
  in [S02b](../project03-language-evolution/arc22-required-constructors/slice02b-reader-intent/slice-plan.md).
  The old compiler requests an :else clause at a property key. Public
  emits the intended property. Recheck the related let-key case and
  compare ordinary pairs, computed keys and nested expression roles.
- **Guess** · medium. **Kind** · bug. **Status** · open. Retain the
  original compiler diagnostics as a separate baseline.

### D-2612-LBDG — local ordinary ADT as a generic payload

- **Where** · Native release ac262de0 and Arc22 ecebfc3f.
- **How found** · Guide-only author and lead replay in
  [S04](../project03-language-evolution/arc22-required-constructors/slice04-teaching-and-acceptance/slice-plan.md).
  A local Parcel has a Box case with a numeric mass. A generic Pocket
  has a Packed case with one field of type T. Passing a typed Parcel
  binding to Packed fails to establish Pocket.T even with a complete
  `(:Pocket :Parcel)` result annotation. Both revisions point to 5:48.
  An inline Box fails too on the candidate. The diagnostic suggests
  supplying a typed binding even when both bindings have one. See
  old-applied.lykn, applied.lykn and direct.lykn in the S04 lead evidence.
- **Guess** · medium for composition. **Kind** · gap. **Status** · open.
  Compare the supported local payload profiles and diagnostic on both
  compilers. Keep this example separate from D-2612-IBDG, which involves
  an imported owner and a declared ordinary field. Test distinct owners
  with equal constructor names before extending either check.

### D-2612-QTAG — chained access through a qualified singleton

- **Where** · Native ac262de0 and d0ef1e3d.
- **How found** · Lead replay of the [Arc22 example](../project03-language-evolution/arc22-required-constructors/closing-report.md).
  With `(type Flag :constructors (Ready))`, checking
  `(console:log Flag:Ready:tag)` succeeds and running it emits a
  reference to an undefined Flag. The old positional declaration on
  release gives the same runtime error. Binding `Flag:Ready` first
  and reading `ready:tag` prints Ready. See arc-chain.lykn,
  old-chain.lykn and arc-example.lykn in the S04 lead evidence.
- **Guess** · medium. **Kind** · gap. **Status** · open. Determine the
  intended rule for owner-qualified chains, including imported owners,
  with explicit binding and ordinary property chains as controls.

### D-2612-TCRF — checked binding of a constructor reference

- **Where** · Native ac262de0 and d0ef1e3d. See the
  [integration packet](../project03-language-evolution/arc22-required-constructors/release-d0ef1e3d.md)
  under cdc/inputs/typed-callback-{old,new}.lykn.
- **How found** · Independent integration control. Given
  `(type Marker :constructors ((Count :number value)))`, binding
  `(bind (:function (:number) :Marker) create Marker:Count)` fails with
  missing checked construction evidence. Using the constructor reference
  via an unannotated binding with Array.map works. Both compiler revisions
  reject the exact typed binding.
- **Guess** · medium for composition. **Kind** · gap. **Status** · open.
  Establish the checked profile for first-class constructor references.
  Separate direct argument checking, stored signatures and imported owners.

### D-2612-CORD — two local joins lose evidence on Public and browser

- **Where** · ac262de0 and d0ef1e3d. [GC-02 comparison](../project21-functional-composition/arc02-generalised-composition/slice02-three-family-selection/artifacts/comparison.md).
- **How found** · Lead replay of the proposed three-family controls.
  Bind a present numeric Option and an absent numeric Option. Call the
  same checked generic join on each with a stored number-to-Option-of-string
  function. Calling the first join after binding both inputs causes
  Public and browser to reject the second call. Move the absent binding
  between calls and it passes. Separately, matching the first result
  after the second call requires a fallback on those routes. Moving the
  match before the second call passes. Native checked and stripped accept
  both pairs. The four-route logs match across revisions.
- **Guess** · medium for composability. **Kind** · parity gap. **Status** · resolved locally for the recorded scalar examples.
  [GC-02](../project21-functional-composition/arc02-generalised-composition/slice02-three-family-selection/closing-report.md) at 9bfb6d09 includes the
  original call orders, selected bind, delayed saved results and
  observable effects. The scope excludes general reference preservation.
  The original investigation request follows.
  Compare proof invalidation before broadening any rule. Include real
  mutation, escaping callbacks, aliasing, independent inputs and direct
  and derived joins. Preserve soundness if a call can change the proof.

### D-2612-CSEL — checked closure reaches emission without a selected operation

- **Where** · native 87359a59, checked and stripped. **How found** ·
  probe during the retry comparison. In a function bound without a
  result annotation, `(>>= (lookup-limit k) describe-limit)` passes
  check but fails emission. Both JS routes run. An exact callable
  annotation restores all four routes.
- **Guess** · high for reliable diagnostics. **Kind** · bug.
  **Status** · routed to [Project03 compiler intake, item 1](../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/compiler-intake.md).

### D-2612-BLOS — a saved composition can obscure an earlier owner

- **Where** · Public and browser 87359a59. **How found** · cdc-review
  and lead isolation. A typed Option from a lookup is usable by bind.
  Inserting only an unrelated saved composition or an explicit match
  makes the same bind lose proof. A second lookup alone does not.
- **Guess** · medium for value reuse. **Kind** · gap. **Status** ·
  routed to [Project03 compiler intake, item 2](../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/compiler-intake.md).
  Retain D-2612-CORD's earlier, narrower result.

### D-2612-APNG — generic neighbours change a concrete producer

- **Where** · release 87359a59. **How found** · probe. A function
  wrapping its numeric argument in Fault of number works natively
  until a separate generic identity function is declared. Both JS
  routes already refuse the isolated function. A typed lambda works.
- **Guess** · medium for checked adapters. **Kind** · gap. **Status** ·
  routed to [Project03 compiler intake, item 3](../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/compiler-intake.md).

### D-2612-NJON — named reader cannot sequence a lookup result

- **Where** · release 87359a59, Chapter 13 retry reader.
  **How found** · probe. An exact named function using `>>=` fails
  on all four routes where a typed closure works. A broad object
  return passes native check and fails emission. Both JS routes
  execute the broad form. **Guess** · high for callable parity.
  **Kind** · gap. **Status** · open. See
  [replay and diagnostic split](../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/named-reader.md)
  and [Project03 intake](../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/compiler-intake.md).
