# Independent measurement review · 2026-12-23

Sol 6.1 High rebuilt the checked examples independently with Deno
2.9.6. The six measured minified and gzip pairs in cdc/final.json
agree exactly with the [checked rows](closing-report.md). The used
program grows five bytes, three after gzip. Keeping a static import
whose binding goes unused still retains 808 minified bytes in the
frozen example. Omitting the import leaves 24. These numbers apply
only to this program and bundler. The stripped figures are CC's
measurements. Timing direction changed across runs. No performance
claim follows.

The new Chapter 14 fence produced `17 23` under both settings in
four compile and runtime checks. The coordinator checked the full
guide and Book run, built output, and freshly extracted program.
Private CT-01–03 acceptance covers the measured examples and teaching.
Default activation, distribution and tree-shaking improvements remain
separate.

Verify [checksums](../sha256.txt) from the arc root, extract the
[measurements](artifacts/cost-and-book.tar.gz) and
[independent replay](../slice01-package-selection-and-composition/artifacts/independent.tar.gz)
into an empty directory, then run there.

```sh
deno run --cached-only --no-config cost/frozen-checked/counter.min.js
wc -c cost/frozen-checked/counter.min.js cost/frozen-checked/counter.min.js.gz
cat cdc/costs.json
```

Expect `paid 0`, 1,668 and 568 bytes. See cost/cc.md for the
measurement procedure, cdc/docs.json for the new example, and
lead/all-book.log for the combined Book sweep.
