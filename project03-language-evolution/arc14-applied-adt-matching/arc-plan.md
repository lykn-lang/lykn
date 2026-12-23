---
project: project03-language-evolution
arc: arc14-applied-adt-matching
status: closed
version: "1.9"
planned-release: null
---

# L3 · matching on applied ADTs

**Promotion assignment · December 22, 2026.** The Operator authorized
fetch, fast-forward to `64b8b2e8`, local validation, push of only
`release/0.6.x` and exact-commit CI monitoring in Autonomous Mode.
The coordinator owns Git, release builds, repository gates and receipts.
Luna 6 High CC replays the held cases against the release artifacts.
Separate Sol 6.1 High CDC checks the range and independently validates
release behavior. No Python or other non-Lykn helper logic. Stop after
the promotion receipt. No Book or planning push.

**Promoted · December 22, 2026.** [Arc14 delivered L3](closing-report.md)
at compiler `64b8b2e8` and published Book `9c769baf`. The
[release fast-forward](artifacts/promotion-receipt.md) passed all six CI jobs.
The following records preserve the order of decisions and the initial hold.

Operator approved the scope and F1-first sequence on 2026-12-21.
The [F1 producer handoff](../arc15-frozen-outer-adt-producers/slice03-applied-producers/artifacts/l3-handoff.md)
supplies the verified private compiler and both profile controls for
the receiving census.
The census now uses the [promoted F1 pair](../arc15-frozen-outer-adt-producers/artifacts/promotion-receipt.md).
The earlier L2 release remains the writable comparison.
The [completed census](artifacts/migration-census-close.md) records the
inherited route differences, reconciled provenance and explicit
context limits. The Operator reviewed the
[migration priorities](artifacts/migration-priority-review.md) and opened
[Slice 01](slice01-local-qualified-arms/slice-plan.md) on 2026-12-21.
The [private Slice 01 close](slice01-local-qualified-arms/closing-report.md)
records the verified compiler and Book pair. The Operator subsequently
opened [Slice 02](slice02-nested-evidence-guards/slice-plan.md) from the
promoted pair. The [private Slice 02 close](slice02-nested-evidence-guards/closing-report.md)
records nested evidence and guard fallthrough, and the approved temporary
108 KiB browser cap. From that promoted pair, the Operator opened
[Slice 03](slice03-producer-boundaries/slice-plan.md) on 2026-12-22,
starting with the producer boundaries and paired Book lessons.
The [accepted Slice 03 close](slice03-producer-boundaries/closing-report.md)
records the integrated compiler at `5b895dcd`, paired Book candidate
`9c769baf` and [retention decision](slice03-producer-boundaries/artifacts/closure/README.md).

## Book promotion and arc acceptance assignment

On December 22 the Operator authorized the three-commit Book
fast-forward to `9c769baf`, validation, push and deployment checks,
then the Arc14 acceptance review in Autonomous Mode. Coordinator owns
Book main, hosted verification, assembly and Project03 roll-up.
OpenAI Luna 6 High CC checks Book examples and runs fresh end-to-end
composition. Separate OpenAI Sol 6.1 High CDC checks the Book range
and independently gates the three-slice result against the six ledger
rows. Keep evidence under `artifacts/acceptance/`. Compiler
`release/0.6.x` is pinned to `5b895dcd`. No Python. Author helpers
only in Lykn. Keep planning local and stop at the arc boundary.

The [Book deployment](artifacts/acceptance/publication.md) passed.
The [acceptance review](acceptance-review.md) holds L3 on a missed
typed binding in Public and browser compilation. The
[repair brief](artifacts/acceptance/repair.md) preserves the re-entry
conditions. All three slice receipts remain intact.

## Authorized re-entry · typed prefixes

On December 22 the Operator approved the [repair](artifacts/acceptance/repair.md)
and independent revalidation, followed by arc acceptance review if green.
Autonomous Mode ends at Arc14. OpenAI Luna 6 High CC implements on
`codex/p03-a14-do-prefix` at `.worktrees/p03-a14-do` from `5b895dcd`.
OpenAI Sol 6.1 High CDC independently checks the exact candidate.
The coordinator owns integration evidence, Book replay, the ledger and
arc disposition. Keep local commits only and preserve the earlier hold.
See [assignment](cc-prompt-iteration01.md).

## Capability

Make it possible to open a proved local `(:Result :number :string)` with
ordinary qualified patterns. In the `Result:Ok` arm, a reading of zero
still supplies a number. In the `Result:Err` arm, the pattern supplies a
string. The compiler checks each use of that evidence and points to the
case a match leaves uncovered.

Project03 owns native, Public and browser implementation. Project11
receives [PA-03, PA-04, PA-06 and PA-07](../../project11-adt-research/arc04-local-parametric-adts/ledger.md)
within the agreed local boundary. The [preflight](artifacts/preflight.md)
and [ledger](ledger.md) distinguish release observations from proposed behavior.

## Entry decision

Start from [promoted L1/L2](https://github.com/lykn-lang/lykn/blob/5d088382acb3bd4b05a2d9103365a7a422cbd419/project03-language-evolution/arc13-local-parametric-construction/artifacts/promotion-receipt.md)
at compiler `c11e41bf`, Book `60da4c0`, and the [Arc10 owner and value-flow proof](../arc10-adt-subject-evidence/closing-report.md).
The [receiving sequence](../artifacts/parametric-delivery.md) requires F1
before L3. Keep that order. Accept evidence from the [versioned frozen-outer producer](../../project11-adt-research/arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/representation-decision.md),
including the L2 candidate profile, then pin both producer profiles for L3.
The first implementation slice also needs the Operator's approval and
a fresh source and migration census against the resulting baseline.

Autonomous Mode uses Sol 6.1/high for CDC and Luna 6/high for CC. Give
native and Public implementation separate file ownership once shared
witnesses and oracles are agreed. Independently run the integrated pair
against the same sources, with actual output and diagnostic checks.
Use Lykn for authored probe code. Open dedicated task branches for
the compiler and Book after approval.

## What the checker may use

- **Owner and instance.** Resolve the subject by lexical declaration and
  producer evidence. A case token establishes identity, and a checked
  construction establishes the complete ordered type arguments. Carry the
  instance through eligible immutable aliases and same-instance normal
  joins. L2's conflicting applied joins still produce an error. In an
  independently admitted flow where nominal evidence survives but the
  argument vector is unproved, use only the owner fact.
- **Selected payload.** Authenticate the qualified case, check its arity,
  and substitute declaration slots simultaneously with the subject's
  actual arguments. Bind the resulting field facts within the arm's guard
  and body. Feed them to concrete annotations and constructor/call uses
  in the supported local envelope. The proposed sinks are typed `bind`,
  qualified field construction, and the direct local, single-clause
  parameter and single-expression return boundaries established by L2,
  extended to concrete primitive or applied evidence from a selected arm.
  Reject an incompatible use statically in checked and stripped builds.
  A pattern remains ordinary Lykn syntax such as `(Result:Ok grams)`.
- **Coverage.** A proved subject starts with the full declared case
  family. Literal and structural constraints restrict a row. An unguarded
  plain binder covers its field. A guarded row contributes no guaranteed
  coverage. Treat a guard that can invalidate the proof as an effectful
  boundary and keep the conservative proof limit. For a nested pattern,
  recurse only into a field with current
  finite-domain evidence. Use existing usefulness/reachability logic
  with resolved case and field evidence. Produce a concrete missing path,
  such as `Result:Ok Option:None`, when the nested domain is proved.
- **Runtime boundary.** Keep owner, instance and current field evidence
  distinct. Invalidate affected facts on writes, escaping aliases or
  opaque effects. Reassess effects from pattern reads and guards before
  later arms. A captured primitive remains the value read before its
  guard. A captured object can still alias a mutable referent. A trusted
  frozen outer case protects its own field slots.
  Follow payload references and apply the same invalidation rules to
  changes inside them. An explicit `:any` argument supplies dynamic field
  evidence. An unproved subject using the newly admitted applied patterns
  needs an unguarded fallback. A tagged host object must reach the stated
  fallback or a structural arm, with no concrete payload type inferred.
- **Restoring evidence.** In the boundary slice, demonstrate an explicit
  validation of a captured value followed by reconstruction through a
  checked constructor. A successful path must establish its fact through
  a check retained in both build modes. A numeric witness checks both
  the JavaScript type and exclusion of `NaN`, consistent with `:number`.
  Verify that one captured value is validated and that earlier aliases
  keep their invalidated status. Pin the validation form with a real
  witness before widening checker support for it.

Retain once-only subject evaluation, source arm order, guard semantics,
propagated exceptions and the defensive unmatched branch. Use the
existing construction and match analyzers. Pass site- and binding-specific
evidence to the match checker after expansion. Use the same authenticated
identity in diagnostics and emission. The runtime still has one owner
namespace and one zero-field singleton per evaluated declaration.

The separate callable and module milestones own inference from arbitrary
call results, rank-one definitions, imported evidence and generic exports.
The open-value roadmap owns broad fallback enforcement beyond this new
surface. Exercise `if-let` and `when-let` as legacy and bypass controls.
Applied conditional patterns require their own evidence and scope decision.
F1 owns producer-profile selection and the later compatibility rehearsal
owns rollout. General structural finite-domain inference and Boolean
domain expansion retain their existing gates.

## Slices and Book delivery

| Slice | Usable increment and evidence | Paired Book lesson |
| --- | --- | --- |
| 01 · Local qualified arms | Give a fresh or proven local applied subject's qualified arms usable payload bindings in both compilers. Reuse the L2 instance and the Arc10 occurrence, alias and invalidation model. Prove whole-family coverage, a same-owner join, unrelated owners and shadowing, arity, zero-field cases, typed use and wrong-type rejection within the selected arm. Include a released writable mutation negative before accepting any typed projection. | §§10.3 and 10.8. Extend the shipping-desk example to distinguish zero grams, a missing measurement, and a failed reading. Use two separate typed consumers to make the substituted `number` and `string` visible. Show one rejected use and its repair. Keep the present concrete example as an entry point. |
| 02 · Nested evidence and guards | Compose nested and regular recursive field substitution, arm-local names, normal branch joins, guard effects and missing inner cases. Include multiple payload positions, same-spelled slots on different declarations and invariant exact arguments. Test order, side effects and once-only reads on every supported match position. Treat unknown nested data conservatively and keep multiline outputs/diagnostics stable. | §§10.3, 10.4, 10.7 and 10.8. Open `Result<Option<number>, string>` and omit the inner empty case in a deliberate failure. Contrast an unguarded payload binder with a partial guard. In §5.5, reuse or link the zero-versus-absence preview where it helps the reader follow the same example. |
| 03 · Boundaries and producer composition | Drive original writable and candidate frozen products. Prove that opaque callbacks, copied tagged objects, alias writes and nested referent mutation cannot recover concrete field evidence. Verify real validation and reconstruction, erased JS and actual declaration consumers, legacy behavior and full package delivery. | §10.8 and Chapter 14. Follow one host-provided value from shape inspection and explicit fallback through validation to reconstruction. Show the difference between a frozen field and a mutable value it references. Document exactly which operations and routes the paired compiler supports. |

Check §5.2, §10.6, and Guides 00/05 for claims about local type propagation,
supported positions, and proof limits. Explain in §10.7 that a dead branch
can contribute no type-argument evidence while a proved subject still
requires coverage of its full declared family. Use runnable `lisp` fences
with nearby expected output and deliberate diagnostic examples. Run the
paired examples through real CLI and Public routes, build HTML and EPUB,
and inspect the rendered lesson and its links in the in-app browser.

## Acceptance checkpoints

1. **Before implementation:** record the F1 candidate and writable
   baseline pins, then census expanded matches and generic modules in
   the compiler, Book, libraries and actual consumer inputs. Identify
   existing accepted sources that would newly fail, including macro
   provenance, raw kernel and merely structural controls. Review a
   migration and priority list before enforcement. Book source drift and
   unrelated compiler defects go to their existing owners.
2. **First useful result:** run full-family and missing-sibling matches
   in statement, binding, argument, explicit return and implicit tail
   positions. Run actual positive output and negative cases using
   native `check`, checked and stripped emission, strict Public, and
   the browser API. Include a real expanded match and controls for
   quoted syntax and shadowed form heads. Preserve current restrictions
   on generated declarations and construction wherever their separate
   L2 gate still applies. Measure the official browser bundle at this
   checkpoint with the pinned recipe. The initial 96 KiB gate held
   Slice 01 at 99,803 bytes. The Operator approved a temporary 98 KiB
   cap, and the [pinned rerun](slice01-local-qualified-arms/artifacts/browser-size-close.md)
   passed with 549 bytes of headroom.
3. **Composition before close:** exercise a complete typed result context
   around a match whose normal arms build the same applied instance.
   Reject a conflicting arm at its use. Replay a guard that fails after
   changing a writable payload, and require the next arm to see the new
   value under both emission modes. Then repeat the same corpus
   against real build/dist outputs and the classic browser bundle.
   Exercise one/multiple static applications and separate evaluated
   declarations, real JS mutation and strict declaration consumption.
   Run `make check`, compare workspace/staged diagnostics, execute
   the Book fixtures, and rerun the official size recipe. Report the
   actual unsupported positions and pinned producer profiles. A budget
   overrun or a proof requiring wider syntax or trust returns to the
   Operator before proceeding.

## Version history

- 1.1 · 2026-12-21. Slice 01 established local qualified arm behavior and
  surfaced the need for a temporary 98 KiB browser cap. The Operator
  approved the cap after the first pinned gate failed. Keep the
  [packaged-size audit](../artifacts/browser-packaged-size-backlog.md)
  queued and retain the nested pattern, guard and composition scope.
- 1.2 · 2026-12-21. Opened Slice 02 from the promoted Slice 01 pair.
  Nested coverage precedes guard fallthrough and the paired Book lessons.
  The approved 98 KiB budget remains in force.
- 1.3 · 2026-12-21. Closed Slice 02 locally at 100,530 gzip bytes under the
  approved temporary 108 KiB cap. Preserve the packaged-size audit and
  inherited native guarded-formal limit. Slice 03 retains its planned scope.
- 1.4 · 2026-12-22. Opened Slice 03 on the promoted Slice 02 pair.
  Check both producer profiles before selecting the validation witness.
- 1.5 · 2026-12-22. Slice 03 exposed invalidation leaking across
  mutually exclusive bodies and missing expected types in result arms.
  Both repairs landed on the release branch. Retain the named controls
  with their sources and oracles because the original Slice 02 matrix
  was unavailable. The slice sequence and proof contract are unchanged.
- 1.6 · 2026-12-22. Verified Book deployment. Held arc acceptance on
  typed bindings before the final expression of `do` in selected arms.
- 1.7 · 2026-12-22. Authorized the bounded PA-03 repair and PA-04 replay.
- 1.8 · 2026-12-22. Closed the local proof envelope after the typed-prefix
  and embedded compiler corrections. The previous publisher pins stand.
- 1.9 · 2026-12-22. Integrated the final corrections and verified hosted CI.
