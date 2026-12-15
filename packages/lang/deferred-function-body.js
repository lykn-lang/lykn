// Private expander handoff, consumed before the expanded-kernel boundary.
const bodies = new WeakMap();

export function deferFunctionBody(root, specification) {
  bodies.set(root, specification);
  return root;
}

export function deferredFunctionBody(root) {
  return bodies.get(root);
}

export function consumeFunctionBody(root) {
  // Consumption applies to the newly materialized OUTPUT, not the reusable
  // compiler-owned input root. A macro may return that input more than once.
  return bodies.get(root);
}
