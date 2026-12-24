# Ordinary return and skipped-call controls

[Arc01](../arc-plan.md) · [S02b](../slice02b-local-stored-signatures/slice-plan.md)
· [release proof](release-0c440763.md)

After GitHub run 51542455111 passed, the lead ran 72 more source files in
the unchanged release export at 0c440763. The native checked and stripped
routes use a fresh release executable. Public and browser use the staged
package tree. Each row includes the native check result, even for the two
JavaScript routes. The independent score requires that native result as
well as the individual route result. A bad check can therefore affect
four rows. The counts below are observations, not distinct defects.

## Before the repair

| Group | Executes as expected | Rejects as expected | Disagrees | Separate | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| 26 programs alone and with an unrelated generic declaration | 64 | 32 | 96 | 16 | 208 |
| 20 further cases | 44 | 4 | 24 | 8 | 80 |

A stored numeric operation can appear earlier in a text-returning function,
or as the input to `String`. Neither decides the type of the final value.
Returning the numeric result itself contradicts a declared string result.
The release let the latter through, leaving checked execution to throw
and stripped execution to return a number. Similarly an invalid call under
a literal conditional in a console argument escapes native checking. The
call must be validated without evaluating the skipped branch or propagating
its effects. These cases extend the six outstanding observations in the
[prior packet](ls04-amended.md).

The positive scoped-let cases require local numeric evidence through the
tail and restoration of the outer scope. The existing do/let `:any` and
string offsets must remain unproved. The nested sum is also unproved under
the present arithmetic rules. No new rule for general numeric expressions
is assumed.

## Separate observations

* Eight local-ok rows reproduce [Project03 NE-C05](../../../project03-language-evolution/BACKLOG.md#ne-c05--explicit-final-return-with-a-typed-result-emits-invalid-initializer).
  An ordinary function with an exact local numeric slot, a matching
  `:returns :number` and a final `(return (bump 40))` compiles. Checked
  JavaScript assigns a return statement to a generated temporary. Stripped
  JavaScript has `return return bump(40)`. All four routes fail to parse,
  with or without the generic neighbour. This is a reduced runtime witness
  for the existing emitter issue. It cannot count as a passing execution.
* Eight alias rows combine that terminal return with a plain local alias
  of a module slot. Four alias-unused rows isolate the alias. Public and
  browser report a callable escape at baseline. The scored alias-local and
  named cases separately exercise a plain alias of a local slot and an
  explicitly typed alias of a module slot.
* Four module quote rows use a quote form in a value initializer. Native
  diagnoses the nested call and both JavaScript routes attempt to call
  quote. These are exploratory only. Earlier structural quote checks
  remain required.

## Replay

[Control packet](ls05-release-controls.tar.gz) SHA-256
`4d16796ff9bca4a44dba545eda84dd183b64be941382413a1017e77814b045f2`.
The lead extracted it into a fresh directory and reproduced all source
files with the compiled Lykn generators. The baseline must exit 1 and
match the retained negative report. The first version of the scorer
used method chaining on a computed receiver. Compilation rejected it.
The corrected scorer binds the intermediate name. Both versions and the
original diagnostic are retained. The historical comparison also rejects
release against itself at known-result, as required for a negative control.

```sh
mkdir five-inputs edges-inputs
deno run --no-config --allow-write=five-inputs five-cases.js
deno run --no-config --allow-write=edges-inputs five-edges.js
diff -qr five-inputs ls-release/target/p21-lead/five/inputs
diff -qr edges-inputs ls-release/target/p21-lead/edges/inputs
deno run --no-config --allow-read=ls-release score-five.js ls-release >negative.log
cmp negative.log score-five-control.log
```
