# Additional independent frozen consumer replay

Reviewed candidate cc4adeee93da8620629cd8be5e4465fba2b8666d, tree
f1a3bc68b5957ec15b234a2d7939c91dcf98b2d7, parent
54de31b4bd6442c6fbba70f7d0f21a395893e0d9, against frozen published
ba2c6d8d6760b7caae99bdbf82f8a04bbb8ec7f7 outputs. No consumer regression
found in the assigned replay. This is additional independent consumer evidence,
not a claim to have run the canonical source gate or local timing.

## Execution ownership and pins

All execution and writes used this owned directory:
`/private/tmp/lykn-s08-independent-replay.t333VenJ`.
The assigned source worktree was read only; initial status was clean and HEAD,
tree and parent matched the requested pin. No build, Cargo command, Git mutation,
planning edit, source edit, release edit, or other scratch-tree write was made.

Copied unmodified executables:

- before-ba2c SHA256 9214f987a605cbdf5d75c027053a7dd20dca06e91d520d8d9e1cc018eb66883c
- candidate-final-cc4adeee-lykn SHA256 305988483447aa8c4d6f68158485feeddb73af591cde9c3ea610e60973f78e0e

The six fixtures, capture/comparison Lykn tools, frozen baseline outputs and
three probes were copied from the original independent reviewer scratch
`/private/tmp/lykn-s08-nested-cdc.r6opD3o2`. That provenance is retained rather
than represented as newly authored fixtures. Only runtime-controls.lykn is new
evidence logic; its JavaScript is compiler generated. No Python or handwritten
JavaScript was executed/authored.

## Reproduced results

- 30/30 native routes (six fixtures times check, file, strip-file, kernel JSON,
  stripped kernel JSON) exit 0. See capture-final.log and per-route receipts.
- 28/28 artifacts compare byte-identical with frozen published base: 24 JS and
  kernel JSON artifacts plus four declaration files. See compare-final.log.
- 30/30 warning-line multisets match frozen published base. The comparator
  sorts complete warning lines and preserves repeated lines.
- 8/8 actual final ordinary checked/stripped JavaScript executions exit 0 and
  match expected stdout: linked-ordinary-regions `42`; class isolation
  `[2,40,40,3,41,40]`; condition isolation `[3,42,40,42]`; raw default `42`.
- ordinary-escaped-loop-control, ignored-class-member-probe and
  escaped-loop-owner-probe each compile 0 with both frozen binaries, with
  byte-identical JS. Only the ordinary control was executed: both before/final
  run 0 and print `[3,40]`. The nominal probes are compilation/output controls,
  not runtime owner-resolution proof.

All successful runtime and probe receipts are in candidate/ and summarized in
runtime-controls.log. Deno version used: 2.9.6 stable aarch64-apple-darwin,
V8 15.0.245.2-rusty, TypeScript 6.0.3.

## Focused source inspection

Read iteration07 and held-review findings, the exact three-file held-to-final
diff, and surrounding raw-expression/loop/class code and tests. Read-only
visitors now take shared owner maps and pass those borrows to ordinary operands;
mutable sequence isolation remains explicit. Raw classification queries the map
through scope_plan_with_shadowed instead of allocating an ordinary-name list.

The numeric-loop route explicitly includes kernel:for; the revised witness has
no outer LoopAlias, verifies positive owner flow inside the loop, negative
restoration afterward, and reads the actual retained raw annotation. The
for-of witness checks incoming owner in the iterable and an ordinary binder in
the body, and verifies the retained explicit kernel head. Binding/resolver
projections include the escaped iterable-loop spellings. The ignored-member
test inspects the actual typed function under a Raw member head and asserts its
former executable locator has no owner. The production Raw branch no longer
walks that data; native emit_class_member returns on a non-atom member head.
No additional blocking concern was established in this focused source pass.

I did not execute the private Rust owner tests, canonical make check, broader
header/field matrix or performance witness: those remain the original assigned
reviewer's independently owned evidence. No full-audit claim is made.

## Commands and attempts

The frozen before binary compiled capture-nested-candidate.lykn,
compare-nested-held.lykn and runtime-controls.lykn to candidate/*.js.
Actual calls:

```sh
deno run --no-config --allow-run --allow-read --allow-write candidate/capture-nested-candidate.js ./candidate-final-cc4adeee-lykn
deno run --no-config --allow-read candidate/compare-nested-held.js
deno run --no-config --allow-run --allow-read --allow-write candidate/runtime-controls.js
```

Capture/runtime child process caches were directed to owned scratch deno-cache,
tmp, xdg and npm. No additional compiler dependency was needed.

New helper preparation had two compile mistakes and one helper-runtime mistake:
an extra closing parenthesis (tool receipt: unexpected ')' at 10:3), then two
unsupported array-literal method receivers (runtime-helper-attempt02.stderr),
then an incorrect helper return assertion :promise against a resolved string
(runtime-controls-attempt01.log/.stderr). Corrected to named arrays and
:returns :string; final helper compilation and full execution exit 0. These
are reviewer helper errors, not candidate failures. Earlier receipts were kept.

No timing was attempted, per root's direction to avoid concurrent measurements.
