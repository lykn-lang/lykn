# Producer handoff for M1 S04

Start with the [ledger](ledger.md), [build inputs](build-contract.md)
and [closure inputs](closure-contract.md). See the [browser entry
proposal](../slice02-versioned-graph-readers/browser-entry.md). A
direct producer has a different role from a source consumer. The
former builds strict, explicit ADT exports and pure forwarding units.
The latter must establish exactly which imports refer to those products
before relying on type arguments or lowering qualified cases.

## Resolution belongs to the loader

A private compiler with no I/O cannot establish where a specifier
would actually resolve on the user's machine. Bind that decision to
the real loader in S04. Supply the exact resolved source, product
bytes, literal specifier, module IDs and compiler inputs at every edge.
Keep query and fragment, aliases, installation identity and the current
module ID. Do not derive an installation from path spelling alone.
Check all inputs again before reusing authority. If the issuing context
was lost, rebuild with the exact selected profile and assertion mode.
Reject conflicting bytes for one physical file. Retain v1 compatibility.
Do not evaluate dependency code to gather evidence.

The current direct producer cannot process arbitrary JS, macros,
executable module bodies, callable exports or a mix of definitions
and forwarding forms. Keep unsupported typed requests explicit.
Private declarations are available to type analysis through the
public payload. Their constructors are not additional public exports.
The mutable and frozen ABIs may appear side by side. Use the identity
and profile of the original definition even after renaming.

## Consumer sequence

1. Establish the native file adapter and trusted host boundary. Add a
   real use site importing Receipt directly and as Bill through a
   barrel. Compare it with another installation. Prove every edge
   including unused ones and test stale substitutions before lowering.
2. Instantiate parameters by lexical identity and argument position.
   Check construction, field projection and imported match behavior
   for checked and stripped output. Cover shadows, aliasing, private
   references and mixed profiles. Use explicit static facts only.
   Runtime owner checks cannot distinguish type arguments.
3. Add opt-in Public and browser compile-only entries and actual
   packaging. Keep ordinary v1 compatibility and the 112 KiB hard
   ceiling. Give v2 callers an actionable selection diagnostic.
   The ordinary browser run function currently forwards only strictness.
   Reject unsupported typed run options before any script execution.
   Prove script handling once, coexistence, mirrors, staging and cost
   separately on each supported route.
4. Repeat the [matrix](../slice01-interface-contract-and-entry/artifacts/compatibility.md),
   including strict declaration consumers and guide and Book work.
   Report imported helper limitations explicitly. Project11 acceptance
   requires its own review. M2 still owns helper evidence and M3 owns
   the broader compatibility rehearsal.
