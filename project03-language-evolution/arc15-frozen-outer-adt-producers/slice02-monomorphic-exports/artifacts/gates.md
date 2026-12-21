# F1.2 gate receipt

## Pins and build

- Baseline compiler `e286159c1467e76f706764788be8a72add3c7a8c`, Book
  `68939ec3055381eb5b3459dbe4bca78df8f87fe3`.
- Candidate compiler `9ff3fcae3b6c2fdd9c71709a4d5db5c321b7e4cd`, Book
  `f7a2d1e780018cc2c0931e9610ebbc56d0fae0ed`.
- `make fresh-artifacts` built the release executable and all five real
  packages. `bin/lykn dist` staged those five packages. Native executable
  SHA-256 `5678eef2b7005bfe81440de7dcf6b761bff163e7c39a56899267641d4bb08240`, staged root `project.json` SHA-256
  `395a34cd02282b0d3dce87a2cea5e61ccee95af0933a44421c83a28d9b6d0dea`.
- `make check` passed on the corrected commit. 2,336 Rust tests and doctests, 1,857 JS and Lykn tests with 121 steps, and 495 language documentation tests passed.

## Native package and consumer replay

The [replay](replay/check-consumers.sh) compiles the actual Lykn
sources into empty scratch destinations. It uses both native assertion
modes and compares default JS and declarations byte-for-byte to the F1.1
compiler. The package manifest is private and declares the `types`
condition before `import`. A collision or a reserved destination is
rejected without a new package. A pre-existing output directory retains
its original bytes. A real temp-directory test also verifies that
incomplete output cleanup preserves a file created by another writer. Two
  overlapping real release CLI invocations also produced one successful
  writer and one existing-directory refusal, with all three files matching
  the serial result byte-for-byte.

- **JavaScript.** Node 26.3.0 and Deno 2.9.6 ran the same ESM consumer.
  The selected owner exports v2 names, aliases and forwarding preserve
  factory and singleton identity, separate module evaluations create
  distinct tokens, and v1 writes in the same module still succeed.
  Reflective and strict outer writes fail while shared payload mutation
  succeeds. The stripped factory also freezes its cases.
- **TypeScript.** Deno 2.9.6 uses TypeScript 6.0.3. The strict bare
  package consumer imports the manifest-resolved package through the real bare specifier and checks narrowing, aliases, reconstruction and
  v1 writes. Negative programs reject a v2 field write with TS2540 and
  a different module's nominal case with TS2322. The Book's separate
  direct-file example explicitly attaches the emitted sidecar.

## Public, browser and size

Native supplies declarations. The staged Public and browser compilers
verify the runtime producer surface and the mixed v1/v2 controls.
`bin/lykn build --browser` produced the classic bundle used in the
in-app browser. The real browser compiled and dynamically imported both
profiles and verified v2 exports, runtime readonly fields, shared
payload, and writable v1. The replay sources are
[browser-trial.lykn](replay/browser-trial.lykn) and
[browser-trial.html](replay/browser-trial.html). The classic artifact
SHA-256 is `e959d80ed1004c7dcc3f108d15a73c51067861608fcb63bd20d3ea58212ced14`.

`make bundle-size-check` with the CI Deno 2.7.7 and esbuild 0.27.4
measured **97,956 gzip bytes** against 98,304. This leaves 348 bytes
and adds 8 over F1.1. See also [the independent replay](../cdc-verification.md).

## Paired Book

Book §§14.4 and 16.6 were rendered with mdBook 0.5.4 to HTML and EPUB.
The in-app browser showed the cross-reference, command, checked
consumer and output. The EPUB archive integrity check passed and the
same lesson was present in its chapter. `make test-build` passed all
15 Book tool tests. The candidate's `lykn test --docs` passed all
six targeted default `lisp` fences.

The exact TypeScript consumer from §16.6 compiled against the native
v2 export and printed `3 4 false`. Appending `before.count = 4`
produced TS2540. Re-extracting the fences from the final Book commit
reproduced the exact verified inputs. The earlier ordinary example
checked and printed `Accepted Rejected` with its writable declaration
on both the F1.1 baseline and the final compiler's default route.

## Replay setup

Copy [the replay directory](replay/) to fresh scratch space and run
`bash check-consumers.sh /absolute/candidate/lykn /absolute/F1.1/lykn /absolute/scratch`
with Deno 2.9.6 and Node 26.3.0 on the path. The third argument is the
scratch copy of the replay directory. The script creates package
outputs there. Its final bytes and diagnostic receipt are recorded in
[consumer replay output](replay/consumer-output.txt).

To refresh the Book fixture directly from the pinned chapter, compile
[read-export-lesson.lykn](replay/read-export-lesson.lykn) with the
candidate and run it with Deno read and scratch write permissions and
the chapter's absolute path. For the browser check, compile
`browser-trial.lykn` to `browser-trial.js`, place the built
`lykn-browser.js`, `mixed-reading.lykn` and the HTML beside it, and
open the served HTML in-app.
