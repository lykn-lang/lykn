# S05 emitted call-shape CRC return 04

## Frozen identities

Source commit/tree remain `ed6f832b6bf7e1c50894a688883058afae744a31` / `f596c95874755b26897b72ca181c731c92ef4321`. Source prelude SHA-256: `b1f2f61ccfef0e9195a59979c8f6bd7f8e0ea44e3173ac771e73c82be563cd26`. Emitted outputs inspected:

- prelude `349f12a166e1848624ee609650cd6b6b03cd7a1e39d09c26ccaa60bf6a4737c4`
- upstream entry `4463fc60f45fc30cc260a3fd7c083169ff115b1000b92622bc067f1bcb742a1f`
- candidate entry `0610303eba218ca0ab3977ab155a42310e6927cab817d9350aa06bb0dba634fe`
- classic entry `b986539b457c5c124f83694e729fbe549e1f6982f38fad7d300aa1f58276e207`
- host `23fbb004a68585d792e26e9122facce6633575272b02734ffcfe1a6b8b1667ec`
- server `9fa5538e5bf4be182568577b6a36fa0325bfebff2a02acb7cf5039cd27bda76a`
- protocol `b9f1f12a916897811655b8d4c174a5733122eb1511e08cfd97d407eb6873f430`
- controls reader `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554`

## Confirmed startup blocker

Source `trigger-prelude.lykn:26–28` writes `(document:getElementById "trigger-stage":append fragment)`. Normal output `trigger-prelude.js:83` is `document.getElementById("trigger-stage", "append", fragment);`. `getElementById` receives three arguments and the returned `<main id="trigger-stage">` is never appended to; it does not invoke `.append`. The active controls, including `#trigger-on-trigger`, exist only inside the selected template in `trigger-index.html:24–28`, so this makes the parser-corpus startup prerequisite false. Root's retained startup-only observation reports `#trigger-on-trigger` absent; no case control or Validate action occurred. This is a fixture/emission failure, not an upstream runtime result.

Minimum source correction: bind the receiver explicitly, then call its method: `(bind stage (document:getElementById "trigger-stage"))` followed by `(stage:append fragment)`.

## Bounded eight-output scan

I read the affected prelude and all seven companion emitted outputs, compared the entry imports/calls and host/server/protocol/reader call paths to their exact Lykn sources, and scanned the outputs for over-arity `getElementById`, `createElement`, `querySelector`, `appendChild`, `dispatchEvent` and listener-removal calls. The only confirmed over-arity DOM call in that scan is the prelude line above. The host's three-argument `addEventListener` calls and two/three-argument `dispatchEvent` calls are valid native forms. This is a direct source/emission review plus targeted pattern scan, not a general compiler AST proof.

No source edit, compilation, test, server or browser action was performed by CRC. Root's failed startup-only attempt is retained at `/private/tmp/lykn-p09-s05-ordinary-run02.n9s8ZbFM/upstream-esm/missing-template-iab-primary.md` (SHA-256 `ba6f269988cf13021aeaa494522d923c018dca61e360eac431d2c84c6a5d7d28`). It establishes startup failure only; no app row passed or failed.
