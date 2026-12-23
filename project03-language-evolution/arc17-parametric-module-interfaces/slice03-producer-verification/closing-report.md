# Producer verification · December 23, 2026

**PV-01 through PV-04 accepted privately** on
`86eccc3633abb76abc2061177de87835f9fb7fba`. Native and Public now
build and verify explicit ADT producers and named forwarding modules
without running the dependency. For example, a Receipt imported
through a barrel as Bill retains its defining token, constructors,
parameter slots, singletons and field policy. A second installation
remains distinct. Evidence belongs to one compiler instance. A changed
input or product requires rebuilding or rejection.

[Independent review](cdc-verification.md) passed after two corrections.
The [local gates](integration.md) and [in-app browser checks](browser-check.md)
passed on the same 21 source pins. [Replay instructions](replay.md)
cover both compilers and real staged files. The [retrospective](cdc-retrospective.md)
records remaining tooling questions.

The public release and Book still contain the [previously promoted
reader work](../artifacts/reader-promotion.md). The new compiler code
remains private. The resolved graph takes trusted loader decisions as
inputs. It handles the bounded relative JS and MJS routes in the
[closure contract](closure-contract.md). It does not discover actual
installations itself. Public supports checked JS. Native also emits
stripped output and branded declarations.

**S04 is next.** See the [consumer handoff](handoff.md) for actual
loader integration, typed source use, compile-only opt-in browser
packaging, executable examples and documentation. Project11 reception,
imported helper guarantees and compatibility rehearsal remain open.
