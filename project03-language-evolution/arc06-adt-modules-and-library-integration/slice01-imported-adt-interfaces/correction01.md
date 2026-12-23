# Correction 01 · static requests and loader instances

The first [review candidate](review-candidate.md) passed the full local
suite, publishing checks, six Book fences, extracted files and 26 product
hash checks. Keep those results as evidence for that candidate only.

Two additional end-to-end trials require changes before acceptance.

1. Give the native compiler a graph with no imports and compile an
   ordinary named reexport from a file. It emits an ESM request absent
   from the graph. Public checks a regular reexport, but its kernel
   escape forms bypass both import and reexport checks. Verify both
   spellings on all readers with and without the exact route. Ordinary
   value forwarding must remain usable without creating ADT metadata.
2. Load identical producer bytes under the original URL, an alias with
   a redundant path component, a query and a fragment. Native producer
   checking can report a different owner for the source export because
   another module with the same declaration name was installed first.
   Limit current declarations to actual current-source ordinals and
   revalidate each selected producer's reachable graph. Verify the alias
   shares its singleton, the other instances differ and exactly three
   producer evaluations occur at runtime.

Use the isolated `p03-a06-li01-correction` worktree from `c4e40516`.
Native and Public CC own their existing scopes. The coordinator adds the
CLI loader test. Preserve the original CDC cohort and run it on the
corrected staged products with the added requests. Keep independent
acceptance and M1 implementation held until the results are reconciled.
