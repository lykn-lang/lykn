# S11 migration entry gate — independent CDC review

2026-12-17. Reviewer context: independent of Luna census CC. Read-only review;
all authored sources/evidence are in this scratch directory. No Python,
tracked source/Book/planning edits, Git mutations, integrations or publications.

## Candidate and evidence strength

Canonical planning `7c183184637af8d621726a3e28b4cf5882cf6bef`, particularly
`project03-language-evolution/arc04-qualified-adts/slice11-local-qualified-nominal-activation/cc-prompt.md`,
its full slice plan, ledger, preflight and Book delivery map. Read accepted
S01 contract sections Source forms, Runtime representation, Runtime ABI,
Source-grounded migration; S10 closing report's What S11 receives and Deferred
TB-02 sections. Loaded collaboration-framework, code-review, testing,
work-verification independent-verification guidance and JavaScript/Deno guidance.
Source reference is assigned `release/0.6.x` worktree
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, at
`124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb`, tree
`8ca8a15dbb55f53b0af65ec79e9dc1084b382d3d`, clean when inspected.
Book `/Users/oubiwann/lab/lykn/book`, main
`a83053c500fed491f9fe17c513179dd235c55ac9`, clean when inspected.

Initial binary at `/private/tmp/lykn-s10-final-composition/source/bin/lykn`
is SHA256 `4033aad6ff81fb2a2f5e0cf7c8fc7302c928db2ec56186bb401ffa7c9e7f61a4`.
Its source HEAD is 538b90af; `git diff 124945c1 --stat` confirms only Guides
14 and 15 differ. Root rebuilt the exact S11 task pin and reported the same
binary hash. Subsequent checks used the exact rebuilt binary at
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/lykn-s11-local-qualified-adt/0.6.x/bin/lykn`.
Deno is `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` with
`DENO_DIR=/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno`.
The local `deno.json` maps actual built compiler/browser/consl modules from
that exact task checkout. No behavior is reimplemented.

Reviewed CC's preliminary `/private/tmp/lykn-s11-execution/census/migration-census.md`
and `migration-inventory.tsv`. This review is not a second full census.

## Gate verdict

**HOLD on the preliminary census.** It identifies a reproducible population and
useful seeds but explicitly leaves embedded test occurrences, Book fence/claim
classification, annotation geometry mapping and boundary matrix cells open.
The TSV's final remaining-383-pages row says unclassified. It cannot establish
the required exact migration allowlist or acceptance matrix yet. This is a
coverage hold, not a demand to execute all deferred S12/Arc06 work in S11.

Concrete reviewer additions/corrections sent to CC:

- `test/forms/language-surface-runway.test.js:240–268` is an explicit retained
  unregistered positional compatibility test, using default strict Source.
- `test/fixtures/builtin-type-boundaries.lykn:21` is a direct scalar
  `:Envelope` formal, not a selected-object geometry. Its `Envelope.Box`
  field is builtin `:symbol`. Do not invent a held S10 dependency for it.
- `examples/surface/geometry-and-units.lykn` has direct `:Temperature`
  formals/returns and `:Shape` formals; `guessing-game.lykn` has direct
  `:GuessStatus` formals/return. Those files exhibit no held iterator shape.
- Book `src/part1/chapter2/3-the-surface.md:108–120` has a real Shape
  declaration, flat patterns and bounded/open claim. Add an explicit row.
- Root's real two-module before consumer establishes current exported CLI
  behavior even if no tracked package currently imports these cases.

## Actual inline-export boundary

`exported.lykn` compiled with `lykn compile ... -o exported.js` creates a
companion `exported.d.ts` automatically. Actual generated JS exports flat
`Accepted` (zero const) and `Rejected(reason)` (fielded function); it creates no
`Outcome` runtime namespace. Actual DTS exports structural union `Outcome`,
`Accepted: Outcome`, and `Rejected(reason: string): Outcome`.
The final expression's `(Rejected "no"):tag` is parsed as separate expression
arguments; this source was used only to inspect export output, not to assert
member-read behavior. The exported declaration and first console read are
valid. Root separately reproduced a correct real two-module consumer.

Source corroboration: `crates/lykn-cli/tests/native_semantic_preparation.rs:125–188`
asserts old flat exports and DTS, then runs its real generated module. Native
`emitter/forms.rs:4035+` emits flat constructors. `emitter/dts.rs:248+` emits
structural aliases; its outer export path also emits runtime case declarations.
An early reviewer note based on the isolated type emitter was corrected: the
full DTS does contain those old flat runtime declarations.

Repository consumer inspection: active workspace entries are packages/lang,
packages/browser, packages/testing, lib/htmx and lib/consl. Searches of their
Lykn sources find no real ADT declaration/exported consumer in the two libs;
examples' ADTs are local. Guide10 ID-19 shows inline exported shared types in
a skipped fence. Compiler tests and semantic-role fixture contain real inline
exports. This is bounded tracked-tree inspection, not a downstream audit.

S01 contract line31 requires no flat case bindings; lines204–224 prescribe
Owner plus versioned owner/case ABI bindings and matching declarations. S11
plan entry-gate bullet3 explicitly contemplates an integration dependency when
local activation changes current exports before S12 supplies matching ABI.
The final plan paragraph retains precise declarations/public JS/TS ABI in S12.
No automatic temporary flat export compatibility is authorized.

The proposed sequencing resolves this scope question without a new public
surface: after the census is accepted, S11 may first implement non-emitting
private occurrence preparation. Re-run the existing inline-export
matching/emission/DTS test and root's exact two-module baseline, and inspect
unchanged exports/DTS at that checkpoint. Later task-line nominal activation
must supply its intentional migrated consumer oracle; promotion of changed
public JS/DTS remains explicitly dependent on S12. This does not waive S11's
local same-unit inline-export owner behavior, or allow mismatched declarations
to pass as accepted public output. No Arc06 import-graph implementation follows.

Root subsequently reported a current public/browser failure on a multi-case
inline exported declaration. I independently reproduced it with the minimal
one-line `exported-minimal.lykn`: native compile exits0 and writes the flat
JS/DTS; public and browser compilation both exit1 with
`expression slot must expand to a single form` at real expandSingle. This is
an existing route defect that the promised S11 same-unit inline-export behavior
must cover. Do not claim baseline native/public parity or silently remove that
case from S11. It does not force the full imported-owner ABI into this slice.

## Real compatibility replay

`raw-compatibility.lykn` was compiled with the exact native compiler and with
the real public `lykn(source)` route using the copied repository Lykn driver.
`packages/lang/mod.js:25` defaults strict=true; no lax option was passed.
Both compiles exit0. Native warns unused Local. Native runtime prints:

    local 7
    raw-registered 8

then exits1 with `ReferenceError: x is not defined` in the unregistered Ghost
arm. The actual emitted native code tests the tag but does not bind its
unregistered field (`forms.rs:7502+`). Public runtime exits0 and prints:

    local 7
    raw-registered 8
    raw-unregistered 9
    zero-unregistered matched

Public `surface-helpers.js:1798–1829` deliberately uses positional
`Object.values` when no registered constructor fields exist. The shipped
language-surface-runway test asserts this exact compatibility for Legacy.
Retain it as a separate unregistered structural compatibility branch with its
existing route difference. Do not label default Source compatibility simply
raw/lax, or count an intended ADT pattern's accidental fallback into this
branch as successful nominal migration. Intentionally retained ownerless
structural patterns need explicit rows. A known intended ADT use must migrate
to its qualified owner; S01's no-flat-binding rule alone does not prescribe a
new diagnostic for every bare PascalCase source occurrence. Explicit plain
`obj` patterns remain structural. The test oracle must cover both populations
at once and state the disposition if an ownerless legacy pattern shares a
case spelling with a local owner.

## Builtin names and annotation paths

`builtin-owner-precedence.lykn` declares an owner literally named `number`,
then uses `:number` at parameter, constructor field, return and bind sites.
Exact native and actual public compiles exit0; native has unused number,
Envelope and wrong-number-return warnings. Both runtimes exit0 and print:

    scalar 7
    builtin-param TypeError
    builtin-field TypeError
    builtin-return TypeError
    builtin-bind TypeError

This independently proves existing builtin precedence at the four scalar
sites. It does not prove future nominal guards or alias evaluation.
`annotation-precedence.lykn` includes owner aliases named `number` and `Named`.
Both routes compile, emit numeric checks for builtin-spelled annotations and
generic tagged-object checks for Named. Both runtimes exit1 at
`const number = Label` because the baseline creates no owner namespace.
Keep that failure as a before oracle; future qualified alias success plus
builtin failures must be reproduced after activation.

Direct args, direct binds, constructor fields and return values are scalar
boundary shapes. Nested ADT case projection uses match's selected-field
operation, not by itself an iterator-destructuring formal. The actual Book
14.3 S10 alias/default selected-object lesson is retained as an existing
builtin-object example, not a requirement to insert nominal annotations into
held defaults. For every additional nominal annotation geometry actually
chosen, freeze the exact selected value and read/error-order oracle; more
than two selections, combined discards, crossed default/rest, direct array
aliases and all other held S10 shapes stay held unless a real dependency is
found. Absence of a whole-corpus map still holds the census, but S10 does not
justify inventing a universal prerequisite for the direct sites above.

Root separately reports exact-release direct scalar and one-selected-object
probes under `/private/tmp/lykn-s11-execution/root/witnesses/`, including
once-only payload getter reads and preserved thrown identity across native
checked/stripped and public/browser routes. I did not independently replay
those root probes; they strengthen the precise initial geometry map but do
not prove future nominal guard semantics. No iterator/default/rest combination
is required merely by those initial examples.

## Independent Book output samples

`extract-fence.lykn` reads the actual Book Markdown and writes one selected
lisp fence. The first version was rejected for a method on a parenthesized
expression; it was corrected by binding that expression, then compilation and
both fence extractions exit0. No alternate language helpers were used.

At Book a83053c5, Chapter10/2-type third lisp fence (`book-field.lykn`) compiles
with one unused Measurement warning; actual native runtime exits0:

    valid { tag: "Count", value: 12 }
    zero-field value { tag: "Unspecified" }
    caught TypeError Count: field 'value' expected number, got string

Chapter14/3-library-patterns first lisp fence (`book-selected.lykn`) compiles
without output and runtime exits0:

    valid 7 getter calls [ "valid" ]
    caught TypeError selectedChild: arg 'nested' expected object, got string
    outer nested { child: 999 } getter calls [ "valid", "invalid" ]

These are actual exact-pin complete programs and evidence of their existing
behavior. Chapter10 output/prose must migrate; retain Chapter14's selected
read/control lesson alongside the new nominal reconstruction lesson.
Chapter10/8-option-result explicitly claims auto-imported lykn/core runtime;
that must be corrected locally, with optional library implementation retained
in Project11. Chapter13/6-if-let's PascalCase/tag-only explanation also needs
migration. These samples do not substitute for the full Book fence/claim
inventory or final paired rendered review.

## Limits and replay

No implementation/final full-suite, browser bundle, embedded copied-CLI,
Book-wide fence gate, HTML or EPUB render was run by this reviewer. The initial
bare `deno` invocation failed exit127 because PATH has no Deno. All successful
runtime commands used the explicit real Deno path above. Synthetic Lykn inputs
were processed by actual compiler/runtime routes; no mock or fake harness.

Replay a native probe with the exact binary's `compile INPUT -o OUTPUT`, then
real Deno `run --no-config OUTPUT`. Public replay: compile
`compile-source-route.lykn`, then Deno `run --config deno.json --allow-read
--allow-write=/private/tmp/lykn-s11-execution/review compile-source-route.js
INPUT OUTPUT public`; run OUTPUT with real Deno. Book output additionally
uses the local config for the exact built consl import. All probe sources and
generated output are preserved beside this review.
