# D03 direct qualified call validation — independent review

2026-12-17. **Accepted as the bounded D03 checkpoint** at compiler commit
`d7d7c61a771f7f92307a49c15ae1e2f4eb2f8b6f`, based on accepted D01
`c8a04caa935fd204d65bfac46937c9c304b0217c`. The task worktree was clean at
final inspection. No unresolved finding remains after the public spread repair.
No reviewer tracked changes, Python, CUA, Git mutations, integration or release.

This acceptance covers fixed direct qualified-call static validation and the
preserved lanes specified by the issued D03 prompt. Namespace construction,
qualified value/match/guard activation, final nominal Book delivery, S12 ABI,
Arc06 identity and full Slice 11 acceptance remain open.

## Contract and exact source inspection

Read issued iteration03 at planning e21fbc3e in full, baseline controls at
6489f249, and macro-spread/member-suffix additions at 231afbba. The earlier
`d03-provenance-preflight.md` preserves baseline reasoning and real replay.
Read the stable native and public diffs against D01, including CLI compile/dist,
analysis/local_types/lexical_owners, AtomData, classifier escape handling,
shared member geometry, expander/context, tests and embedded mirrors.

Native now deliberately opts strict CLI/build/dist preparation into
analyze_strict_source while generic analyze and lax/kernel callers retain their
prior entry behavior. One private escape marker survives classifier stripping;
ordinary KernelPassthrough operators still expose Source children, and explicit
escape subtrees suppress only the new call validation while lexical observation
continues. The owner-relative lookup is consumed against the same unit's forms.
The former emitter member-head geometry is reused, avoiding a second divergent
spelling parser. Checked analysis occurs before assertion stripping.

Public capture uses actual expanded occurrences, incoming owner scopes and
existing closed settlement. Direct-result arguments supply their real argument
plans; ordinary fallback expands children once and inspects the resulting spread
role. Unknown owner stays ordinary; known owner with missing case is distinct.
Validation prioritizes unknown/zero errors even for spread operands. Escape and
whole-unit lax/fragments do not acquire the new strict checks. No runtime arity
checker or constructor namespace emission is introduced.

## Independently reproduced native provenance and validity

Used root's stable native debug CLI at
`/private/tmp/lykn-s11-execution/native-d03-target/debug/lykn`, SHA256
`c07d309672a52ef3d79dfc13d131f5b22f234ceaff6b9166149567cea6d3b3dc`.
This binary provides the independently replayed native path; joined optimized
and embedded validation is root's exact final gate below. All commands used
real Deno PATH/cache and reviewer scratch XDG cache.

- Bare `(+ (Label:Missing 1) 0)` rejects at 2:4 with exact unknown-case text.
- Explicit `(kernel:+ ...)` compiles; emitted kernel JSON is byte-identical to
  frozen D01. Both baseline inputs had identical kernel JSON, proving why enum
  shape alone could not recover their original provenance.
- Known fielded bare spread and macro-produced bare spread pass native check.
- A lexically bound ordinary function named spread is a single ordinary
  argument and rejects with `case 'Pair:Both' expects 2 argument(s), got 1`.
- The real two-occurrence macro alias witness rejects only the Author miss:
  `unknown case 'Text-case' for type 'Author'`. Its actual macro-expanded span
  is 0:0, honestly retained rather than replaced with an invented invocation span.
- Valid qualified-call witness compiles checked and stripped. Independently
  reproduced SHA256 values exactly match the issued pre-D03 bytes:

| Route | SHA256 |
| --- | --- |
| Native checked | 1da79477500cdd0ad9ede98db602a983231b2c45a034429fa20f7a48a6eada97 |
| Native stripped | f6d6fcf366c74cb126ebc8a1c96ad24d938a39dea354eeb5cd875161a211df0b |
| Public Source | 65a6d513a4d123d33785bacbd59aaaad610744fd9c8847965ae8d45a90b099ce |

Intentional shadow and unused-binding warnings remain. These successful
compilations do not claim that the not-yet-emitted owner namespace runs.

## Public regression found, repaired and independently closed

The first declared-stable public candidate passed 39 tests but incorrectly
rejected this existing fielded spread lane:

    (type Pair (Both :number left :number right))
    (Pair:Both (spread #a(1 2)))

Frozen D01 compiled it; the candidate reported fixed arity 2, got 1. The default
fallback recognized only sanctioned-kernel-marked spread nodes, whereas the
admitted bare spread statement was unmarked. Macro-produced bare spread had
the same regression. Direct-result lifting happened to recognize spread through
its argument plan, so the original test population missed the statement case.

The correction checks the actual expanded spread head and its kernel/binding/
macro role, preserves lexical ordinary calls named spread, and adds all three
regressions to the real public suite. I independently reran bare spread,
macro-bare spread and a bound ordinary spread argument through **both public
Source and browser**: four positive compiles exit0 and their bytes match the
frozen D01 output; both negative ordinary-call compiles reject with the exact
arity diagnostic. This closes the finding without broadening the spread policy.

Durable Lykn witness sources for root to preserve:

- Original bare-spread discriminator:
  `/private/tmp/lykn-s11-execution/review/d03/bare-spread-statement.lykn`
- Macro-bare discriminator:
  `/private/tmp/lykn-s11-execution/review/d03/macro-bare-spread-statement.lykn`
- Bound ordinary negative:
  `/private/tmp/lykn-s11-execution/review/d03/shadowed-spread-argument.lykn`
- Successful effectful macro expansion-count source:
  `/private/tmp/lykn-s11-execution/review/d03/counted-spread.lykn`
- Actual route driver:
  `/private/tmp/lykn-s11-execution/review/d03/counted-compile-route.lykn`

The effectful macro writes only its real process-global counter during actual
macro evaluation and returns a bare spread. Corrected public and browser each
print `macro expansions 1`, directly discriminating repeated expansion. This
is real compiler metaprogram execution, not a mock or replacement evaluator.
An initial probe used surface set! inside the kernel-compiled macro body and
failed `set is not defined` on both routes. Its original source is preserved as
`counted-spread-surface-assignment-failure.lykn`; the successful probe uses the
actual kernel assignment syntax appropriate to that macro body. No product
repair or unsupported baseline claim follows from that probe-authoring error.

## Independent suites and preservation

Canonical and embedded public modules compare byte-for-byte. Independently ran:

    DENO_DIR=/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno test --cached-only --config /private/tmp/lykn-s11-execution/public-cc/project.json -A test/forms/surface-type-context.test.js test/forms/language-surface-runway.test.js

Corrected result: **39 passed, 0 failed** (27 context, 12 runway). This includes
the new direct-call validations and retained registered-prelude named fields,
unregistered strict-public Legacy positional fallback, recursive structural
pattern controls, aliases, ordinary members, macro/fragment/browser isolation
and repeat/fail/recover. Neither Legacy nor prelude metadata is silently
promoted into a local nominal owner. The valid public output hash above also
matches the frozen Source/browser pre-feature oracle.

## Joined gate and remaining scope

Root reports exact joined `make check` exit0 for d7d7c61a: 60 Rust groups,
2198 Rust tests (2191 + 7), 1767 JS/Lykn tests with 98 steps, 487 docs, and real
M6 strict 105 tests with six steps. Final log SHA256:
`68bc6c726399ddd9b16a7d174f661c42dca1610bc08420da243e9aebab63259c`.
Root also reports real temporary workspace build/dist positive output-byte and
runtime controls and rejecting invalid build/dist, plus repaired Book b69fa883
re-paired on optimized D03 with 4/4 fences and zero skips. These broad composition
checks are root-attested, kept distinct from my directly reproduced checks.

No whole-project, release or S11 final acceptance is inferred. Known fielded
spread enforcement remains explicitly held for later policy/full activation;
raw/lax and generic analysis retain their established scope. The source-first
normal CLI path is the intended new diagnostic consumer; successful qualified
call compilation still awaits the coherent runtime namespace/matching/guards
increment before it is a usable nominal feature.
