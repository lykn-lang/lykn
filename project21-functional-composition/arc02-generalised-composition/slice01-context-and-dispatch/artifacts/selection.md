# Choosing a continuation

At 692c6bdd, the first question is what a name denotes. The second is
which implementation satisfies a call. The release can already answer
the first through an explicit import. The second needs a language decision.

## CT-04 comparison

| Approach | What the probes establish | Limit |
| --- | --- | --- |
| Pick a local family-specific function | The same two names work separately for three owners. Typed closures can be saved and reused. | One such definition cannot pick among families in one scope. Duplicate declarations already fail. |
| Supply an implementation | A single checked `join-using` accepts three pre-specialised callbacks in one scope. | Its `M` and `N` name complete types. A checked Option → Writer bridge works too. Valid for an adapter, insufficient as proof of a single context. |
| Import the names lexically | Aliases of three ordinary arithmetic exports run with the chosen spellings. Unbound shifts keep their JavaScript meaning. | This proves name lookup only. No implementation search occurs. |
| Select statically by owner | Proposed below. Both operators need the same evidence, including for imported user types. | Requires new checked evidence and negative controls. No such mechanism is delivered here. |

A runtime registry or tag switch cannot give the caller the required
static guarantee. It would also introduce global state or close the
universe of contexts. A general type-class system is a much larger
commitment. Start with one relationship and test its limits.

## Proposed boundary for review

1. Opt in lexically to the three operations. Keep normal lexical shadowing.
   Without the import keep ordinary `>>>` and `>>=` shift semantics.
   Inside its scope treat an operator binding as a callable even on bad
   input. Never retry a failed call as an arithmetic operation. Select no
   package path or new surface grammar yet.
2. Resolve a single implementation authorized by the nominal type owner,
   using the proven first operand of `>>=` or first stage output of `>=>`.
   Require the implementation to be visible. Keep reexports of the same
   identity coherent. Reject absent, conflicting, ambiguous and unproved
   evidence at compile time. No guessed context from constructor text.
3. For fixed context F, check `F<A>, (A → F<B>) → F<B>`. The owner
   identifies the changing payload slot and fixes the other arguments,
   including Result's E. An explicit error adapter runs before the join.
   Permit any library to supply this capability for its own type.
4. Capture both stage expressions once in source order on construction.
   On invocation evaluate the first stage once, then invoke the owner's
   bind with that value and the saved second stage. Option and Result
   may skip the second stage. Writer accumulates left notes before right.
   An owner's rules govern continuation count. Require agreement with
   direct owner calls, including failure identity where specified.
5. Lower to direct calls or equivalent lexical closures. Check native,
   stripped, Public and browser, module declarations, imports, nested
   calls, shadowing, renamed exports and diagnostics. Test missing and
   conflicting evidence, unchanged shifts outside the import, zero unused
   payload and the 120 KiB compiler cap. No implicit registry or repeated
   evaluation of stage expressions.

This is a recommendation for Duncan. Project03 owns compiler changes.
Project21 retains consumers and the comparison. Project11 owns public
Option and Result packages. The arithmetic import control, cross-family
bridge and current name failures do not discharge any resolver gate.
