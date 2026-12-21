# Replay the F1.1 compiler and Book checks

Use the actual compiler built from the accepted Slice 01 commit and the
paired Book checkout from the [gate receipt](../gates.md). Build workspace
packages with `make fresh-artifacts` and stage them with `bin/lykn dist`.
Use absolute paths for the compiler as `$LYKN`, the Book checkout as
`$BOOK`, and the staged `project.json` as `$STAGED`.

Copy the four replay files in this directory into a fresh working directory.
Create a `project.json` containing `{}`. This extracts the actual paired
Book source and the two displayed outcomes.

```sh
"$LYKN" compile read-book-lesson.lykn -o read-book-lesson.js
deno run --no-config --allow-read=.,"$BOOK/src" --allow-write=. \
  read-book-lesson.js "$BOOK/src/part3/chapter14/4-interop-spectrum.md"
"$LYKN" compile book-reading.lykn > book-writable.mjs
"$LYKN" compile book-reading.lykn --adt-producer-profile frozen-outer-v2 \
  --adt-producer-owner Reading > book-frozen.mjs
"$LYKN" compile book-reading.lykn --strip-assertions \
  --adt-producer-profile frozen-outer-v2 \
  --adt-producer-owner Reading > book-frozen-stripped.mjs
"$LYKN" run book-writable.mjs > book-writable.out
"$LYKN" run book-frozen.mjs > book-frozen.out
"$LYKN" run book-frozen-stripped.mjs > book-frozen-stripped.out
cmp book-writable.expected book-writable.out
cmp book-frozen.expected book-frozen.out
cmp book-frozen.expected book-frozen-stripped.out
```

For strict Public and the browser API, compile `compile-profile.lykn` to JS.
Pass it `public` or `browser`, the input `book-reading.lykn`, the
desired output file, and `writable` or `frozen`. Use `deno run
--cached-only --config "$STAGED" --allow-read=. --allow-write=.`. Run the
emitted module and compare against the corresponding expected output.

To replay in an actual browser, use the classic script from
`bin/lykn build --browser`, named `lykn-browser.js`. Compile
`browser-trial.lykn` to `browser-trial.js` and serve it, the script,
`book-reading.lykn`, and `browser-trial.html` together on loopback.
Opening the fixture runs the generated Book program three times through
the actual browser compiler. Read the console for writable, frozen,
writable output in that order.

The [independent receipt](../../cdc-verification.md) and its retained
drivers reproduce the broader matrix and boundary controls.
