# Generated fallback excerpts

These are unchanged compiler outputs retained under ignored `target/probes/`; excerpts are copied verbatim. Each emits a runtime match fallback despite native check/compile accepting its nested position.

## `function-return-missing.js`

SHA-256: `a114f65d39a803c2bcd93fc5427ea79240803e96a642c025d80f84075d4c15b7`

```js
    throw new lyknIntrinsicError0("match: no matching pattern");
```

## `function-statement-missing.js`

SHA-256: `e39a323cd0bddba07ec8bd52568efb8683852c99a7a932dc9c8c0f0da2615730`

```js
    if (!matched__gensym1) {
      throw new lyknIntrinsicError0("match: no matching pattern");
    }
```

## `bind-missing.js`

SHA-256: `ffd1161821b185ff005531c1b4df2e839796292adf8468460bc4657b9cb63abf`

```js
  throw new lyknIntrinsicError0("match: no matching pattern");
})();
```

The separate public/staged generated top-level missing output also contains the same fallback, SHA-256 `00c59979c2a3dbe2fb5752b56ad40f51cee6843bece1c1d8473acdd1d09a677c`.
