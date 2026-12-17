# D05 Public independent frozen replay — finding closed

2026-12-17. Canonical available patch identified by root as
09e53acb28db743f8b7a0215892e9a249da279f985aa980033d900f3be3c82b1,
on D04 parent a69a3f5f. Copied actual canonical lang/browser and tests into
frozen-public, then used an isolated real import map. No product build, tracked
edit, Python, CUA, mock or Git mutation. **The initial explicit-kernel HOLD below
is closed by the independently replayed follow-up at the end of this receipt.**
Native/full joined acceptance remains pending.

## Exact source and structural review

Read the complete four-module canonical diff and surrounding owner scopes,
pattern statement/value lowering, private finalization and source transport.
All four canonical modules compare byte-identical with embedded mirrors.
Frozen module SHA256 values:

- classifier783ad02577ba60afdd0e9858c6be15f48910f8d74a1ff25f2563fa59d9dc73e5
- expander-coreaba0f6aa8a9e45d9f317a83766158f2b83a1245a1c011b18d6e7e8accc6b09ae
- surface-helpers31372f358cd849a4d48d39e3294c138e6755b2edcc3eb525495d23aebd751a04
- surface-type-context41358e8dced56448cd53a7ee1b87488ab5c9e5d4c13a52c4d34f750493ef0a49
- qualified-adt-pattern.test.js24ac717a98229d728df485469038d6582e8ed0ddccec696485e62b37506b5d3c

Static owner and case identity stay unit-owned. Pattern keys, tags and private
token references settle through per-occurrence placeholders. Declared field
expectations follow actual owner requests. Top-level pattern roots are explicit
and do not conflate independent nominal children under a structural root.
Private tokens initialize at the declaration position and preserve namespace
shape; actual qualifier reads precede brand/tag checks. Alias visibility stays
sequential; no forward alias widening was accepted.

## Independently passing real evidence

replay-public.lykn is a real Lykn helper compiled with frozen D04, importing the
actual frozen Public/browser compilers. It compiles each source, invokes the
real Deno process on emitted JS and compares exit/stdout/stderr exactly; it
contains no lowering/matcher implementation. Both routes passed:

- Recursive getter counts: subject once; outer/inner once per reached clause;
  false guard then later success; repeated bound-variable reads cause no reads.
- Exact thrown payload error identity and one reached extraction.
- Open membership: valid own and inherited brand/tag, wrong owner, plain record,
  copied-token unknown tag, null/primitive/undefined behavior as S01 specifies.
- Closed nested false guard; pattern-only namespace activation with no flat
  bindings; lowercase bare/parenthesized zero patterns; independent owners below
  structural fields.
- Corrected root and nested qualifier TDZ sources from d05-root/witnesses,
  including skipped nested access, exact getter-before-TDZ and later success.
- Lowercase zero no-fallback errors remain `match: no matching pattern`.

Ten positive sources times two routes:20 exact runtime successes. Eight negative
sources times two routes:16 expected rejections, covering original forward-alias
negatives, unknown case, pattern arity, genuine mixed roots, wrong declared
nested owner, shadowed owner and explicit inline/export ABI hold.

Independently ran frozen real suites: qualified-adt-pattern3/3 and retained
surface-type-context30/30 plus language-surface-runway12/12, total45/45. This
includes the genuine macro/alias/structural and abrupt completion controls,
existing metadata/prelude isolation, inactive/inline/fragment/lax controls and
unregistered Legacy fallback. Passing these tests did not detect the excluded
explicit-kernel subtree regression below.

The helper's initial value-position try failed in frozen D04 output; an initial
incorrect cell form was also rejected. Corrected the helper to the repo's real
bind/cell/reset!/express idiom. No product change or D05 defect is claimed from
these reviewer helper-authoring errors.

## Blocking preservation regression: explicit kernel subtrees

Exact source explicit-kernel-pattern.lykn:

    (type Label Here)
    (kernel:if true
      (match null (Label:Missing true) (_ false)))

Exact frozen D04 Public compiles exit0. Frozen D05 Public AND browser instead
reject with `unknown case 'Missing' for type 'Label'`. A second real source,
explicit-kernel-activation.lykn, uses the known Label:Here pattern in that
subtree, then prints typeof Label. D04 prints `undefined`; D05 prints `object`.
Thus the excluded subtree incorrectly introduces both nominal diagnostics and
private namespace activation. Original outputs and the frozen D04 map remain
under target/public and frozen-d04-map.json.

Cause in actual source: pass2ExpandAll enables qualifiedPatterns on the shared
strict-unit typeContext. An explicit kernel escape only turns off
env.qualifiedCallValidation for its traversal. Pattern lowering consults the
shared context flag rather than the actual occurrence's escape route, so its
otherwise ordinary nested match captures strict qualified pattern requests.
The same once-expanded owner/lexical walk must remain; use an occurrence-local
gate rather than mutating a shared global flag around recursive compilation.

Reported immediately to root. This is a required D05 preservation fix, not a
legitimate S12/Arc06 deferral. Close by replaying BOTH the unknown-case compile
and known-case no-activation controls, checking ordinary strict qualified
patterns still select, and preserving actual excluded lexical observation.
Final exact patch/mirror/focused-suite evidence must then be refreshed.

## Paired Book evidence so far

Revised §§10.3–10.4 read in full: prior flat-case teaching gap corrected, native
coverage claims distinguished, no named-guard promise added. Frozen Public real
CLI docs run across §§10.2–10.4:9/9 fences,0 skipped, of which8 execute exact
text expectations and1 native-coverage example only compiles. Final packaged
EPUB chapter text read and unzip-tq passes. Native negative coverage/warning and
final joined compiler/Book identities remain separate pending evidence.

## Independent follow-up closure

Root supplied exact follow-up patch
0d4612cc3879c2ac41d9a95c4a77625cac8b3634fc22782f92fe5b7e4745dac.
Copied it into frozen-public-escape-fix without changing the first snapshot.
Reviewed the delta: the actual env.qualifiedCallValidation occurrence mode is
threaded through match statement/value/result and if-let/when-let to the
recursive plan. Pattern capture and simple-binding classification honor both
that occurrence mode and the unit's enabled capability. No shared flag is
temporarily mutated; lexical and old case observation continue.

Independently replayed BOTH escape witnesses against exact D04 Public and
browser: all4 full generated-output comparisons pass, and actual cmp commands
also exit0 for all4 files. The known-case runtimes both print `undefined`.
Replay sources/helper: explicit-kernel-pattern.lykn,
explicit-kernel-activation.lykn and replay-escape-fix.lykn. Final generated
outputs and their original D04 counterparts are under target/escape-fixed.
The D04 browser file was verified against exact a69a3f5f bytes.

The first browser comparison used an absolute D04 browser module whose bare
lang/ imports still inherited the candidate map. It therefore compared the
wrong module instance and differed only in generated counter names. Corrected
the review import map with an explicit D04 browser scope pointing to the actual
frozen D04 lang. All four final comparisons then pass. This was reviewer setup,
not a product finding or an accepted output-normalization shortcut.

On the fixed frozen modules, reran the full strict independent20 runtime
successes and16 expected rejections, including both corrected TDZ positives and
both original forward-alias negatives. All pass. The actual dedicated suite is
now4/4, adding the explicit-kernel regression test. All frozen language files
compare byte-identical with actual embedded mirrors (directory diff exit0).

Fixed source SHA256:

- classifier71646d90ee296a24d69e608168acb0b501962bf464e3585d698833f7d14f52fe
- expander-core025b3a6ef37684bd886f8819d11fe7ba4784a80c697a6cfc709da65fb0c260f8
- surface-helpers7452c4a59d46feb8d814008c02a41d327a0d322e4b1c6f4201674825008614ee
- surface-type-context41358e8dced56448cd53a7ee1b87488ab5c9e5d4c13a52c4d34f750493ef0a49
- qualified-adt-pattern.test.jsd968dbd1c0be73faa71d914be6689b6f44c7a8e63ad5d1131fa97a16c53c22ef

**Public preservation finding closed; bounded Public review PASS on that exact
follow-up.** Native identity/coverage work, paired native Book claims and the
exact final joined canonical gate remain open; no whole-D05 acceptance yet.
