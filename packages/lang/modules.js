/** Opt-in synchronous compilation of source consumers against rebuilt modules. */
import { read } from "./reader.js";
import { compile as emit } from "./compiler.js";
import { expand } from "./expander-browser.js";
import { normalizeCompileOptions } from "./compile-options.js";
import { prepareImportedExpansion } from "./expander-core.js";
import { readTypeInterfaces } from "./versioned-type-interfaces.js";
import { closureInputs, rebuildProducerForest, sameData } from "./producer-build.js";
import { decodeIdentifierEscapes, toJsIdentifier } from "./identifier.js";

const fail = (message) => { throw new TypeError("modules: " + message); };
const physical = (name) => decodeIdentifierEscapes(toJsIdentifier(name));
const head = (form, name) => form?.type === "list" &&
  form.values[0]?.type === "atom" && form.values[0].value === name;
const atom = (value) => ({ type: "atom", value });
const keyword = (value) => ({ type: "keyword", value });
const list = (...values) => ({ type: "list", values });
const refKey = (ref) => JSON.stringify([ref.moduleId, ref.declarationId]);
const issued = new WeakMap();

function record(value, keys, required = keys) {
  if (!value || typeof value !== "object" || Array.isArray(value) ||
      ![null, Object.prototype].includes(Object.getPrototypeOf(value))) fail("expected a data record");
  const result = Object.create(null);
  for (const key of Reflect.ownKeys(value)) {
    const d = Object.getOwnPropertyDescriptor(value, key);
    if (!keys.includes(key) || !Object.hasOwn(d, "value")) fail("invalid option " + String(key));
    result[key] = d.value;
  }
  if (required.some((key) => !Object.hasOwn(result, key))) fail("missing option");
  return result;
}

/** Build real source products using the same checked producer route used on reuse. */
export function buildModules(request) {
  const input = closureInputs(request);
  const products = rebuildProducerForest(input);
  issued.set(products, input.units);
  return products;
}

function edgesFor(source, input) {
  if (!Array.isArray(input)) fail("imports must be an array");
  const edges = [];
  for (let i = 0; i < input.length; i++) {
    const d = Object.getOwnPropertyDescriptor(input, String(i));
    if (!d || !Object.hasOwn(d, "value")) fail("invalid imports");
    const edge = record(d.value, ["specifier", "targetModuleId"]);
    if (typeof edge.specifier !== "string" || typeof edge.targetModuleId !== "string" ||
        !edge.targetModuleId.trim()) fail("invalid edge");
    edges.push({ specifier: edge.specifier, targetModuleId: edge.targetModuleId });
  }
  if (Reflect.ownKeys(input).length !== input.length + 1) fail("invalid imports");
  const bySpecifier = new Map(edges.map((e) => [e.specifier, e.targetModuleId]));
  if (bySpecifier.size !== edges.length) fail("duplicate edge");
  const forms = read(source);
  const used = new Set();
  const bindings = [];
  const locals = new Set();
  function inspect(form, top) {
    if (form?.type !== "list") return;
    const name = form.values[0]?.value;
    if (["import-macros", "macro", "kernel:import", "kernel:export", "kernel:exports"].includes(name) ||
        (!top && ["import", "export", "exports"].includes(name)) || name === "import" && !head(form, "import")) {
      fail("unsupported typed interop " + name);
    }
    if (name === "export" && form.values[1]?.type === "string") fail("unsupported direct reexport");
    if (name === "import") {
      const [, path, specs] = form.values;
      const s = path?.value;
      if (path?.type !== "string" || typeof s !== "string" ||
          !/^(?:\.\/|\.\.\/)[^?#\\]+\.m?js(?:[?#].*)?$/.test(s) ||
          [...s].some((c) => c.codePointAt(0) < 32 || c.codePointAt(0) === 127) ||
          form.values.length > 3 || specs !== undefined &&
          (specs.type !== "list" || !specs.values.length)) fail("unsupported import");
      if (!bySpecifier.has(s)) fail("missing edge " + s);
      used.add(s);
      for (const spec of specs?.values ?? []) {
        const from = spec.type === "atom" ? spec :
          head(spec, "alias") && spec.values.length === 3 ? spec.values[1] : null;
        const local = spec.type === "atom" ? spec : spec.values?.[2];
        if (from?.type !== "atom" || local?.type !== "atom") fail("unsupported named import");
        if (locals.has(physical(local.value))) fail("duplicate local " + local.value);
        locals.add(physical(local.value));
        bindings.push({ specifier: s, from: from.value, local: local.value });
      }
      return;
    }
    for (const child of form.values) inspect(child, false);
  }
  for (const form of forms) inspect(form, true);
  if (used.size !== edges.length) fail("unrepresented edge");
  return { forms, edges, bindings };
}

// Adapt only the runtime nominal facts expected by the existing Surface expander.
// The separate parametric checker below receives every scoped argument.
function surfaceGraph(wire) {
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
    findExport(specifier, name) { return graph.resolveExport(specifier, name); },
    case(ref, name) { return definitions.get(refKey(ref))?.cases.find((c) => physical(c.name) === physical(name)) ?? null; },
  };
}

// Represent the verified owners in the existing lexical parametric checker.
// Synthetic names are private to this analysis and never enter emitted code.
function importedOwners(graph, wire, bindings, forms) {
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
      ...owner.cases.map((c) => c.fields.length
        ? list(atom(c.name), ...c.fields.flatMap((f) => [type(f.type), atom(f.name)]))
        : atom(c.name))));
  }
  const aliases = [];
  for (const binding of bindings) {
    const entry = graph.resolveExport(binding.specifier, binding.from);
    if (!entry?.ownerRef) fail("missing or unsupported export " + binding.from + " from " + binding.specifier);
    aliases.push([binding.local, ids.get(refKey(entry.ownerRef))]);
  }
  return { forms: declarations, aliases };
}

/** Compile a strict consumer. Products are rebuilt and compared before analysis. */
function compileModules(source, options) {
  if (typeof source !== "string") fail("source must be text");
  const o = record(options, ["moduleId", "modules"]);
  if (typeof o.moduleId !== "string" || !o.moduleId.trim()) fail("moduleId is required");
  const m = record(o.modules, ["imports", "units", "products"]);
  const parsed = edgesFor(source, m.imports);
  if (!Array.isArray(m.units) || !m.units.length) fail("dependency units are required");
  // The first unit identifies the forest build. closureInputs validates every
  // unit as inert data before the producer reads its source or options.
  const first = Object.getOwnPropertyDescriptor(m.units, "0")?.value;
  const firstId = first && Object.getOwnPropertyDescriptor(first, "moduleId")?.value;
  const request = closureInputs({ currentModuleId: firstId, units: m.units });
  const original = issued.get(m.products);
  if (!original || !sameData(original, request.units)) fail("stale or foreign products; rebuild modules");
  const products = rebuildProducerForest(request);
  if (!sameData(products, m.products)) fail("stale or mismatched products");
  const byId = new Map(request.units.map((u) => [u.moduleId, u]));
  if (byId.has(o.moduleId)) fail("consumer moduleId conflicts with dependency");
  const reached = new Set();
  function visit(id) {
    if (reached.has(id)) return;
    const unit = byId.get(id);
    if (!unit) fail("missing dependency " + id);
    reached.add(id);
    for (const edge of unit.imports) visit(edge.targetModuleId);
  }
  for (const edge of parsed.edges) visit(edge.targetModuleId);
  if (reached.size !== byId.size) fail("detached dependency units");
  const records = new Map();
  for (const product of products) for (const mod of product.typeInterfaces.modules) {
    const prior = records.get(mod.moduleId);
    if (prior && !sameData(prior, mod)) fail("conflicting module " + mod.moduleId);
    records.set(mod.moduleId, mod);
  }
  const wire = { schema: "lykn.type-interfaces", version: 2, currentModuleId: o.moduleId,
    modules: [{ moduleId: o.moduleId, imports: parsed.edges, typeDefinitions: [], callables: [], exports: [] },
      ...records.values()] };
  const typeGraph = surfaceGraph(wire);
  const imported = importedOwners(typeGraph.graph, wire, parsed.bindings, parsed.forms);
  const unit = prepareImportedExpansion(parsed.forms, typeGraph, imported);
  return emit(unit.result);
}

/** Compile locally, with an exact v1 interface, or with source-backed modules. */
export function compile(source, options = {}) {
  const o = record(options, ["strict", "moduleId", "typeInterfaces", "adtProducerProfile",
    "adtProducerOwner", "modules"], []);
  if (Object.hasOwn(o, "modules")) {
    if (Reflect.ownKeys(o).some((k) => !["moduleId", "modules", "strict"].includes(k)) ||
        Object.hasOwn(o, "strict") && o.strict !== true) fail("modules require strict checked compilation");
    return compileModules(source, { moduleId: o.moduleId, modules: o.modules });
  }
  const context = normalizeCompileOptions(o);
  return emit(expand(read(source), context));
}
