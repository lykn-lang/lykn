# Slice05 iteration09: common unary regex formatter recipe

Root inspected the Book working diff and corrected CDC's earlier read-only
recipe for one not-yet-committed fence. Preserve this as a CDC design correction,
not an implementer failure to follow the supplied recipe. The language component
remains accepted ataba88478; root's separately authorized promotion is complete.
This Book pre-review refinement does not reset the existing review limit or
represent another failed final Book candidate review. Actual final source review
cycle1 was resolved; Book independent final review has not yet started.

## Exact change and rationale

Main Luna6/high CC owns only the existing dedicated Book task branch, baseline
c76ab71 plus its current migration. CDC read the WHOLE original and current
`src/part5/chapter24/4-methods.md` and the real first-fence values. In its Regex
Methods fence, the two `digits:test` calls currently sit in a raw log-lines array.
Although those particular no-g-flag calls are pure, Duncan's existing rule says
a common function applied per output uses formatter-first log-lines-with.
Replace ONLY that helper group with:

```lisp
(consl:log-lines-with
  (fn (:string text) (digits:test text))
  #a("42" "hello"))
```

The actual receiver is still digits; the formatter receives exactly one input,
performs the native call, then logs its result before the next input. Keep the
explicit default import and regex binding unchanged. The later m[0]/m[1] capture
reads remain raw-value log-lines. Likewise other known-property captures and
literal/raw-value groups keep their supported current shapes; do not broaden
this into a mechanical rewrite of all function-shaped AST forms. Keep native
variadic, control-flow, iterator-step and illustrative async boundaries intact.

## Real verification, readiness and preservation

Read this full prompt and actual affected fence/prose before the change; record
intake in existing reproduction.md. Source skill's formatter-first contract,
helper streaming semantics, original scope/ledger/AGENTS and preserved current
prompts remain binding to their retained reliable extent. CDC's initial pure
group advice is superseded only for this pair. The actual supplied string values
make the typed unary adapter valid; no package/compiler/API change is needed.

Extract the WHOLE original c76ab71 fence and WHOLE corrected current fence and
execute them as real native/original and staged-package CLI modules. Preserve
before/after source, stdout/stderr and exits. Both must exit0 and compare exactly
(true,false then the existing match/group rows), using bytes as oracle rather
than this abbreviated description. No replaced console or doctest eval output
is acceptance evidence. Focused Book lisp gate must pass. Include the change in
the stable scoped Book commit and required full Book fence/build/render review;
the same distinct reviewer independently checks final exact Book SHA. No broad
source gate rerun is needed because accepted language source is unchanged.

Keep all other Book edits and human-reviewed source layouts. All four CD rows,
Book promotion and formal Arc08 close remain unaccepted; root's language-only
push does not transfer Book main/integration/push authority. Preserve normal
hooks, explicit git commit --only paths, physical trailers, and existing Git
identity. All helper/orchestration/validator/evidence/JSON/command logic stays
Lykn; no Python execution or authored JS/Node/Ruby/etc. Shell is direct invocation
and simple lifecycle only. No mocks/fake logger/CLI/services/harness or second
repo behavior implementation; no contributor integration or remote operations.
