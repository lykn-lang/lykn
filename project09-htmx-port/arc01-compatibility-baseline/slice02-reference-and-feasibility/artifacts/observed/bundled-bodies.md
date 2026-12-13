# Generated bundle observations

Actual retained bodies from the three compiled consumers, confirmed by executing the three bundles. Blank package content in the first bundle is part of the result.

## none

```text
(() => {
  // consumer/out/none.js
  var consumerResult = "no-entrypoint-imported";
  console.log(consumerResult);
})();
```

## core

```text
(() => {
  // consumer/packages/htmx-feasibility/helper.js
  var helperValue = "sibling-helper-retained";

  // consumer/packages/htmx-feasibility/mod.js
  var rootSentinel = `root:${helperValue}`;

  // consumer/out/core.js
  var consumerResult = `core-consumer:${rootSentinel}`;
  if (rootSentinel === "root:sibling-helper-retained") {
    console.log(consumerResult);
  } else {
    throw new Error("root or sibling export mismatch");
  }
})();
```

## both

```text
(() => {
  // consumer/packages/htmx-feasibility/helper.js
  var helperValue = "sibling-helper-retained";

  // consumer/packages/htmx-feasibility/mod.js
  var rootSentinel = `root:${helperValue}`;

  // consumer/packages/htmx-feasibility/sse.js
  var sseSentinel = `sse:${helperValue}`;

  // consumer/out/both.js
  var consumerResult = `both-consumer:${rootSentinel}:${sseSentinel}`;
  if (rootSentinel === "root:sibling-helper-retained" && sseSentinel === "sse:sibling-helper-retained") {
    console.log(consumerResult);
  } else {
    throw new Error("root, SSE, or sibling export mismatch");
  }
})();
```
