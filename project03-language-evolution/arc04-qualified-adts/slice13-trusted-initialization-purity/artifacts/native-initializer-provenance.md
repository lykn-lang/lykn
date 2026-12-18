# Slice 13 native initializer provenance and writer emission

2026-12-18. The [second native assignment](../cc-prompt-iteration02.md)
passed its placement and forgery gate on the private branch
`codex/s13-trusted-initialization-purity`. Luna 6 High implemented
the increment. Sol 6.1 High independently reviewed the source and
replayed the real CLI and Deno controls.

The accepted branch tip is `720c9027ae2a7850c2674b4b505e8bfec07f0d00`.
Its source tree `f854d9ea20f011f82df18ffda4d3f2a7936ba4b2` is identical
to the independently tested and canonical-tested `4761ea30f6c1e2c0f107f94da6eb5232e5923003`.
Two unpublished commit messages were corrected to carry contiguous
co-author trailers. Both commit trees were verified byte-identical.
The cited-path gate passed again on the final tip. Independently exercised
debug CLI SHA-256:
`55774442dc1a26905222e8f1f0338a1e9bd3cb32aa261ca5a277af96fb0af40d`.

## Verified native boundary

`lykn build --with-stable-intrinsics` selects the private native writer
for checked `.lykn` inputs in runtime packages. The isolated generation
receipt uses `emission: native-adt-initializer-pure-v1`. The checked Source
entry passes an analyzed unit into a closed emitter-to-writer call. The
producer marks its own two top-level declaration heads by source ordinal
and role. Name/export rewriting and intrinsic lowering preserve the private
carrier. The writer rejects missing, duplicate, misplaced and malformed
marks and consumes the validated declarations while writing JavaScript.
Regular emitters, public AST/JSON results and the raw writer do not expose
or activate the carrier. Strict Source eligibility is enforced by the native
CLI caller.

The opt-in fixture group has four activated owners and eight hints total.
Each hint immediately precedes exactly one owner allocation call or outer
namespace IIFE. Representative generated lines:

```js
const __lykn_adt_v1_owner_Outcome = /* @__PURE__ */ lyknIntrinsicSymbol0();
const Outcome = /* @__PURE__ */ (() => {
```

User constructor applications, Symbol calls, direct and macro-emitted user
IIFEs, inactive flat cases, nested calls, ABI projections and intrinsic
support have zero hints. The test group covers direct public and private
activation, macro-generated Source activation, an earlier rewritten inline
export, actual shadow-root `data:` imports, raw `.lyk`, tooling and
macro-module packages. Ordinary build, compile, portable kernel JSON and
dist replayed byte-for-byte against the isolation baseline where compared.
DTS bytes and real Deno output matched. Runtime controls exercised argument
and dependency log order, fielded payload values, exported singleton/case
identity, and stable host write rejection with no successful generation.

A Lykn driver injected plausible authority fields into real native kernel
JSON, copied the forged namespace head, transplanted it to a user IIFE
parsed by the maintained reader, serialized and reparsed it, and fed it to
the maintained JavaScript writer. This produced zero hints and preserved the
user IIFE effect. The independent review also exercised the maintained
format/read round-trip. Macro positives use a real fieldless type;
quoted strings/typed fields and flat inline macro export compatibility
had baseline fixture limitations. The separate formatted-kernel frontend
trial hit the frontend’s parameter classification. Raw writer evidence uses
the maintained raw writer, and the native `.lyk` bypass uses valid raw input.

## Validation and remaining work

The first canonical run found that inline marker storage enlarged `SExpr`
and triggered Clippy, along with a test clone lint. The correction uses
compact private storage with no pointer-based authorization. Canonical
verification uses real loopback for the existing plugin permission test
after a restricted run hit `Deno.listen` sandbox denial. The canonical
suite includes its existing package dry-run checks.

This receipt supports the native writer portion of TI-01, the placement
portion of TI-02, and the tested runtime controls in TI-03. TI-01 through
TI-05 remain open for broader route/composition, actual app bundle removal,
and the paired Book work. The next removal gate examines projections and
the separate host-support graph using the pinned real bundler. No optimizer
or app bundle-removal trial, Book implementation, promotion, publication,
push or Python execution occurred in this increment.

## Reproduction receipt

- Focused source tests: `native_initializer_writer_rejects_lost_duplicate_and_malformed_roles`,
  `stable_host_writer_marks_only_authenticated_activated_initializers`,
  `ordinary_kernel_json_and_recycled_plain_ir_have_no_native_hints`
  and `stable_host_application_compiles_macro_adts_and_preserves_real_deno_trace`.
  The source-module integration suite passed 13 tests and replayed the
  separate generation, late failure, unchanged source and dist boundaries.
- Canonical `make check` exited 0 using Rust 1.97.0 and Deno 2.9.6.
  Rust tests and Clippy passed. The JavaScript/Lykn suite passed 1,803
  tests and 104 steps. Documentation passed 491 examples.
- The coordinator's separate application controls, emitted-output
  inspection, forgery replay and full-gate logs are in the local run
  directory `/private/tmp/lykn-s13-native-writer.KeeXHiFL`.
