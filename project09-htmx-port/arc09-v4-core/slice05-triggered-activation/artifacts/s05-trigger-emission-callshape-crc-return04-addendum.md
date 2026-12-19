# Return04 call-arity wording correction

The original `/private/tmp/s05-trigger-emission-callshape-crc-return04.md` is preserved unchanged (SHA-256 `6515766b2023db34858c02df078dbf193d5fc7c05f185e13df83b373d223b139`). Its sentence grouping dispatchEvent with multiargument native forms was imprecise.

Direct source/emission inspection of every `dispatchEvent` call in the eight modules confirms each outer native `dispatchEvent` call receives exactly one event object. In calls such as `link.dispatchEvent(new MouseEvent("click", { ... }))`, the event constructor receives the type and options; those nested constructor arguments are not additional dispatchEvent arguments. The same is true for `new Event("click")`, `new CustomEvent("l1-async", { detail: ... })`, and `new Event("htmx:abort")`. No dispatchEvent arity defect is found. Three-argument `addEventListener` calls in the host correctly supply the supported listener options argument.

The confirmed prelude defect and return04 disposition are unchanged: source `trigger-prelude.lykn:28` emits the three-argument `document.getElementById` call instead of invoking `.append` on the returned stage element. No source or runtime action was performed.
