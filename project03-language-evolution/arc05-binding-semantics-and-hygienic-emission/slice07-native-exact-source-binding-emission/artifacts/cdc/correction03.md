# S07 correction03 independent runtime review

**HOLD.** Sol 6.2 High in the independent CDC role. Checked clean
`6842de1f37be0b67c83369c182ce878fb64e6de2`, tree
`8a2a29ec879b686d276c3ebb0247f1fd8bdd6978`, after explicit exclusive build
handoff. Preserved held predecessor `62229a8c`. Copied the existing
correction03 release executable created by CC's make check release stage
to `lykn-6842` in this directory. SHA-256 is
`5ccd58bbb1a8c3fee4f5bf47c41ce4b99e74e257b8a2136e195e6ac716092891`.
No new build was needed.

All commands below ran directly in `/private/tmp/lykn-s07-cdc-6842.aeXJmG`.
Individual source files contain the exact inputs and each execution retains
its separate stdout/stderr files. The command pattern and exit statuses are
recorded here.

- Candidate compile for each fixture and supporting module was
  `./lykn-6842 compile NAME.lykn -o NAME.mjs > NAME.compile.stdout 2> NAME.compile.stderr`.
- Candidate check of the escaped loop was
  `./lykn-6842 check escaped-loop.lykn > escaped-loop.check.stdout 2> escaped-loop.check.stderr`.
- Runtime was
  `deno run --no-config --no-remote --cached-only --no-npm --deny-net --no-prompt NAME.mjs > NAME.run.stdout 2> NAME.run.stderr`.
- The inert-loop contrast compiled identical source through
  `/private/tmp/lykn-s07-cdc-62229.nrlJ6m/lykn-62229 compile inert-for.lykn -o inert-for-62229.mjs > inert-for-62229.compile.stdout 2> inert-for-62229.compile.stderr`
  and used the same Deno command with `NAME=inert-for-62229`.

| Fixture(s) | Compile/check | Actual runtime or exact first compiler error | Required discriminator |
| --- | --- | --- | --- |
| `flag-bang.lykn` | compile 0 | Deno 0, `[7,7,7]\n`, empty stderr | `[41,41,41]\n` for plain, bare keyword, call keyword index reads of exact parameter `flag!` |
| `hyphen-root.lykn` | compile 0 | Deno 0, `[1,7]\n`, empty stderr | `[1,41]\n` for `some-box[some-name]` |
| `suffix-member.lykn` | compile 0 | Deno 0, `[1,7]\n`, empty stderr | `[1,41]\n` for `box[some-name].value` |
| `nested-bracket.lykn` | compile 0 | Deno 1, empty stdout, `SyntaxError: Expected ';', got ']'` | Correctly resolve both subexpressions where supported, or report the approved opaque ambiguity at the source when unresolved |
| `inert-for.lykn` | compile 0 | Deno 1, empty stdout, `ReferenceError: indexName__lyknName0 is not defined` | `[41,41]\n`. The earlier held `62229a8c` compiles and runs the same source with that exact output |
| `loop-default.lykn` | compile 0 | Deno 0, `99 99\n`, empty stderr | `41 99\n` from the exact local and the separate foreign name |
| `async-inline.lykn` + `async-consumer.lykn` | both compile 0 | Consumer Deno 1, empty stdout, `SyntaxError` for missing `someName` export | Importer reaches public `someName` and prints `41\n` |
| `default-class.lykn` | compile 1 | `2:24: error: class requires at least a name and superclass list: (class Name () ...)` | Invalid initial fixture, retained as an admission rejection. No runtime claim |
| `default-class-admitted.lykn` | compile 0 | Deno 0, `function function\n`, empty stderr | `number function\n`. The admitted fixture includes the required empty superclass list |
| `escaped-loop.lykn` | compile 1, check 1 | `2:9: error: host-contract v2: write to protected slot Reflect.apply` on both routes | Same-exact object-backed loop local accepts and prints `9\n` |

## Source reconciliation

- **NI-04.** The contextual-index replacement at
  `runtime_names.rs:2630–2642` only rebuilds an index when its selected
  allocation differs from raw spelling. The emitted declaration is
  `function probe(flag)` in the first fixture, while all three access
  sites read `flagBANG`. A bound operand also needs rewriting when
  the selected identifier stays unchanged but the contextual writer
  changes the payload's physical spelling.
- **NI-04.** `parse_opaque_member` requires a terminal bracket and uses
  `is_js_identifier_fragment`, excluding a hyphenated source root
  (`runtime_names.rs:2714–2725,2877–2885`). The second and third
  fixtures are admitted and require executable index analysis.
- **NI-04.** The shallow bracket scanner resets start at a nested opening
  bracket, but the reader of those extracted contents later calculates
  coordinates from the first opening bracket
  (`runtime_names.rs:2735–2747,2787–2813`). The nested fixture's emitted
  result shows the wrong bytes changed to
  `box[someName__lyknName0omeName]]`. Keep locations attached to parsed
  regions and avoid rewriting unclassified opaque fragments.
- **NI-02.** Var precollection visits the initializer of an incomplete
  for form (`runtime_names.rs:707–711`). The writer's three-header-operand
  guard (`codegen/emit.rs:773–777`) omits this whole form. The prior held
  compiler's successful contrast isolates this as a correction03 regression.
- **NI-02.** Loop declaration collection registers bindings but skips
  executable defaults (`runtime_names.rs:954–968`). The writer consumes
  the default in its pattern path. The emitted default incorrectly
  reads the free global after the exact local is moved.
- **NI-03.** Inline export collection excludes the named async wrapper
  (`runtime_names.rs:140–182`). Its local is renamed, but the emitted
  `export async function someName__lyknName0()` changes the module key.
- **NI-02/03.** Default named declaration discovery handles functions,
  generators and async wrappers, but omits a named class
  (`runtime_names.rs:640–663,1350–1378,2695–2710`). Both later reads
  in the admitted fixture therefore emit `typeof someName`, captured
  by the emitted module class binding.
- **NI-04.** Escaped iteration dispatch recognizes the normalized
  head but asks the Surface binding projector about the original
  prefixed list (`protected_host.rs:877–892`). That projector only handles
  bare loop heads (`binding.rs:818–830,968–974`). The pre-strip/native
  check must recognize the loop's actual binding without widening
  child operation dialect.

The separate raw catch writer regression and absent tagged-foreign JSON
transport remain source findings from this pin. They were intentionally
left for dedicated product execution in the next correction. Raw catch
now calls the ordinary pattern writer, whose array underscore is a hole
(`codegen/emit.rs:1013–1018,449–474`), while the prior raw expression
path consumes the underscore as an identifier. Transport selects aliases
only from resolved locals, leaving foreign tagged form heads unchanged
when serialization loses tags (`runtime_names.rs:2145–2168,2609–2644`).

Root reported the stopped full gate, warm focused dependency 4/4, normal
passthrough 8/8 and CLI generated-name 15/16. The failing test-route oracle
mutates a scalar instead of a real object-backed local on the public backend.
These are distinct inherited results. No full or M6 run was performed by
CDC at the held pin. No NI criterion is accepted.

All independently owned command sessions ended. Source remained clean at
the pinned checksum, and exclusive source/build returned to root. No source
or planning changes were made by CDC.


Root preserved all 11 exact Source inputs in
[correction03-fixtures](correction03-fixtures/). The original isolated
directory retains compiled artifacts and streams.
