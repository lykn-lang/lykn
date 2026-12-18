# Runtime freeze02 CRC review

Date: 2026-12-18

## Frozen inputs

- Source: `/private/tmp/lykn-p09-s03-cc/freeze02/v4-runtime.lykn`
- Source SHA-256: `a445de4b05c0b2f6d7b36970592b76fe9bf00ee8276dd7154a06803568b2ac69`
- Emitted JavaScript: `/private/tmp/lykn-p09-s03-cc/freeze02/v4-runtime.js`
- Emitted SHA-256: `4777917fadba289862dfe693e1b70c9467cd2830acde552508a9211167fbb7ad`
- Upstream baseline: `b3ad39a947fe6ee48dd5e9958959e24964dac430`; upstream `src/htmx.js` SHA-256 `479f2bebbfaae2d6c20579b21adc38fdfcd21215842fa4faa78180764265095b`.

## Review result

The four freeze01 findings are repaired in this exact source/emission pair:

1. Request `finally` guards `ctx.hx` before reading `ctx.hx.trigger` (Lykn line 859; emitted line 1011), covering paths that fail before the response object is assigned.
2. Public trigger selector targets and JSON `HX-Trigger` detail targets resolve through `find-all-ext` (Lykn lines 197–199 and 324–326; emitted lines 216 and 362), matching the existing public `find` semantics for the document-rooted target.
3. Both insertion branches short-circuit absent or null `sourceElement` before reading `isConnected`, and adopt a connected target when needed (Lykn lines 709–713 and 744–748; emitted lines 817 and 864).
4. Swap style aliases normalize before dispatch (Lykn lines 631–645). Known deferred built-in styles are rejected before extension callbacks in the non-`innerHTML` path, with swapping-class cleanup in `finally` (Lykn lines 647–654, 717–750; emitted lines 748–769 and 832–871). Unknown styles still use the registered callback path.

No additional concrete source discrepancy was found in the reviewed pair. The earlier freeze01 missing-default observation remains withdrawn: `config.extensions` is present at source line 12.

## Compile evidence and limits

CC candidate03 receipts at `/private/tmp/lykn-p09-s03-cc/candidate03/` report `lykn check` exit 0 with 71 top-level expressions and focused compile exit 0. The captured compile stderr has 17 unused-binding warnings; this differs from the packet's stated 16 and is recorded as observed. Stdout files are empty. These checks establish Lykn checking and JS emission only. I did not run native/browser behavior, public package/type alignment, or the finite runtime oracle suite; those remain separate gates.
