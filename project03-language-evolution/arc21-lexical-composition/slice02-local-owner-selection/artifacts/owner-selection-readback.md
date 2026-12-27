# LC-02 / GC-02 · declaration review readback

2026-12-26. Sol 6.1 High CDC directed a fresh, fork-none Luna 6 High CC.
This is the joint review-input contract and conclusions for LO-01 / TF-01,
not closure of either slice. Lead owns planning disposition, Git, the operator
gate, cross-compiler follow-up and archival.

Source home is `lang/.worktrees/p21-a02-composition`, branch
`codex/p21-a02-composition`, commit `d0ef1e3d2c3f772af21d4e8ea36303365af81824`.
The clean task worktree and release CLI hash
`d0c3580117865373cbd116390e611dbbec3ee172d678802fb0ec8f98af3282d0` were
independently confirmed. This assignment follows both exact-SHA green hosted
promotion gates. The paired slice plans, ledgers and prompts govern; the
earlier grammar/examples retain their own revisions.

## What current named functions establish

CC's `joins-2.lykn` defines three ordinary named generic joins together.
Each accepts a value and exact continuation; each returns the continuation's
context. It changes number payloads to strings, retains Result's string E,
and combines Writer's notes as `f` followed by `g`. A named generic
`option-step A` also specializes at its call. Typed local callback bindings
supply the concrete changing steps. `saved-1.lykn` additionally saves a
reusable Option composition using the earlier continuation-first private
helper. These are explicit calls, never simulated automatic selection.

CDC independently checked a fourth owner, `Verdict<E,T>`, whose changing
payload is slot 2. `join-verdict E A B` relates its number input to a named
generic continuation and then a generic number-to-string step; E remains
string. This is a direct signature proof that a leading payload assumption
would be wrong. CC's separate `Logged<Notes,T>` example similarly changes
slot 2 but replaces notes; it does not demonstrate Writer accumulation.

Native execution succeeds. The lead's actual Public/browser replay of
CC `joins-2.lykn` and `saved-1.lykn` refuses argument 1 of `join-option`
for missing proved type in their original order. Lead then isolated matching
forward-reference and delayed-match proof differences on both compared release
revisions and staged the inputs/uses. Those distinct staged examples pass
native, stripped, Public and browser with the same output; original failures
remain preserved. Lead is routing the order-sensitive proof difference as
D-2612-CORD. Do not describe the original native packet as cross-backend
success or promote its direct program order as a universal recommendation.

## Concrete grammar question for Duncan

Current callable definitions can remain ordinary. This type-local association
is a **proposed, unsupported spelling**, represented by CC's concrete refusal:

```lykn
(type (Option T)
  :constructors ((Some :T value) None)
  :implements (>>= join-option))
```

Today it fails at the extra clause: `type accepts only one :constructors
clause`. That proves lack of syntax support, not the validity of any mapping.
Earlier separate `(implements Option (>>= join-option))` and function-clause
sketches remain alternatives for comparison. No declaration form is selected.
The consumer import spelling is already settled; owner association, dispatch
and diagnostics still require Duncan's review.

Any eventual association must prove, rather than guess, this relationship:

| Owner | Input and callback | Output | Fixed information |
| --- | --- | --- | --- |
| Option | `Option<A>, A → Option<B>` | `Option<B>` | Same nominal Option owner |
| Result | `Result<A,E>, A → Result<B,E>` | `Result<B,E>` | Same owner and same E |
| Writer | `Writer<A>, A → Writer<B>` | `Writer<B>` | Same owner; notes field remains string |
| Verdict | `Verdict<E,A>, A → Verdict<E,B>` | `Verdict<E,B>` | Same owner and slot-1 E |

The mapping must identify a single changing owner slot from A in the callback
input and B in its result. Every other owner argument stays identical; a
function/type/constructor name or runtime tag supplies no evidence. Require
one visible implementation of the exact generic relation, checked body and
nominal owner, with absent, conflicting, ambiguous or unproved evidence refused.
Call-site inference alone does not establish an owner-authorized association.

One proved bind mapping can supply the semantic basis for `>=>`: save two
stages and use the mapped bind on the first stage's result with the second.
Still prove stage input/output agreement, same owner and fixed slots at each
call; capture stage expressions once in source order and call the first once
per invocation. Preserve the owner's continuation behavior, lexical shadowing
and ordinary shifts outside opt-in. Signatures alone do not prove semantic
laws, continuation count, purity or wrapper identity.

## Evidence and held boundary

Raw sources, command streams, exits, initial failures and CC intake/report are
preserved under the source worktree's `target/p21-cc/owner-selection`; CDC's
independent sources and replay streams are under
`target/p21-cdc/owner-selection`. Lead will archive these before making a
durable evidence link. See [interim verification](owner-selection-interim-verification.md)
for exact reproduced scope and source locators. No product edits, Git writes,
new dependencies, Python execution or other non-Lykn research helpers occurred.
LO-02/TF-02 human review and all implementation, resolver, package, cost and
cross-backend acceptance gates remain open.
