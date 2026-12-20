# Related D-2612-AROB control: typed argument returning an object

2026-12-19. Found while authoring the independent observer report helper at
release `746202ca`; the arbiter identified the existing D-2612-AROB owner.
This adds a typed-argument specimen to the originally zero-argument finding.
No compiler repair or changed research language was used.

Retained source: `typed-arrow-object.lykn`.

```lisp
(bind values #a((obj :root 1 :path #a(2))))
(console:log
  (values:map
    (fn (:any site)
      (obj :root site:root :path site:path))))
```

Real release `lykn compile typed-arrow-object.lykn -o target/typed-arrow-object.js`
succeeds. The exact emitted second line is:

```javascript
console.log(values.map(site => { root: site.root, path: site.path }));
```

Deno 2.9.6 `run --no-config target/typed-arrow-object.js` exits 1 at 2:55:

```text
error: SyntaxError: Expected ';', '}' or <eof>
  |
2 | console.log(values.map(site => { root: site.root, path: site.path }));
  |                                                       ~
```

The full unedited generated file and runtime stderr remain in scratch
`target/typed-arrow-object.{js}` and `target/typed-arrow-object-run.txt`.
The observer report helper now uses a named Lykn `func` to return the report
object; its failed inline source, generated line and error are preserved here.
That authoring choice makes no claim that the compiler defect is fixed.
