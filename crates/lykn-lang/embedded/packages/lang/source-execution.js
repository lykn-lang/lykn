// Private execution facts attached to source callable occurrences.
const callables = new WeakMap();
const asyncTargets = new WeakSet();
const sourceSyntax = new WeakSet();

// Record admission without interpreting heads. Dispatch decides each role.
export function admitSourceSyntax(node) {
  if (Array.isArray(node)) {
    node.forEach(admitSourceSyntax);
  } else if (node && typeof node === "object") {
    sourceSyntax.add(node);
    if (node.type === "list") node.values.forEach(admitSourceSyntax);
    if (node.type === "cons") {
      admitSourceSyntax(node.car);
      admitSourceSyntax(node.cdr);
    }
  }
  return node;
}

export function isSourceSyntax(node) {
  return node && typeof node === "object" && sourceSyntax.has(node);
}

export function markSourceCallable(node, asynchronous = false) {
  if (node && typeof node === "object") callables.set(node, asynchronous ? "Async" : "Sync");
  return node;
}

export function sourceCallableRegion(node) {
  return node && typeof node === "object" ? callables.get(node) : undefined;
}

export function markAsyncTarget(node) {
  if (node && typeof node === "object") asyncTargets.add(node);
}

export function isAsyncTarget(node) {
  return node && typeof node === "object" && asyncTargets.has(node);
}

export function copyExecutionFacts(source, target) {
  if (isSourceSyntax(source)) sourceSyntax.add(target);
  const region = sourceCallableRegion(source);
  if (region) callables.set(target, region);
  if (isAsyncTarget(source)) asyncTargets.add(target);
}

export function requireSuspension(region, operator) {
  const reason = { Sync: "synchronous callable", Formal: "formal initializer",
    Field: "class field initializer" }[region];
  if (reason) throw new Error(`${operator} is not allowed in ${reason}; use an async callable or await at module level`);
}
