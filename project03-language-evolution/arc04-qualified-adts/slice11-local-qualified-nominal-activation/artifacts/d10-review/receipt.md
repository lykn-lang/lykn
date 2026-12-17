# D10 independent private fixture review — PASS

2026-12-17, Sol 6.1 High. Exact reviewed commit:
85dbb48207edc5215374f502618fc32b85e2df95, parent
48a05c9b95b7e436f3c3b24458b6e6847ff62b46. Read complete assignment,
author receipt, all five fixture diffs and surrounding fixture behavior, existing
native/Public/embedded oracle definitions and relevant legacy controls.
No product/plan/ref writes, reverts, Python, mocks or promotion.

## Scope and finding disposition

Exactly the five assigned fixture files change. No compiler, mirror, activation
probe, inline-exported fixture or harness/oracle file changes. In the recursive
fixture, original Option :any payload deliberately remains :any; false, 0, empty,
null, undefined and structural obj cases remain. Genuine positive nominal
instances receive the original getter bodies on configurable payload properties.
Wrong outer remains a plain foreign object; wrong-inner uses nominal outer with
the original invalid inner object. The full original getter order remains
outer.value / inner.value / wrong.inner.value, with object.child selected once.
Macro source names, private-lookalike ordinary bindings and actual macro calls
are preserved. Tail changes only qualify the two conditional forms; completion,
cleanup and abrupt-tail assertions remain. Type DSL compile-string assertions
before Color are unchanged; only runtime consumers migrate.

No blocking source/oracle finding remains in D10. The author's newly authored
native-kernel-writer.js orchestration helper did not follow the assignment's
Lykn-helper instruction. Root explicitly excluded it from accepted proof and
independently replayed with a Lykn driver. This reviewer also wrote writer.lykn,
compiled it with the actual native CLI, and replayed the real maintained writer.
Accepted evidence below does not rely on that JS helper or invent an exception.

## Personally executed evidence

Archived exact five committed fixtures via git archive into this directory.
Used accepted D06 optimized ../lykn-d06 (SHA-256
436c26752278613ed7b85eaffe62da1385fd89af54e40970167a86607304727c),
actual Deno 2.9.6 at /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno,
DENO_DIR=/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno,
XDG_CACHE_HOME in this directory, and the actual fixture-author scratch project's
normal macro/test package mappings when needed. No source implementation changed
between this binary and D10; D08/D10 commits are docs/examples/fixtures only.

- Native checked compile+real Deno execution: recursive patterns, macro hygiene,
  unexported fields, tail runtime — four pass, empty runtime stderr.
- Recursive output is the full unchanged original oracle, including every falsy,
  zero-case, guard, getter and ordinary structural result. Hygiene prints exactly
  [[[[90,91],5,42]],[[90,91],6,42],[[90,91],7,42],[[90,91],8,42],[[90,91],9,42]].
  Fields prints exactly [42,["getter-text",29],["a","b"],"guard-fallback"].
  Tail prints the five original settled/tail-matrix/logical/formal/pattern pass
  lines, retaining cleanup,check:42,check:2,check:1,check:3,local order.
- Native checked kernel JSON -> actual maintained JS compiler writer -> Deno:
  all same four cases pass and stdout byte-compares to native checked output.
- Native stripped kernel JSON -> actual maintained writer -> Deno: recursive,
  hygiene and fields all pass and stdout byte-compares to the same original
  oracle. These are personally executed stripped writer runs, not author claims.
- Actual canonical Public Source: recursive, hygiene and fields compile and run;
  all three stdout files byte-compare to native and their unchanged harness oracles.
- Actual type_test.lykn compiles with its real macro package context and Deno
  test runs all 15 tests, zero failures. This includes retained flat compile-string
  assertions as well as migrated nominal runtime cases.

The first type compile used the archived file's scratch-relative context and
correctly could not locate its testing macro package. After confirming the exact
archived file byte-equals the author's actual source file, reran the real CLI with
--source-context-path pointing at that real test/surface/type_test.lykn; its
normal package resolution succeeds. No package or loader was fabricated.
The initial comparison command accidentally ran from the product cwd and could
not find relative output files; the subsequent three absolute-path cmp commands
all passed. Neither failed setup attempt is counted as a product failure/pass.

Representative exact command shapes (root = this directory):

```
PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH DENO_DIR=/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno XDG_CACHE_HOME=<root>/xdg ../lykn-d06 compile --kernel-json test/fixtures/semantic-roles/adt-pattern-correctness.lykn -o patterns.kernel.json
DENO_DIR=/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run -A --cached-only --no-lock --config ../public-config.json writer.js patterns.kernel.json patterns.writer.js
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --no-config patterns.writer.js
```

writer.lykn imports actual lang/compiler.js, reads native JSON, calls its compile,
and writes returned JS. It is orchestration only. Public uses existing
../public-compile.lykn with canonical actual-source mapping. Retained .js files
are generated by actual compilers. All kernel JSON and stdout/stderr files stay
in CDC scratch. The full type test command/log is retained in types.log; its
runtime uses the actual fixture-author project.json mapping for testing/helpers.js.

## Limits

This review independently covers the changed fixture semantics and the named
real routes above; root owns the final newest-upstream make check and remaining
writer/embedded/browser suite composition. Root separately reports all five
checked writer routes, macro/recursive/fields stripped routes, baseline old-file
stdout equality, and real full/embedded harnesses. Those are separate evidence,
not rebranded as this reviewer's execution. No new default activation, public ABI,
S12/S13, budget acceptance or whole-slice closure follows from passing fixtures.
