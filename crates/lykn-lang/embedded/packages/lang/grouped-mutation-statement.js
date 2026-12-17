const groupedMutationStatements = new WeakSet();

export function markGroupedMutationStatement(node) {
  if (node && typeof node === "object") groupedMutationStatements.add(node);
  return node;
}

export function isGroupedMutationStatement(node) {
  return node !== null && typeof node === "object" &&
    groupedMutationStatements.has(node);
}
