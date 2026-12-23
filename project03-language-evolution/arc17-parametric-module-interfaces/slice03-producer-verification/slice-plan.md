---
project: project03-language-evolution
arc: arc17-parametric-module-interfaces
slice: slice03-producer-verification
status: planned
version: "0.1"
planned-release: null
---

# Verify a producer without executing its module

Use the [S02 handoff](../slice02-versioned-graph-readers/handoff.md)
and [entry probe](entry.md). Keep the private M1 branch and the
[opt-in module compiler boundary](../slice02-versioned-graph-readers/browser-entry.md).
The base browser hard ceiling stays 112 KiB. Commit after fetching and
checking heads. Rebase or fast-forward only. Remain separate from
Book publication, the release branch and Project11 acceptance.

## Order

1. Verify the current producer and its build inputs in isolation.
   Do not grant proof by accepting a graph object. Test checked and
   stripped modes, both profiles, exports and private references.
   Keep unwitnessed producer features closed.
2. Extend the opt-in producer to a generic owner. Check declaration
   parameters against source and emit the matching branded JS and
   TypeScript names. Re-read the exact interface through S02. Preserve
   caller-visible spelling and distinguish source identity from type
   arguments. Retain ordinary local controls.
3. Verify the complete closure, forwarding and duplicate installations.
   Change each binding input independently. Exercise both compilers.
   Keep the JS input-only route pure, including the separate browser
   entry. The adapter owns actual build and resolution inputs.
4. Repeat independently against pinned source and outputs. Record
   misses and exact replay evidence in the [ledger](ledger.md).
   S04 owns consumer lowering and documentation. M2 owns any claim
   about a helper result.

[Compatibility and rejection cases](../slice01-interface-contract-and-entry/artifacts/compatibility.md)
remain required across M1. Opening a producer path does not open a
consumer. Start the implementation on a reviewed reader checkpoint.
