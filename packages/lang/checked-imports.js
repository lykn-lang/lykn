/** Private adaptations for checked source-backed module compilation. */
import { readTypeInterfaces } from "./versioned-type-interfaces.js";
import { decodeIdentifierEscapes, toJsIdentifier } from "./identifier.js";
const fail = (message) => { throw new TypeError("modules: " + message); };
const physical = (name) => decodeIdentifierEscapes(toJsIdentifier(name));
const atom = (value) => ({ type: "atom", value });
const keyword = (value) => ({ type: "keyword", value });
const list = (...values) => ({ type: "list", values });
const refKey = (ref) => JSON.stringify([ref.moduleId, ref.declarationId]);

// Adapt only the runtime nominal facts expected by the existing Surface expander.
// The separate parametric checker below receives every scoped argument.
export function surfaceGraph(wire) {
  const graph = readTypeInterfaces(wire, wire.currentModuleId);
  const definitions = new Map();
  for (const module of wire.modules) for (const raw of module.typeDefinitions) {
    const owner = graph.owner(raw.ownerRef);
    const definition = { ...owner, cases: owner.cases.map((c) => ({ name: c.name,
      fields: c.fields.map((f) => ({ name: f.name, type: f.type.kind === "owner"
        ? { kind: "adt", ownerRef: f.type.ownerRef }
        : { kind: "builtin", keyword: f.type.kind === "builtin" ? f.type.keyword : "any" } })) })) };
    definitions.set(refKey(raw.ownerRef), definition);
  }
  const current = wire.modules.find((m) => m.moduleId === wire.currentModuleId);
  return {
    graph,
    definition(ref) { return definitions.get(refKey(ref)) ?? null; },
    currentDefinitions() { return current.typeDefinitions.map((d) => definitions.get(refKey(d.ownerRef))); },
    currentExports() { return current.exports; },
    checkRoutes(specifiers) {
      const expected = new Set(current.imports.map((i) => i.specifier));
      if (expected.size !== specifiers.size || [...expected].some((s) => !specifiers.has(s))) fail("import routes mismatch");
    },
    findExport(specifier, name) {
      const entry = graph.resolveExport(specifier, name);
      return entry?.ownerRef ? entry : null;
    },
    case(ref, name) { return definitions.get(refKey(ref))?.cases.find((c) => physical(c.name) === physical(name)) ?? null; },
  };
}

// Represent the verified owners in the existing lexical parametric checker.
// Synthetic names are private to this analysis and never enter emitted code.
export function importedOwners(graph, wire, bindings, forms) {
  const used = new Set();
  function names(node) {
    if (node?.type === "atom" || node?.type === "keyword") used.add(node.value);
    for (const child of node?.values ?? []) names(child);
  }
  for (const form of forms) names(form);
  const ids = new Map();
  let serial = 0;
  for (const module of wire.modules) for (const d of module.typeDefinitions) {
    let name;
    do { name = "$importedOwner" + serial++; } while (used.has(name));
    used.add(name);
    ids.set(refKey(d.ownerRef), name);
  }
  const declarations = [];
  for (const module of wire.modules) for (const d of module.typeDefinitions) {
    const owner = graph.owner(d.ownerRef);
    const name = ids.get(refKey(d.ownerRef));
    const slots = new Map(owner.parameters.map((p, i) => [p.binderId, "P" + i]));
    const type = (t) => {
      if (t.kind === "builtin") return keyword(t.keyword);
      if (t.kind === "param") return keyword(slots.get(t.binder.binderId));
      if (t.kind === "function") return list(keyword("function"), list(...t.parameters.map(type)), type(t.result));
      const target = keyword(ids.get(refKey(t.ownerRef)));
      return t.arguments.length ? list(target, ...t.arguments.map(type)) : target;
    };
    declarations.push(list(atom("type"),
      slots.size ? list(atom(name), ...[...slots.values()].map(atom)) : atom(name),
      keyword("constructors"), list(...owner.cases.map((c) => c.fields.length
        ? list(atom(c.name), ...c.fields.flatMap((f) => [type(f.type), atom(f.name)]))
        : atom(c.name)))));
  }
  const aliases = [];
  for (const binding of bindings) {
    const entry = graph.resolveExport(binding.specifier, binding.from);
    if (!entry?.ownerRef) fail("missing or unsupported export " + binding.from + " from " + binding.specifier);
    aliases.push([binding.local, ids.get(refKey(entry.ownerRef))]);
  }
  return { forms: declarations, aliases, ids };
}

// Build checker-only signatures from definitions in the freshly rebuilt forest.
// No declaration or body from the wire is emitted into the consumer.
export function importedCallables(graph, bindings, ids) {
  const result = [];
  for (const binding of bindings) {
    const entry = graph.resolveExport(binding.specifier, binding.from);
    if (!entry?.callableRef) continue;
    const callable = graph.callable(entry.callableRef);
    const slots = new Map(callable.parameters.map((p) => [p.binderId, p.name]));
    const type = (t) => {
      if (t.kind === "builtin") return keyword(t.keyword);
      if (t.kind === "param") return keyword(slots.get(t.binder.binderId));
      if (t.kind === "function") return list(keyword("function"), list(...t.parameters.map(type)), type(t.result));
      const owner = keyword(ids.get(refKey(t.ownerRef)));
      return t.arguments.length ? list(owner, ...t.arguments.map(type)) : owner;
    };
    const fn = callable.signature;
    const name = atom(binding.local);
    const head = list(name, ...[...slots.values()].map(atom));
    const params = list(...fn.parameters.flatMap((t, i) => [type(t), atom("$arg" + i)]));
    result.push(list(atom("func"), head, keyword("args"), params, keyword("returns"),
      type(fn.result), keyword("body"), atom("$unused")));
  }
  return result;
}

// The caller supplies only the freshly rebuilt, verified forest. A declaration
// clause establishes the association and the checked callable establishes its
// signature. An exported function with the same shape is never sufficient.
export function importedMappings(graph, bindings, sourceForms) {
  const declarations = new Map();
  for (const [moduleId, forms] of sourceForms) for (const form of forms) {
    if (form?.type !== "list" || form.values[0]?.value !== "type") continue;
    const h = form.values[1];
    const owner = h?.type === "list" ? h.values[0]?.value : h?.value;
    const target = form.values[5]?.values?.[0]?.values?.[1]?.value;
    if (owner && target) declarations.set(refKey({ moduleId, declarationId: owner }), target);
  }
  const entries = bindings.map((binding) => ({
    ...binding, entry: graph.resolveExport(binding.specifier, binding.from),
  }));
  const mappings = [];
  const installed = new Set();
  for (const binding of entries) {
    const ref = binding.entry?.ownerRef;
    if (!ref || installed.has(refKey(ref))) continue;
    const target = declarations.get(refKey(ref));
    const callable = entries.find(({ entry }) => entry?.callableRef &&
      entry.callableRef.moduleId === ref.moduleId && entry.callableRef.declarationId === target);
    if (callable) {
      mappings.push([binding.local, callable.local]);
      installed.add(refKey(ref));
    }
  }
  return mappings;
}
