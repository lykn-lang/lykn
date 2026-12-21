---
project: project03-language-evolution
arc: arc15-frozen-outer-adt-producers
status: complete
version: "1.0"
planned-release: null
---

# F1 · versioned frozen-outer ADT producers

The Operator approved the plan and opened Slice 01 on 2026-12-21.
[Slice 01 verified privately](slice01-monomorphic-producer/closing-report.md).
[Slice 02 verified privately](slice02-monomorphic-exports/closing-report.md)
with real JavaScript and TypeScript consumers of the versioned package.
Slice 03 receives both monomorphic proofs and owns applied composition
before L3 can proceed.
[Slice 03 and the composed F1 arc verified privately](closing-report.md).
The [L3 handoff](slice03-applied-producers/artifacts/l3-handoff.md)
records both producer profiles and the next entry gates.

Give a qualified ADT producer an explicit, versioned build profile that
freezes each completed case before its first escape. A producer can hand out
`Reading:Recorded` knowing the case's stored measurement reference will
stay put. A caller with an alias to the measurement can still change the
measurement itself. A replacement case comes from the constructor and has
its own identity.

F1 delivers the producer evidence required by [L3](../arc14-applied-adt-matching/arc-plan.md).
It receives [IM-05](../../project11-adt-research/arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/representation-decision.md)
and the [accepted per-owner compatibility contract](../../project11-adt-research/arc03-parametric-type-contract/slice04-integration-and-staged-delivery/artifacts/interface-contract.md).
Use the [L2 promotion](https://github.com/lykn-lang/lykn/blob/5d088382acb3bd4b05a2d9103365a7a422cbd419/project03-language-evolution/arc13-local-parametric-construction/artifacts/promotion-receipt.md)
at compiler `c11e41bf` and Book `60da4c0`.
See the [release preflight](artifacts/preflight.md) and [ledger](ledger.md).

## Producer contract and activation

- **Select at the defining build.** The build passes one closed profile
  selection to source analysis, runtime emission, and declaration output.
  For the first trial, select the defining declaration explicitly in an
  isolated producer build. Resolve it to the original local declaration
  identity before checking macros, aliases or exports. Keep ordinary builds
  on v1 and preserve flat legacy constructors. A caller's use of a qualifier,
  import, alias or annotation supplies no profile selection. Reject unknown
  versions and unresolved selections before emitting any candidate output.
- **Use the agreed v2 identity.** Runtime ABI `lykn.adt.v2` pairs with
  `{id: "lykn.adt.producer", version: 2, capabilities: ["outer-case-frozen"]}`.
  Keep the existing hidden symbol-key convention and one fresh owner token
  per evaluated defining declaration. Exports in the public-owner slice
  use version-distinct owner and case bindings. Reserve v1 ABI names
  for v1 producers and verify the actual v2 ESM export surface. Re-exports
  carry the actual producer's identity and profile through their selected
  bindings.
- **Freeze inside each constructor.** Build the ordinary case object and
  its descriptors with the existing compiler-owned host references. Complete
  the owner brand, tag and declared fields before freezing and returning.
  Tag and payload fields remain own enumerable data properties. Each is
  non-writable and non-configurable. The hidden brand retains its current
  descriptor. Close the outer object to extension and retain its ordinary
  prototype and zero-field singleton identity. Preserve the caller's actual
  payload references.
- **Use the same profile evidence throughout.** A statically known write
  to a selected outer case must fail at the source write under checked and
  stripped compilation. For unknown writes, the JavaScript object's actual
  descriptors enforce the contract. Scoped aliases of locally produced
  cases can retain the same proof. Imports, copies and arbitrary JavaScript
  remain governed by their own provenance. A failed assertion, an absent
  assertion, or a readonly TypeScript signature supplies no extra evidence
  about the runtime value. Stripping can still admit a bad input; the
  produced outer case still freezes.
- **Isolate artifacts and caches.** Compile each profile into its own
  trial generation. Include profile, assertion mode, source/compiler
  revision, resolved inputs and declaration identity in the generation
  identity. A receipt ties these inputs to the actual JS, declarations and
  exported bindings that were built. Validate reuse against that identity,
  including stale and cross-profile cache controls. Keep trial outputs
  outside ordinary build/dist/publish destinations. F1 provides candidate
  compiler-produced evidence for local L3. M1 owns trusted imported graphs.
  M3 must verify that managed selection rejects unsupported required
  producers before module effects, ahead of a new default or distribution.

Use `frozen-outer-v2` as the proposed trial selector, paired with the
explicit defining-owner selection. Use one profile input end to end and
test that both APIs reject unrecognized values. Settle the native driver
spelling while reviewing the initial slice. Ordinary `strict` and native
`--strip-assertions` retain their existing meanings.

## Slices

| Slice | Delivery and stopping point | Book |
| --- | --- | --- |
| [01 · Isolated monomorphic producer](slice01-monomorphic-producer/slice-plan.md) | Compile an explicitly selected qualified `Reading` in its own trial output. Prove the existing baseline and v2 against both emitters and the real browser route. Verify factory finalization, stable identities, declared-member writes, nested reference sharing and profile isolation before adding exported v2 artifacts. | §10.2 and §14.4. Follow the same measurement across the writable and frozen builds. Predict a failed outer replacement and a successful inner update, then construct a new case. |
| [02 · Monomorphic exports and consumers](slice02-monomorphic-exports/slice-plan.md) | Emit version-distinct v2 owner/case names, consistent declarations with readonly outer fields, and real isolated package fixtures. Replay raw JS and strict TypeScript users, loader-distinct identities, aliases and real forwarding of v1/v2 producers. Keep default staging and managed negotiation as separate controls. | §14.4 links the local replacement example to §16.6, where a real consumer loads the trial producer. |
| [03 · Applied producers and L3 handoff](slice03-applied-producers/slice-plan.md) | Compose selected frozen producers with the admitted L2 Option/Result surface. Replay the original construction matrix, erased type applications, regular recursion, unchanged field reference identity, and the deliberate writable mutation controls. Compose both profiles against real workspace and staged outputs and pass the full compiler and Book gates. | §10.8 runs the same typed `Option` construction under both profiles. Show one shared `None` per owner and a fixed field that holds a changing reading. |

At each checkpoint preserve ordinary objects and flat constructors, baseline
qualified exports, and documented writable cases in Chapter 10. Pair
Guides 04/05 with the exact profile and operations that are verified. Verify
candidate Book fences under their real producer configuration and keep
default release doctests runnable. Render HTML and EPUB and check the
cross-links and code in the in-app browser.

## Evidence before opening and before L3

1. Pin the next source and Book tips. Census case-field writes across Lykn,
   JS/TS, generated consumers and the Book. Distinguish legitimate legacy
   tests, genuine migration sites, alias writes, reflection and host objects.
   Reuse existing Arc10 proof machinery for attributable writes. Review
   the selected mutation envelope and real verification oracles before
   enabling enforcement.
2. At the monomorphic checkpoint, run native `check`, checked and stripped
   output, strict Public and actual browser compilation. Execute the
   output. Check cold embedded expansion and compiler-owned host capture
   across ordinary and lexically shadowed cases. S13's stable-intrinsics
   optimization is still private at the baseline. If it is promoted before
   composition, replay the actual supported mode as an orthogonal check.
3. Compare local build/dist and classic browser output, then run
   `make check` and the unchanged 96 KiB bundle gate. Measure browser size
   at the first working monomorphic checkpoint and again at close.
   Record exact new and old artifacts, assertion modes, local and packaged
   acceptance evidence, and any failure before claiming F1 provides the
   L3 prerequisite. A budget overrun or missing compatibility boundary
   returns to the Operator before the implementation widens.

Autonomous Mode uses Sol 6.1/high CDC and Luna 6/high CC. Assign the two
emitters independently after fixing the profile and proof oracles. Require
an independent replay of the same pinned compiler and Book candidates.
Write probe drivers in Lykn and use real JavaScript and TypeScript consumers
for ABI checks. Record closure before requesting L3 implementation or any
release promotion.
