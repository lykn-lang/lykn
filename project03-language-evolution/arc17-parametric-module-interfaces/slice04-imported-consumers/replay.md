# Reproduce the imported consumer review

Use isolated checkouts of compiler `c73f176c0fe09787fede2147f5f4ef2cf97b6741`
and Book `e95e09c00827c914e44ae323ab79a54f1338d279`. Extract the
[implementation packet](artifacts/implementation.tar.gz) and
[independent packet](artifacts/independent.tar.gz) under an empty
directory E. Keep these originals intact and use a second copy for
reruns. Implementation SHA-256 (646 archive entries including directories)

    8d12692ffa7a5ad22566f09eea02cc2c619c4ab4d764a1b73fa10bae59e11b40

The implementation packet contains lead, native, public and declarations.
The [independent review](cdc-verification.md) identifies the second digest
and relevant runs. Binaries, Cargo trees and copied packages are excluded.
Logs use the original absolute working directories. Rebuild inputs in
the new directory. Only execute the test programs after checking inputs.

## Source gates

Set E to the absolute extraction directory and PIN to the directory
containing Deno 2.7.7. Run from the compiler checkout with normal Deno
2.9.6 and the project's installed build dependencies.

```sh
shasum -a 256 -c "$E/lead/full02/inputs.sha256"
cargo fmt --all -- --check
make check
make test-publishing
bin/lykn dist
PATH="$PIN:$PATH" bin/lykn build --browser
PATH="$PIN:$PATH" make bundle-size-check
bin/lykn compile "$E/lead/sizes.lykn" -o "$E/lead/sizes.js"
"$PIN/deno" run --no-config --cached-only --allow-read=dist "$E/lead/sizes.js"
diff -qr packages/lang crates/lykn-lang/embedded/packages/lang
```

Compare lead/full02 and lead/actual-final.log. For the page, copy the
two minified classic outputs from dist, staged browser/modules.js, staged
lang JavaScript under lang/ and the existing astring 1.9.0 ESM file as
astring.mjs into lead/page. Verify final.sha256 there. Run the local
server with Deno read permission on that directory and network permission
on 127.0.0.1:58436 only. Open index.html in the in-app browser. Compare
observation.md and stop the server.

## Installed consumers

Run the source example README in a new directory with the candidate CLI.
Repeat using the exact Chapter 16 blocks. In a fresh sibling of
lead/book03, set CLI to the absolute candidate binary, DOC to the chapter
and EXAMPLES to the absolute imported-receipts folder.

```sh
"$CLI" compile ../book.lykn -o book.js
deno run --cached-only --no-config --allow-read="$DOC","$EXAMPLES" --allow-write=. book.js "$DOC" "$EXAMPLES"
"$CLI" compile receipt.lykn --producer-modules modules.json -o receipt.js
"$CLI" compile billing.lykn --producer-modules modules.json -o billing.js
"$CLI" check display.lykn --resolved-modules modules.json
"$CLI" compile display.lykn --resolved-modules modules.json -o display.js
deno run --cached-only --no-config display.js
"$CLI" compile display.lykn --resolved-modules modules.json --strip-assertions -o stripped.js
deno run --cached-only --no-config stripped.js
"$CLI" compile ../install.lykn -o install.js
deno run --cached-only --no-config --allow-read=.,"$DOC" --allow-write=. install.js "$DOC"
"$CLI" compile receipt.lykn --producer-modules modules.json -o other.js
"$CLI" check other-display.lykn --resolved-modules modules.json
```

Expect paid twice, then a rejection of Other of string for Bill of
string. See lead/book-replay.log for all four unmasked TS failures.
In extracted lead/book03 check declarations.ts and separately customer.d.ts
with downstream.ts using deno check --no-config --cached-only.
Repeat with unmasked.ts expecting four errors. From the Book checkout
verify lead/book-final.sha256, run the CLI test --docs on Chapter 16
section 6 with --fence lisp, then mdbook build for HTML and EPUB.

For Public, copy the three example sources to an empty directory with
public/ and browser/ children. Compile lead/host.lykn there as host.js.
Run deno run --cached-only --config with the absolute compiler project.json
and --allow-read=. --allow-write=public,browser host.js. Run both
generated display.js programs separately with deno run --no-config and
compare their bytes. Repeat with target/lykn/dist/project.json and then
lead/host-build.lykn against both the staged and workspace configurations. Compare
host09, host10 and host11. The expected mismatch errors sit alongside paid.
Standalone package checks use lead/packages.json as deno.json with
staged lang and browser directories and the probes under published3.

Fresh extraction passed all 41 compiler and both Book input hashes.
The two native outputs and both staged host consumers printed paid.
The extracted downstream declaration client passed strict checking.
