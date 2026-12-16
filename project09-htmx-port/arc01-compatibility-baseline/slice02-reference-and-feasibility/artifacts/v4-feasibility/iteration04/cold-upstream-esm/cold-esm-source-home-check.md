# CRC bounded cold-import observation — pinned upstream ESM

Scope: HF-04 cold ESM import behavior only. This is an actual run of the exact pinned upstream ESM distribution through a surface-Lykn-generated consumer, with no browser globals, shim, eval, or handwritten JS. It does not alter upstream assets or implement a fix.

## Exact inputs

- Upstream source home: /private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream, exact commit b3ad39a947fe6ee48dd5e9958959e24964dac430.
- Original asset: dist/htmx.esm.js, SHA-256 de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83.
- Identical copy in this owned scratch: htmx.esm.js, same SHA-256.
- Real compiler: /private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn, SHA-256 0691ccafa38fbfdd188d7b1f70c8a7f76f9d0ec5ff3a379d06d2542b317d3dbc, version output lykn 0.6.0.
- Real Deno: /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno, SHA-256 b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71, version output Deno 2.9.6, V8 15.0.245.2-rusty, TypeScript 6.0.3.
- Surface Lykn import source: cold-import.lykn, SHA-256 08590020f49db42158f5a6a8329a9c4de100203782cdc84483deb0d781285246:
  (import "../htmx.esm.js" htmx)
  (console:log htmx:version)
- Generated program: target/cold-import.js, SHA-256 25c6937b24685508af9b70a36d23fec4ee8e592728c20a6ee3546a9aba0c888a.
- Working directory for compile and Deno run: /private/tmp/lykn-p09-v4-s02-crc.20261216/cold-upstream-esm. Deno cache is explicitly owned at /private/tmp/lykn-p09-v4-s02-crc.20261216/cold-upstream-esm/deno-dir-corrected.

## Direct commands and actual outcome

Pinned compiler command, run directly from the working directory:

/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn compile cold-import.lykn -o target/cold-import.js

Exit 0. Retained stdout/stderr are empty; exit file contains 0.

Pinned Deno command, with a fresh owned DENO_DIR, no automatic browser shims or extra permissions:

DENO_DIR=/private/tmp/lykn-p09-v4-s02-crc.20261216/cold-upstream-esm/deno-dir-corrected /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --no-npm --no-remote target/cold-import.js

Actual Deno exit 1. Stdout is empty. Stderr:

error: Uncaught (in promise) ReferenceError: window is not defined
        _loc = window.location;  // mockable for testing
                      ^
    at Htmx.<instance_members_initializer> (file:///private/tmp/lykn-p09-v4-s02-crc.20261216/cold-upstream-esm/htmx.esm.js:136:23)
    at new Htmx (file:///private/tmp/lykn-p09-v4-s02-crc.20261216/cold-upstream-esm/htmx.esm.js:150:20)
    at file:///private/tmp/lykn-p09-v4-s02-crc.20261216/cold-upstream-esm/htmx.esm.js:2371:12
    at file:///private/tmp/lykn-p09-v4-s02-crc.20261216/cold-upstream-esm/htmx.esm.js:2372:3

    info: window global is not available in Deno 2.
    hint: Replace window with globalThis.

Import fails while constructing the default export, before the program can read or print htmx.version. This establishes that this exact upstream ESM asset does not cold-import in this Deno environment without browser globals. It does not imply that an ESM browser entrypoint fails in a browser, that a guarded source-home package behaves the same way, or that every Deno consumer must cold-import this module.

## Preserved path correction

The first surface source used import path ./htmx.esm.js while the generated output was placed under target/. That direct Deno run exited 1 at module resolution because it looked for target/htmx.esm.js. This was a CRC path-layout mistake and not the cold-import observation. Its source copy and separate stdout/stderr/exit files are preserved. The corrected source uses ../htmx.esm.js, and the resulting corrected Deno run above is the only cold-import result reported.

All source, generated output, version, run stdout/stderr/exit, and asset files have SHA records adjacent in this scratch.


## Hash-recording correction

The preceding final sentence was written before a separate manifest had been
created. The complete relevant input/output/tool/version/log inventory is now
preserved and verified in cold-esm-source-home-manifest.sha256 (all listed
entries returned OK). The independently built compiler binary was not used for
this probe: the actual compiler was CC's previously verified real c12e0da
binary at the path and digest above; CRC independently executed it and Deno.
