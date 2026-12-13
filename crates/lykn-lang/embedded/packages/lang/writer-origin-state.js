// Weak per-call sidecars for the dormant writer-origin projection.
const writerOriginSources = new WeakMap();
const writerOriginOutputs = new WeakMap();

export function createWriterOriginContext() {
  return {
    sourcePaths: new WeakMap(),
    sourceIdentities: new WeakMap(),
    originalIdentities: new WeakMap(),
    nextIdentity: 0,
    outputOrigins: new WeakMap(),
  };
}

export function markWriterOriginSource(source, path, context, original = source) {
  let identity = context.originalIdentities.get(original);
  if (identity === undefined) {
    identity = context.nextIdentity++;
    context.originalIdentities.set(original, identity);
  }
  context.sourcePaths.set(source, [...path]);
  context.sourceIdentities.set(source, identity);
  writerOriginSources.set(source, context);
}

export function writerOriginContextOf(source) {
  return writerOriginSources.get(source);
}

export function writerOriginsOf(output, context) {
  return context.outputOrigins.get(output) ?? [];
}

export function tagWriterOrigin(output, source, role = "auto") {
  const context = writerOriginSources.get(source);
  const path = context?.sourcePaths.get(source);
  if (!output || !path || source?.type !== "atom") return;
  if (output.type !== "Identifier" && output.type !== "PrivateIdentifier") {
    return;
  }
  const records = context.outputOrigins.get(output) ?? [];
  const existing = records.find((record) =>
    record.spelling === source.value && record.path.length === path.length &&
    record.path.every((part, index) => part === path[index])
  );
  const snapshotIdentity = context.sourceIdentities.get(source);
  if (existing) {
    if (existing.role === "auto" && role !== "auto") existing.role = role;
  } else {
    records.push({ path: [...path], spelling: source.value, role, snapshotIdentity });
  }
  context.outputOrigins.set(output, records);
  writerOriginOutputs.set(output, context);
}

export function tagWriterOriginTree(output, source, role = "auto") {
  if (!writerOriginSources.has(source)) return;
  if (!output || typeof output !== "object") return;
  if (output.type === "Identifier" || output.type === "PrivateIdentifier") {
    tagWriterOrigin(output, source, role);
    return;
  }
  for (const value of Object.values(output)) {
    if (Array.isArray(value)) {
      value.forEach((child) => tagWriterOriginTree(child, source, role));
    } else if (value && typeof value === "object") {
      tagWriterOriginTree(value, source, role);
    }
  }
}

export function copyWriterOrigin(source, target) {
  const context = writerOriginOutputs.get(source);
  const records = context?.outputOrigins.get(source);
  if (records) {
    const copied = context.outputOrigins.get(target) ?? [];
    for (const record of records) {
      const existing = copied.find((candidate) =>
        candidate.spelling === record.spelling &&
        candidate.path.length === record.path.length &&
        candidate.path.every((part, index) => part === record.path[index])
      );
      if (!existing) copied.push({ ...record, path: [...record.path] });
      else if (existing.role === "auto" && record.role !== "auto") {
        existing.role = record.role;
      }
    }
    context.outputOrigins.set(target, copied);
    writerOriginOutputs.set(target, context);
  }
  return target;
}
