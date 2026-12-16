# Iteration 05 — fixed-point correction at 60 columns

Candidate `adcff13089b95d0a1ab351ac051b72ce5b02170e` passes the exact
native `make check`, all 17 default-width comparisons, the local layout
probes, and 19 real runtime cases after formatting at 88. CDC and the
independent reviewer both reproduced a second-pass change at 60 on a
real golden. Preserve that exact candidate and add one focused correction
on the native formatter branch.

```sh
lykn fmt --line-width 60 examples/surface/goal-planning.lykn > once.lykn
lykn fmt --line-width 60 once.lykn > twice.lykn
diff -u once.lykn twice.lykn
```

The first preview keeps `:removedHome (!` together and breaks its
nested call. The second moves the compact value below its label.
Audit where the `obj` pair accepts compact fit and then emits a
multiline child. Decide placement from what actually fits, preserving
useful compact pairs and counting enclosing closes. Prove the exact
case and second-pass byte equality on all 17 real sources at 60.
Reuse the existing native CLI test and keep its default byte checks.
No edits to goldens, shared branch or issue by CC. The same
independent reviewer and CDC will verify the exact successor.
