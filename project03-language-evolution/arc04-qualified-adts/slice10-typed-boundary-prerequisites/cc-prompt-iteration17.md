# D17, enforce contextual void admission

Duncan approved void only in recognized return-annotation positions in checked
and stripped builds. Preserve explicit returns. Implement this increment only
as selected Luna 6 High Rust CC, with Sol 6.1 High independent review.
Source is `/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering`, branch
`codex/adt-typed-boundaries-11`, clean `70db112d703b360a7735f8223c42ad25c674974b`.

Read this brief, current plan/ledger, source AGENTS and the
[accepted decision](artifacts/void-placement-decision.md). Retain valid domain
reads and load missing relevant Rust, JavaScript/Deno and testing guidance.
Give a short role/ordering readback, then proceed under existing authority.

Reject void in plain/default/rest/destructured parameters and parent aliases,
constructor fields, single/grouped bind, typed local let and generator yields.
Use `:void is only supported in :returns` at the annotation keyword. Keep actual
return fields exempt, unknown user types unchanged, and data keywords inert.
Preserve form-shape validation. The placement error precedes literal mismatch
and assertion emission. Native check, compile and stripped compile must agree.

Use a small shared private check at actual annotation construction/parsing
boundaries after existing shape parsing. Native classifier/forms.rs owns the
roles. Keep function-header validation. Add only the specific void precheck for
nested bind/let/type in pass2's genuine unbound-source entry after macro rewrite,
with quote/bound-head policy intact. Reuse the existing expansion walk. Propagate
only the new placement result there, leaving other errors at their current phase.
Quoted typed-looking forms and ignored macro syntax must remain data.

Public parser equivalents are classifier.js, surface-helpers.js and surface.js.
Validate their parsed value roles, including nested aliases, bind/let and yields,
before literal checks. Do not change return emission or predicate semantics.
Synchronize exact changed JS bytes to crates/lykn-lang/embedded/packages/lang/.

Own classifier/forms.rs and expander/pass2.rs in crates/lykn-lang/src, the three
named public JS files and mirrors, new focused integration tests
`crates/lykn-cli/tests/void_annotation_admission.rs` and
`test/forms/void-annotation-admission.test.js`, needed named Lykn fixtures under
their existing fixture roots, docs/guides/00-lykn-surface-forms.md and
skills/lykn/SKILL.md. No emitter, generator/iterator, nominal, ABI or S11 work.
You are not alone. Preserve all unrelated edits and use exact commit paths.

First demonstrate red on a currently accepted nonliteral void value annotation
in native and public. Literal bind already fails and is not that red witness.
Then cover every listed placement, nested bind/let/type under native check,
and real macro-generated annotation via this macro invoked with :void.

```lisp
(macro typed-sink (annotation) `(fn (,annotation value) value))
```

Preserve positive :Void
user type, :void property/quote data, kernel void, a shadowed bind call and
macro-owned ignored syntax. Test actual public whole/fragment/browser routes.

Preserve ordinary/async implicit and bare undefined returns, explicit 42/44,
and existing generator explicit completion 41/42, with once-only effects.
Compare accepted emitted JS against baseline in native checked/stripped modes.
Clarify the guide and SKILL that void suppresses implicit last-expression return
and return-type checking while explicit returns remain as written.

Use actual CLI/Deno2.9.6 and real compiler/runtime tests. New ad-hoc evidence
helpers, orchestration, JSON and command logic must be Lykn. No Python execution,
handwritten JS research drivers, Rust research harnesses, mocks or dependencies.
Use a fresh XDG_CACHE_HOME for each candidate revision to prevent stale embedded
JS. Warm DENO_DIR may be cloned from the established s26-cache/deno. Quote PATH.

Run focused real tests, preserve red/green exits, and commit only the named source
paths locally with both contiguous co-author trailers. No identity changes,
push, integration or remote CI. CDC will independently run full make check and
admission/runtime gates. Hand root an early immutable candidate CLI/hash once
stable. Return exact commit, paths, counts, errors and limits under ignored
target/s10-void/. Book work is separate, with final re-pin after this increment.
