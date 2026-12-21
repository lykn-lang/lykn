# F1.2 independent review retrospective

The final isolated export checkpoint passes on 9ff3fcae. Parent's cleanup
ownership review and the independent consumer matrix tested different claims;
functional green on acdde5f2 did not close the filesystem finding. Preserve
that distinction when a narrow implementation correction follows broad tests.

Declaration correctness and package delivery need separate consumers.
Direct-file TS requires a link to the actual emitted declaration; it cannot
establish package metadata resolution. Real scratch node_modules copies let
Node, Deno and strict TS verify conditional import/types delivery without a
type hint. Forwarding tests checked original identity, not just export names.

Same-shaped wrong-owner cases made the nominal negative discriminating.
Unselected writable v1 owners caught accidental module-wide capability
promotion. Both v1/v2 assignment directions were checked alongside successful
referent mutation, so readonly outer slots did not stand in for deep freezing.

The initial edge harness expected native check to hold selected public exports.
The final route supports them. Correcting that expectation and replaying all
35 routes avoided reporting six stale expectations as compiler defects. The
first cleanup test invocation likewise matched zero tests in lib.rs; only the
subsequent exact main.rs test with one passed test counts as reproduction.

Before/after fingerprints found an unintended Deno lockfile in the earlier
stage. All original files remained unchanged, but that was weaker than a
stable complete tree. Adding --no-lock to every configured child invocation
restored the intended control. Final manifests match all 245 files. Keep
compiler input stability separate from successful functional outputs.

The cleanup correction is bounded and exercised through the real compiler
unit and filesystem. The copied test binary avoided rebuilding or interfering
with parent's full gate. Portable PATH Node selection was separately replayed
after removing a machine-specific executable path from the helper.

[Reproduction instructions and decisive receipts](artifacts/replay/independent/README.md)
remain with the independent evidence. Parent owns browser, Book/full gates and
promotion; applied producers, trusted interfaces and L3 handoff retain their
own gates. No broader methodology or contract change is required by this close.
