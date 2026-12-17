# D01 native owner-relative feasibility proof — independent review

2026-12-17. Exact task home:
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/lykn-s11-local-qualified-adt/0.6.x`,
branch `codex/s11-local-qualified-adt`, based on compiler
`124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb`.
At inspection the only tracked delta was
`crates/lykn-lang/src/analysis/local_types.rs`, SHA256
`0e0c1cfdbfd3c5084594035aeb90b5a3f459bf1578e8839c2a4ec56b7a2bdd36`.
No reviewer tracked edits, Python, Git mutations or shared build resets.

**Verdict: accepted within the cfg(test)-only feasibility scope.**
No production occurrence capture, constructor validation or nominal runtime
semantics are delivered by this native proof. Root retains joined checkpoint
acceptance after public evidence and composition checks.

## Inspected implementation and real test

Read the full local_types implementation surrounding registration, OwnerRef/
CaseRef identity, constructor lookup and the changed test, plus relevant
AnalyzedUnit and lexical owner accessors. The helper is guarded by cfg(test).
It first validates Arc unit identity and the owner's declaration, then searches
only that owner's constructor refs, checking the actual raw Constructor.name
rather than normalizing the requested spelling. It does not consult the legacy
flat registry or add unconsumed production state.

The actual test runs `analysis::analyze` on classified real source, resolves a
lowercase immutable alias via lexical owner preparation, proves the case lookup
and known absence, rejects matching-shaped foreign-unit handles in both
directions, and confirms the old flat registry projection is unchanged.

Independent exact command, from the task worktree:

    CARGO_TARGET_DIR=/private/tmp/lykn-s11-execution/review/cargo /Users/oubiwann/.cargo/bin/cargo test --offline -p lykn-lang --lib analysis::local_types::tests::owner_relative_case_lookup_keeps_absence_and_unit_identity -- --exact --nocapture

Exit0: 1 passed, 0 failed, 0 ignored, 1344 filtered out. Actual crate and cached
dependencies built in the isolated target; no warnings reported. The command
uses production parser/classifier/analyzer definitions, not a substitute
registry or mock. `git diff --check -- crates/lykn-lang/src/analysis/local_types.rs`
also exits0.

Two non-blocking proof-strength suggestions were sent to root:

- Pair the existing negative PackEd lookup with positive raw Pack-ed lookup;
  otherwise a mechanism rejecting every hyphenated case could pass that part.
- Put Absent under a second owner in the same unit and prove Packet cannot
  select it; this distinguishes an accidental global lookup from true absence.

Static inspection already shows the current implementation filters both
correctly; these are test improvements, not a found functional defect.

For later production use, keep lookup behind the owned AnalyzedUnit and its own
form slice. The current test-only helper accepts a forms argument; ordinal/key
validation alone cannot prove an arbitrary sibling slice belongs to that unit.
Do not expose that freedom in the future production consumer API.

## Bounded next production consumer recommendation

Use the analyzed/prepared unit's real expanded occurrence and lexical scope to
validate fixed-arity direct qualified constructor call heads. The current
native seam is lexical_owners::observe_surface_children's FunctionCall route
and its existing occurrence/path/scope traversal; analysis::analyze already
joins lexical observation with diagnostics before emission. Public settlement
must use the same private unit and one expansion/closure lifecycle.

For the exact direct `Owner:Case` seam:

1. Resolve qualifier binding identity in the occurrence's captured value scope,
   preserving immutable aliases and shadow/dynamic barriers.
2. Resolve the raw case spelling relative to that owner and retain the distinct
   known-owner/absent-case result.
3. Consume the owned case in a static validator: absent case, direct zero-value
   call, and short/long fixed fielded calls get the agreed diagnostics in
   native check, native checked/stripped and public/browser compilation.
4. Keep valid-call emitted JS/kernel JSON/DTS unchanged at this checkpoint.
   Detached and computed call values and ordinary members retain ordinary call
   arity. Do not invent owner identity from short case spellings/capitalization.
5. Isolate each existing invalid-call witness, include lowercase aliases,
   builtin-spelled value qualifiers, actual macro expansion, shadowed/dynamic
   negatives and repeat/fail/recover. Preserve exact exported baseline output
   and both registered-prelude/unregistered structural compatibility controls.

Before issuance, specify how spread arguments, deeper member heads and
`.call`/`.apply`-style operations are classified. A fixed syntactic arg count
must not pretend to know dynamic spread arity. Use the actual direct member
syntax/semantic-role helpers; do not change ordinary computed member behavior.

This later task-branch validator would be a deliberate user-visible diagnostic
increment, separate from D01's no-behavior-change proof. It remains an internal
partial S11 candidate until construction, dispatch and guards activate coherently.
It supplies no namespace/token emission, imported identity, public ABI, release
or publication authority.
