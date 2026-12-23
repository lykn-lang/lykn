# S03 final verification recipe

Use the private worktree for the exact closing revision. The 21
source hashes in lead/source-pv04.sha256 cover every changed file
relative to release `9829360d`. Compare the path set with Git.
Check the hashes at the compiler root both before and after the runs.
The local tools are Deno 2.9.6 with 2.7.7 selected for the classic
build and DD-37. Keep the Book on `4f85bf6`. No publication or Git
writes are needed for replay.

1. Run make bundle-size-check with the classic Deno. Run make
   fresh-artifacts and bin/lykn dist. Run bin/lykn build --browser
   with the classic Deno. Compare the four copies of compiler.js,
   expander-core.js, producer-build.js and surface-type-context.js
   across packages/lang, the embedded mirror, build/lang and dist/lang.
   Check the CLI and default bundle as locally built products. The
   binary may vary with paths and platform.
2. Repeat the [direct](direct-builds.md) and [generic](generic-builds.md)
   probes on the final build and dist, including the separate runtime
   consumers. Execute routing/normalized.lykn in both configs after
   compiling with the CLI. The controls exercise the S02 export lookup
   at two boundaries without collapsing a local Lykn binding.
3. Extract the independent closure archive in cdc/pv03 and follow
   its reproduction notes. Recreate any absolute identities on the
   replay host using its Lykn request generator. Preserve the query
   and fragment. Work from the packet's lead/routing with the copied
   receipt.lykn one directory up. Compile build.lykn to build.js and
   run it with the staged dist config, cached-only, read access to
   the parent scratch directory and write access only to a fresh
   relative output directory named as its sole argument.
4. Compile use.lykn and bindings.lykn and place their JS in the new
   directory. Execute each with Deno --no-config --cached-only. Repeat
   on copies of the independent native shared products and run deno
   check on consumer.ts with those files. The ordinary control lacks
   the companion exports. Its failing bindings probe is intentional.
5. Compile parity.lykn and run the result with each stage's config,
   cached-only and read permission limited to the unpacked cdc/pv03.
   It builds each of the five checked native request sets under the
   Public issuer. It pairs each product with the corresponding native
   wire under the same module IDs. Align only the set of modules by
   ID after checking cardinality and uniqueness. Verify against the
   fresh Public receipt and JS. All 18 reachable graphs must agree.
   A matching interface grants no cross-compiler receipt authority.
6. Run the [browser check](browser-check.md), make check, make
   test-publishing and bin/lykn test --docs on the Book's
   src/part3/chapter16/6-module-design.md with --fence lisp.
   Keep local verification distinct from CI on the published base.
