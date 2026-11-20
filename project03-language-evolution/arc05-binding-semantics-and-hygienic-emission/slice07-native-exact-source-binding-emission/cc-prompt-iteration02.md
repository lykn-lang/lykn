# S07 following implementation assignment — activate exact native binding names

Starting at clean source `44b158c9ef15be65221cd526d986be915156f138`
and tree `86ccf22ded92bf0df2fc63df9b19a9ab98b5acf6`, correct the retained
branch cardinality finding and complete the planned activation. This work
completes NI-01–06 and returns them to independent Sol. NI-07, parent rows,
and retrospective are root-owned. Use the same Luna 6 High CC and existing
source worktree. Earlier `cc-prompt.md` and reports are preserved.

## Reading and boundaries

Read this assignment, the slice plan and ledger, the activation design,
the actual baseline and the independent core verdict in full. Read the
initial prompt for prior contract and boundaries, and task `AGENTS.md`.
Read the scoped actual writer paths required by the activation design,
current `runtime_names.rs` and the finalization entry in `emitter/mod.rs`,
`protected_host.rs` root, scope and consumer methods, classifier and native
CLI boundaries for compile, check and test, and `emitter/json.rs` transport.
Load applicable Rust/test/verification/engineering-methods guidance per
the initial prompt and new touched code. Record bounded complete reads
and contract readback in `artifacts/cc/activation.md`. Lykn remains the
only language permitted for authored helper, script, orchestration,
validation, evidencing, JSON or command-construction logic. No Python
execution or parity exception. No Ruby/Fennel/handwritten JS/Node/awk
helper. Named Rust product tests may reuse the existing static public
compiler client in generated_name_hygiene.rs. Direct shell/Git and simple
filesystem operations are allowed.

Expected product paths are existing native `emitter/runtime_names.rs`,
`emitter/mod.rs`, `emitter/forms.rs` for owned undefined sentinels only,
`ast/sexpr.rs`, `codegen/names.rs`, `protected_host.rs`,
`classifier/mod.rs`, existing CLI generated-name and protected-host tests,
and the existing binding/host guide sections. If necessary for the public
test preflight policy distinction, use the smallest existing narrow API
adapter in `lykn-cli/src/main.rs` or `compile.rs` and report the exact API
implications before authoring. Consult root on substantive scope changes.
Literal/raw writer code and its supported forms are the reference.

## Implementation order

1. Complete the existing private planner's runtime/writer role adapter.
   First correct the writer minimum I gave in refinement01. Native
   `emit_if` consumes the condition as soon as it has one argument,
   even when it writes no arm. Replace the erroneous inert one-operand
   test with a control for actual emitted condition lookup, preserving the
   other repaired cardinality and branch tests. See the independent
   correction01 review. Prefer aligning consumed slots over changing
   the raw writer. Preserve the actual admitted behavior: with
   `(bind some-name 41)`, a string-keyed global `someName=false`, and
   `(if someName)` followed by a console call, the free condition emits
   and guards the following statement. Repeat with `kernel:if`. Existing
   a170 SExpr-to-JS output captures the local and prints twice. Exact
   binding repair yields no output in both cases.
   Use the definite slot rules in activation-design.md. Preserve exact
   declaration and read paths into the original tree. Complement
   predeclaration by scanning only actual consumed statement slots for vars,
   or gather all sites with scope ownership before a second read resolution
   pass. Use the writer's pattern versus expression context explicitly.
   Prefer one role traversal that records unresolved reads with their scope
   and declarations with their owning region, then resolves those reads.
   That avoids maintaining two full writer adapters, one for scope
   precollection and one for actual use collection. Preserve core witness
   outputs and original occurrence paths if reorganizing collection.
   Couple emitted spelling where the JS lifetime requires it, even when
   BindingIds remain distinct. Support all actual valid compiler-produced
   roles before activation. Keep error spans and the resolver's chosen
   dispatch. Use real output proof to confirm alternate owner paths.
2. Add role-aware renames and stable interfaces. Schedule leaf edits and
   shorthand/alias rewrites from the original paths before shifting
   module statements. Use original normalized property keys. For an
   object-expression `__proto__` shorthand, use an explicit computed
   string key if rewriting is required. Rebuild changed import/export
   shorthand as existing `alias` structures. Preserve original remote/API
   names, live bindings, module execution order and DTS agreement. Keep
   label allocation separate from value allocation.
3. Replace global preference exclusivity with scope-aware interference
   and exact local/foreign use resolution. Use existing physical identifier
   comparison and deterministic fallback suffixes reserved across
   original preferred names. In member atoms use raw lexical spelling
   for recognized root/index reads, and retain contextual normalized
   output for free interop text. Preserve actual foreign target and
   quoted property bytes. For ambiguous opaque text and direct eval,
   constrain actual visible names before selecting optional renames.
   Emit the source-located diagnostic described in the operator decision
   when those constraints conflict. Rewrite a recognized ordinary bound
   call spelling to preserve its selected role when serialized to JSON.
   Use a mapped spelling such as `array!` only when the existing writers
   agree on its physical name. Rewrite all resolved value occurrences
   for the associated binding group consistently. No schema extension.
4. Add exact pre-strip Source root binding lookup. Keep operator syntactic
   dialect orthogonal to the exact/physical root-name mode. Use actual
   escaped structural scopes and existing true-write roles. Preserve
   current write diagnostics, aliases, dynamic unknowns and public
   test-route ownership. Keep raw operator policy physical and verify
   escaped identifiers against their real physical keys where the finite
   path is provable. Apply the complete runtime name plan after completion
   markers and before host materialization. Validate rewritten kernel.
   Audit actual generated semantic undefined sites in emitter/forms.rs as
   recorded in the design. Select support from rewritten physical module
   bindings, collect fresh anchors after structural rewrites and preserve
   private authority.
5. Enable the complete-unit native plan. Exercise actual native CLI,
   checked/stripped, `.lykn`/`.lyk`, JSON public consumer and DTS/package
   paths. Preserve direct fragment and raw writer boundaries. Confirm
   actual opaque pass and diagnostic from the plan, unchanged nonconflicting
   eval path, real scoped host checks and the four original native
   outcomes. Update immediate factual guides. No new public option or
   dependency. Record affected public API/behavior for Arc06 LI-04.

## Return

Derive actual results of focused relevant Rust product tests and the
canonical full Make gate including docs once. Reuse the existing materialized
argument/child comparisons, recording actual denominators and commands.
Recheck citations at committed HEAD and fresh bundle size against the
existing limit. Use isolated precreated temp and cache paths with explicit
warm Deno cache. Preserve failed/blocked attempts and existing conditional
skips. Follow exact source path commit scope and adjacent Codex/Billo AI
trailers. Source/build ownership returns clean with all sessions terminal.
Write the canonical CC closing report with all seven dispositions, exact
revision, evidence and outstanding acceptance. Root and separate Sol own
independent acceptance. No release integration, S08, external action or
library trial.
