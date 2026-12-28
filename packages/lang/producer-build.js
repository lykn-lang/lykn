/** Private, synchronous producer builds. Receipts have meaning only to their issuer. */
import { read } from "./reader.js";
import { prepareProducerExpansion } from "./expander-core.js";
import { compile, compileExpr } from "./compiler.js";
import { decodeIdentifierEscapes, toJsIdentifier } from "./identifier.js";
import { isBuiltinTypeName, isExactFunctionHead } from "./surface-type-context.js";
import { validateReservedNames } from "./binding.js";
import { readTypeInterfaces } from "./versioned-type-interfaces.js";
import { buildHelper } from "./verified-helper.js";
import { typeConstructors } from "./type-constructors.js";
import { validateImportGroups } from "./import-groups.js";

const builtins = new Set(["any", "number", "string", "boolean", "function", "object",
  "array", "symbol", "bigint", "promise"]);
const fail = (message) => { throw new TypeError("producer build: " + message); };
const atom = (n) => n?.type === "atom" && /^[\p{L}_$][\p{L}\p{N}_$-]*$/u.test(n.value);
const head = (n, name) => n?.type === "list" && n.values[0]?.type === "atom" &&
  n.values[0].value === name;

function dataRecord(value, allowed, required, label) {
  if (!value || typeof value !== "object" || Array.isArray(value) ||
      ![null, Object.prototype].includes(Object.getPrototypeOf(value))) fail(label + " must be a data record");
  const result = Object.create(null);
  for (const key of Reflect.ownKeys(value)) {
    const descriptor = Object.getOwnPropertyDescriptor(value, key);
    if (!allowed.includes(key) || !Object.hasOwn(descriptor, "value")) fail("invalid " + label + " field");
    result[key] = descriptor.value;
  }
  if (required.some((key) => !Object.hasOwn(result, key))) fail("missing " + label + " field");
  return result;
}

function optionsFor(input) {
  const o = dataRecord(input, ["moduleId", "assertions", "profile", "owner"], ["moduleId"], "options");
  if (typeof o.moduleId !== "string" || !o.moduleId.trim()) fail("moduleId is required");
  const assertions = Object.hasOwn(o, "assertions") ? o.assertions : "checked";
  if (assertions !== "checked") fail("only checked assertions are supported by the JS compiler");
  const profile = Object.hasOwn(o, "profile") ? o.profile : "lykn.adt.v2";
  if (profile !== "lykn.adt.v1" && profile !== "lykn.adt.v2") fail("unsupported profile");
  if (profile === "lykn.adt.v2" && Object.hasOwn(o, "profile") ? typeof o.owner !== "string" || !o.owner : Object.hasOwn(o, "owner")) {
    fail("v2 requires an owner and v1 forbids one");
  }
  return Object.freeze({ moduleId: o.moduleId, assertions,
    ...(Object.hasOwn(o, "profile") ? { profile } : {}), ...(o.owner ? { owner: o.owner } : {}) });
}

// Admit direct declarations and explicit exports. Function bodies and mapping
// signatures are checked by the ordinary parametric checker before publication.
function admit(forms, options) {
  const owners = new Map();
  const functions = new Set();
  const exported = new Set();
  const typedExports = new Set();
  const callableExports = new Set();
  const fields = [];
  for (const form of forms) {
    if (head(form, "type")) {
      const headNode = form.values[1];
      const name = headNode?.type === "list" ? headNode.values[0] : headNode;
      const parameters = headNode?.type === "list" ? headNode.values.slice(1) : [];
      if (!atom(name) || owners.has(name.value) || isBuiltinTypeName(name.value) || form.values.length < 3) {
        fail("expected a unique direct type");
      }
      if (headNode?.type === "list" && !parameters.length) fail("expected type parameters");
      const slots = new Set();
      for (const parameter of parameters) {
        if (!atom(parameter) || isBuiltinTypeName(parameter.value) || parameter.value === name.value ||
            slots.has(parameter.value)) fail("invalid type parameter");
        slots.add(parameter.value);
      }
      owners.set(name.value, slots);
      for (const variant of typeConstructors(form.values.slice(1))) {
        if (atom(variant)) continue;
        if (variant?.type !== "list" || !atom(variant.values[0]) || variant.values.length < 1 ||
            variant.values.length % 2 !== 1) fail("expected a case with typed fields");
        for (let i = 1; i < variant.values.length; i += 2) {
          const type = variant.values[i];
          if (!atom(variant.values[i + 1])) fail("expected a typed field");
          fields.push([type, slots]);
        }
      }
    } else if (head(form, "func")) {
      const h = form.values[1];
      const name = h?.type === "list" ? h.values[0] : null;
      if (!atom(name) || h.values.length < 2 || functions.has(name.value)) fail("expected a unique direct generic function");
      functions.add(name.value);
    } else if (head(form, "exports")) {
      if (form.values.length < 2) fail("expected an explicit type export");
      for (const item of form.values.slice(1)) {
        const typed = head(item, "type") && item.values.length === 2;
        const name = typed ? item.values[1] : item;
        if (!atom(name) || exported.has(name.value)) fail("expected unique explicit type or callable exports");
        exported.add(name.value);
        (typed ? typedExports : callableExports).add(name.value);
      }
    } else fail("only direct type declarations and explicit type exports are supported");
  }
  if (!owners.size || !exported.size) fail("a producer needs a type and an explicit type export");
  for (const name of exported) if (!owners.has(name) && !functions.has(name)) fail("unknown export " + name);
  for (const name of typedExports) if (!owners.has(name)) fail("expected unique explicit type exports");
  for (const name of callableExports) if (!functions.has(name)) fail("expected unique explicit type exports or callable exports");
  function checkType(node, slots) {
    if (node?.type === "keyword") {
      if (!builtins.has(node.value) && !slots.has(node.value) && !owners.has(node.value)) {
        fail("unknown field type " + node.value);
      }
    } else if (node?.type === "list" && node.values[0]?.type === "keyword" &&
        owners.has(node.values[0].value)) {
      for (const argument of node.values.slice(1)) checkType(argument, slots);
    } else fail("unsupported field type");
  }
  for (const [type, slots] of fields) checkType(type, slots);
  if (options.owner && !owners.has(options.owner)) fail("unknown selected owner");
  if (options.owner && !exported.has(options.owner)) fail("selected owner must be explicitly exported");
}

function freezeData(value) {
  if (value && typeof value === "object") {
    for (const child of Object.values(value)) freezeData(child);
    Object.freeze(value);
  }
  return value;
}

// Retain the nominal owner check when the ordinary generic lowering erases an
// application. Type arguments remain erased at runtime.
function preserveApplicationGuards(types) {
  if (!types) return;
  for (const owner of types.owners.values()) {
    const lowered = types.loweredForms.get(owner.form) ?? (!owner.generic ? owner.form : null);
    if (!lowered) fail("generic declaration was not lowered");
    for (const [index, variant] of owner.constructors.entries()) {
      if (variant.type !== "list") continue;
      const target = lowered.values[3].values[index];
      for (let i = 1; i < variant.values.length; i += 2) {
        if (variant.values[i].type !== "list") continue;
        const fieldName = variant.values[i + 1].value;
        const field = owner.fields.find(([caseName, name]) => caseName === variant.values[0].value && name === fieldName);
        if (!Array.isArray(field?.[2]) || !field[2][0]?.name) fail("unresolved applied owner");
        target.values[i] = { type: "keyword", value: field[2][0].name };
      }
    }
  }
}

function interfaceFor(moduleId, owners, types, forms) {
  const ref = (name) => ({ moduleId, declarationId: name });
  const names = new Set(owners.map((owner) => owner.name));
  function wireType(type, scope) {
    if (typeof type === "string" && builtins.has(type)) return { kind: "builtin", keyword: type };
    if (type?.owner === scope && Number.isInteger(type.index)) return { kind: "param", binderId: type.index };
    const target = Array.isArray(type) ? type[0] : type;
    if (!target?.name || types.owners.get(target.name) !== target || !names.has(target.name)) {
      fail("unresolved generic field type");
    }
    return { kind: "owner", ownerRef: ref(target.name),
      arguments: Array.isArray(type) ? type.slice(1).map((arg) => wireType(arg, scope)) : [] };
  }
  const typeDefinitions = owners.map((owner) => {
    const version = owner.frozen ? 2 : 1;
    const resolved = types?.owners.get(owner.name);
    const parameters = resolved?.generic
      ? [...resolved.slots].map(([name, slot]) => ({ name, binderId: slot.index })) : [];
    const cases = owner.cases.map((variant) => ({
      name: variant.name, fields: variant.fields.map(({ name, keyword, owner: target }) => {
        if (resolved?.fields.length) {
          const field = resolved.fields.find(([caseName, fieldName]) => caseName === variant.name && fieldName === name);
          if (!field) fail("missing resolved field " + variant.name + "." + name);
          return { name, type: wireType(field[2], resolved) };
        }
        if (builtins.has(keyword)) return { name, type: { kind: "builtin", keyword } };
        if (!target || !names.has(target)) fail("unresolved field owner " + keyword);
        return { name, type: { kind: "owner", ownerRef: ref(target), arguments: [] } };
      }),
    }));
    return { ownerRef: ref(owner.name), name: owner.name, visibility: owner.abi ? "public" : "private",
      runtimeAbi: "lykn.adt.v" + version, parameters,
      producerProfile: { id: "lykn.adt.producer", version,
        capabilities: [version === 1 ? "mutable-payload" : "outer-case-frozen"] }, cases };
  });
  const exports = owners.filter((owner) => owner.abi).map((owner) =>
    ({ name: owner.name, ownerRef: ref(owner.name), ...owner.abi }));
  const callables = [];
  const functions = forms.filter((form) => head(form, "func"));
  const publicNames = new Set(forms.filter((form) => head(form, "exports"))
    .flatMap((form) => form.values.slice(1).filter((n) => n.type === "atom").map((n) => n.value)));
  for (const form of functions) {
    const h = form.values[1];
    const name = (h?.type === "list" ? h.values[0] : h)?.value;
    // Private helpers were checked during expansion. Their signatures are
    // unnecessary at the module boundary.
    if (!publicNames.has(name)) continue;
    const slots = new Map((h?.type === "list" ? h.values.slice(1) : [])
      .map((p, i) => [p.value, i]));
    const clauses = new Map();
    for (let i = 2; i < form.values.length; i += 2) clauses.set(form.values[i]?.value, form.values[i + 1]);
    function type(t) {
      if (t?.type === "keyword") {
        if (slots.has(t.value)) return { kind: "param", binderId: slots.get(t.value) };
        if (builtins.has(t.value)) return { kind: "builtin", keyword: t.value };
        if (names.has(t.value)) return { kind: "owner", ownerRef: ref(t.value), arguments: [] };
      }
      if (t?.type === "list" && t.values[0]?.type === "keyword") {
        const base = t.values[0].value;
        if (isExactFunctionHead(base) && t.values.length === 3 && t.values[1]?.type === "list") {
          return { kind: "function", parameters: t.values[1].values.map(type), result: type(t.values[2]) };
        }
        if (names.has(base)) return { kind: "owner", ownerRef: ref(base), arguments: t.values.slice(1).map(type) };
      }
      fail("unsupported callable signature type");
    }
    const args = clauses.get("args");
    if (args?.type !== "list" || args.values.length % 2 || !clauses.has("returns")) fail("invalid callable signature");
    const parameters = [];
    for (let i = 0; i < args.values.length; i += 2) parameters.push(type(args.values[i]));
    const callableRef = ref(name);
    callables.push({ callableRef, name, parameters: [...slots].map(([name, binderId]) => ({ name, binderId })),
      signature: { kind: "function", parameters, result: type(clauses.get("returns")) } });
    exports.push({ name, callableRef, valueExport: physical(name) });
  }
  return { schema: "lykn.type-interfaces", version: 2, currentModuleId: moduleId,
    modules: [{ moduleId, imports: [], typeDefinitions, callables, exports }] };
}

function checkEmittedExports(typeInterfaces, forms) {
  const expected = typeInterfaces.modules[0].exports.flatMap((item) =>
    item.callableRef ? [item.valueExport] :
      [item.namespaceExport, item.ownerTokenExport, ...Object.values(item.caseExports)]);
  const actual = [];
  for (const form of forms) {
    if (!head(form, "export")) continue;
    const statement = compileExpr(form);
    if (statement.type !== "ExportNamedDeclaration" || statement.source || statement.declaration) {
      fail("producer emitted an unsupported export");
    }
    for (const specifier of statement.specifiers) actual.push(specifier.exported.name);
  }
  const names = actual.map(decodeIdentifierEscapes);
  if (names.length !== expected.length || new Set(names).size !== names.length ||
      expected.some((name) => !names.includes(name))) fail("emitted exports disagree with the interface");
}

// Compare inert data without invoking accessors or serialization hooks.
export function sameData(expected, actual) {
  if (expected === null || typeof expected !== "object") return Object.is(expected, actual);
  if (!actual || typeof actual !== "object" || Array.isArray(expected) !== Array.isArray(actual) ||
      (!Array.isArray(actual) && ![null, Object.prototype].includes(Object.getPrototypeOf(actual)))) return false;
  const keys = Reflect.ownKeys(expected);
  if (Reflect.ownKeys(actual).length !== keys.length) return false;
  return keys.every((key) => {
    const descriptor = Object.getOwnPropertyDescriptor(actual, key);
    return descriptor && Object.hasOwn(descriptor, "value") && sameData(expected[key], descriptor.value);
  });
}

function dataList(value, label) {
  if (!Array.isArray(value) || Reflect.ownKeys(value).length !== value.length + 1) fail("invalid " + label);
  const result = [];
  for (let i = 0; i < value.length; i++) {
    const d = Object.getOwnPropertyDescriptor(value, String(i));
    if (!d || !Object.hasOwn(d, "value")) fail("invalid " + label);
    result.push(d.value);
  }
  return result;
}

const text = (value, label) => {
  if (typeof value !== "string" || !value.trim()) fail("invalid " + label);
  return value;
};
const physical = (name) => decodeIdentifierEscapes(toJsIdentifier(name));
const astAtom = (value) => ({ type: "atom", value });
const astString = (value) => ({ type: "string", value });
const astList = (...values) => ({ type: "list", values });
const astAlias = (from, to) => astList(astAtom("alias"), astAtom(from), astAtom(to));
const localSpecifier = (s) => !s.includes("\\") && ![...s].some((c) => c.codePointAt(0) < 32 || c.codePointAt(0) === 127) &&
  /^(?:\.\/|\.\.\/)[^?#]+\.m?js(?:[?#].*)?$/.test(s);

export function closureInputs(input) {
  const root = dataRecord(input, ["currentModuleId", "units"], ["currentModuleId", "units"], "closure");
  const currentModuleId = text(root.currentModuleId, "currentModuleId");
  const seen = new Set();
  const units = dataList(root.units, "units").map((value) => {
    const u = dataRecord(value, ["moduleId", "source", "options", "imports"],
      ["moduleId", "source", "options", "imports"], "unit");
    const moduleId = text(u.moduleId, "moduleId");
    if (seen.has(moduleId)) fail("duplicate module " + moduleId);
    seen.add(moduleId);
    const options = optionsFor(u.options);
    if (options.moduleId !== moduleId) fail(moduleId + ": options moduleId mismatch");
    const specifiers = new Set();
    const imports = dataList(u.imports, moduleId + " imports").map((edge) => {
      const e = dataRecord(edge, ["specifier", "targetModuleId"], ["specifier", "targetModuleId"], "edge");
      const specifier = text(e.specifier, "specifier");
      if (specifiers.has(specifier)) fail(moduleId + ": duplicate edge " + specifier);
      specifiers.add(specifier);
      return { specifier, targetModuleId: text(e.targetModuleId, "targetModuleId") };
    });
    if (typeof u.source !== "string") fail(moduleId + ": source must be text");
    return { moduleId, source: u.source, options, imports };
  });
  return { currentModuleId, units };
}

function parseClosureUnit(unit) {
  const forms = read(unit.source);
  const barrel = forms.some((form) => head(form, "import"));
  const edges = new Map(unit.imports.map((e) => [e.specifier, e.targetModuleId]));
  if (!barrel) {
    if (edges.size) fail("unrepresented import edges");
    return { kind: "producer" };
  }
  if (unit.options.owner) fail("a forwarding unit cannot select a producer owner");
  const bindings = new Map();
  const functions = new Map();
  const imports = [];
  const exports = [];
  const used = new Set();
  const locals = new Set();
  const exported = new Set();
  for (const form of forms) {
    if (head(form, "import")) {
      validateImportGroups(form);
      const [, path, specs] = form.values;
      if (path?.type !== "string" || form.values.length > 3 ||
          !localSpecifier(path.value) ||
          (specs !== undefined && (specs.type !== "list" || !specs.values.length))) fail("unsupported import");
      const specifier = path.value;
      if (!edges.has(specifier)) fail("missing edge " + specifier);
      used.add(specifier);
      const entries = [];
      for (const spec of specs?.values ?? []) {
        const from = atom(spec) ? spec : head(spec, "alias") && spec.values.length === 3 ? spec.values[1] : null;
        const local = atom(spec) ? spec : spec?.values?.[2];
        if (!atom(from) || !atom(local)) fail("unsupported named import " + specifier);
        const name = physical(local.value);
        if (locals.has(name)) fail("duplicate local import " + local.value);
        locals.add(name);
        const binding = { specifier, target: edges.get(specifier), from: from.value, local: local.value };
        bindings.set(local.value, binding);
        entries.push(binding);
      }
      imports.push({ specifier, entries });
    } else if (head(form, "exports")) {
      if (form.values.length < 2) fail("empty export");
      for (const name of form.values.slice(1)) {
        if (!atom(name) || exported.has(physical(name.value))) fail("duplicate or unsupported export");
        exported.add(physical(name.value));
        exports.push(name.value);
      }
    } else if (head(form, "func")) {
      const h = form.values[1];
      const name = h?.type === "list" ? h.values[0] : h;
      if (!atom(name) || functions.has(name.value)) fail("invalid or duplicate helper");
      functions.set(name.value, form);
    } else fail("only named imports, functions and exports are supported in a forwarding unit");
  }
  if (used.size !== edges.size) fail("unrepresented import edges");
  for (const name of exports) if (!bindings.has(name) && !functions.has(name)) fail("unresolved local export " + name);
  for (const name of functions.keys()) {
    if ([...bindings.keys()].some((local) => physical(local) === physical(name))) fail("colliding helper " + name);
  }
  validateReservedNames(forms);
  return { kind: functions.size ? "helper" : "barrel", bindings, imports, exports, functions, forms };
}

function forwardProduct(unit, parsed, resolve) {
  const exports = parsed.exports.map((name) => resolve(unit.moduleId, name));
  const forms = [];
  const expected = [];
  for (const imp of parsed.imports) {
    const pairs = [];
    const specs = imp.entries.map((binding) => {
      const original = resolve(binding.target, binding.from);
      const value = original.valueExport ?? original.namespaceExport;
      pairs.push([value, physical(binding.local)]);
      return astAlias(value, binding.local);
    });
    forms.push(astList(astAtom("import"), astString(imp.specifier), ...(specs.length ? [astList(...specs)] : [])));
    expected.push({ kind: "ImportDeclaration", source: imp.specifier, pairs });
  }
  for (const item of exports) {
    const binding = parsed.bindings.get(item.name);
    const original = resolve(binding.target, binding.from);
    if (item.callableRef) {
      forms.push(astList(astAtom("export"), astString(binding.specifier),
        astList(astAtom("names"), astAlias(original.valueExport, item.valueExport))));
      expected.push({ kind: "ExportNamedDeclaration", source: binding.specifier,
        pairs: [[original.valueExport, item.valueExport]] });
      continue;
    }
    const aliases = [astAlias(original.namespaceExport, item.namespaceExport),
      astAlias(original.ownerTokenExport, item.ownerTokenExport),
      ...Object.keys(item.caseExports).map((name) => astAlias(original.caseExports[name], item.caseExports[name]))];
    forms.push(astList(astAtom("export"), astString(binding.specifier), astList(astAtom("names"), ...aliases)));
    expected.push({ kind: "ExportNamedDeclaration", source: binding.specifier,
      pairs: [[original.namespaceExport, item.namespaceExport], [original.ownerTokenExport, item.ownerTokenExport],
        ...Object.keys(item.caseExports).map((name) => [original.caseExports[name], item.caseExports[name]])] });
  }
  const javascript = compile(forms);
  for (const [index, form] of forms.entries()) {
    const statement = compileExpr(form);
    const check = expected[index];
    if (statement.type !== check.kind || statement.source?.value !== check.source ||
        statement.specifiers.length !== check.pairs.length) fail("forwarding emission mismatch");
    for (const [slot, spec] of statement.specifiers.entries()) {
      const pair = check.pairs[slot];
      const from = spec.imported ?? spec.local;
      const to = spec.exported ?? spec.local;
      if (decodeIdentifierEscapes(from.name) !== pair[0] || decodeIdentifierEscapes(to.name) !== pair[1]) {
        fail("forwarding binding mismatch");
      }
    }
  }
  return { javascript, exports };
}

function buildClosureData(request, build, forest = false) {
  const { currentModuleId, units } = request;
  const byId = new Map(units.map((u) => [u.moduleId, u]));
  if (!byId.has(currentModuleId)) fail("missing current module " + currentModuleId);
  const parsed = new Map();
  for (const unit of units) {
    try { parsed.set(unit.moduleId, parseClosureUnit(unit)); }
    catch (e) { fail(unit.moduleId + ": " + e.message); }
  }
  const reached = new Set();
  function visit(id) {
    if (reached.has(id)) return;
    const unit = byId.get(id);
    if (!unit) fail("missing module " + id);
    reached.add(id);
    for (const edge of unit.imports) {
      if (!byId.has(edge.targetModuleId)) fail(id + ": missing target for " + edge.specifier);
      visit(edge.targetModuleId);
    }
  }
  visit(currentModuleId);
  if (!forest && reached.size !== units.length) fail("detached module records");
  if (forest) for (const unit of units) visit(unit.moduleId);
  const records = new Map();
  const javascript = new Map();
  const definitions = new Map();
  for (const unit of units) {
    if (parsed.get(unit.moduleId).kind !== "producer") continue;
    try {
      const product = build(unit.source, unit.options);
      const record = product.typeInterfaces.modules[0];
      records.set(unit.moduleId, record);
      javascript.set(unit.moduleId, product.javascript);
      for (const d of record.typeDefinitions) definitions.set(JSON.stringify([d.ownerRef.moduleId, d.ownerRef.declarationId]), d);
    } catch (e) { fail(unit.moduleId + ": " + e.message); }
  }
  const resolved = new Map();
  function resolve(id, name, seen = new Set()) {
    const normalized = physical(name);
    const key = JSON.stringify([id, normalized]);
    if (resolved.has(key)) return resolved.get(key);
    if (seen.has(key)) fail(id + ": ungrounded export cycle for " + name);
    const next = new Set(seen).add(key);
    const unit = parsed.get(id);
    let result;
    if (unit.kind === "producer") result = records.get(id).exports.find((e) => physical(e.name) === normalized);
    else if (unit.kind === "helper" && unit.functions.has(name)) {
      ensureRecord(id);
      result = records.get(id).exports.find((e) => physical(e.name) === normalized);
    } else if (unit.exports.some((entry) => physical(entry) === normalized)) {
      const exportedName = unit.exports.find((entry) => physical(entry) === normalized);
      const binding = unit.bindings.get(exportedName);
      if (!binding) {
        ensureRecord(id);
        result = records.get(id).exports.find((e) => physical(e.name) === normalized);
        if (!result) fail(id + ": missing or private export " + name);
        resolved.set(key, result);
        return result;
      }
      const original = resolve(binding.target, binding.from, next);
      if (original.callableRef) {
        result = { name: exportedName, callableRef: original.callableRef, valueExport: physical(exportedName) };
        resolved.set(key, result);
        return result;
      }
      const definition = definitions.get(JSON.stringify([original.ownerRef.moduleId, original.ownerRef.declarationId]));
      const version = definition.runtimeAbi === "lykn.adt.v1" ? 1 : 2;
      const p = physical(exportedName);
      result = { name: exportedName, ownerRef: original.ownerRef, namespaceExport: p,
        ownerTokenExport: `__lykn_adt_v${version}_owner_${p}`,
        caseExports: Object.fromEntries(definition.cases.map((c) =>
          [c.name, `__lykn_adt_v${version}_case_${p}_${physical(c.name)}`])) };
    }
    if (!result) fail(id + ": missing or private export " + name);
    resolved.set(key, result);
    return result;
  }
  const building = new Set();
  function ensureRecord(id) {
    if (records.has(id)) return;
    if (building.has(id)) fail("cyclic helper dependency " + id);
    building.add(id);
    const unit = byId.get(id);
    const p = parsed.get(id);
    try {
      if (p.kind === "helper") {
        for (const edge of unit.imports) ensureRecord(edge.targetModuleId);
        const dependencies = new Map();
        const collect = (id) => {
          if (dependencies.has(id)) return;
          ensureRecord(id);
          dependencies.set(id, records.get(id));
          for (const edge of byId.get(id).imports) collect(edge.targetModuleId);
        };
        for (const edge of unit.imports) collect(edge.targetModuleId);
        const product = buildHelper(unit, p, [...dependencies.values()]);
        records.set(id, product.record);
        javascript.set(id, product.javascript);
        return;
      }
      for (const binding of p.bindings.values()) resolve(binding.target, binding.from);
      const product = forwardProduct(unit, p, resolve);
      records.set(unit.moduleId, { moduleId: unit.moduleId, imports: unit.imports,
        typeDefinitions: [], callables: [], exports: product.exports });
      javascript.set(unit.moduleId, product.javascript);
    } catch (e) { fail(unit.moduleId + ": " + e.message); }
    finally { building.delete(id); }
  }
  for (const unit of units) if (parsed.get(unit.moduleId).kind !== "producer") ensureRecord(unit.moduleId);
  return units.map((unit) => {
    const reachable = new Set();
    function collect(id) {
      if (reachable.has(id)) return;
      reachable.add(id);
      for (const e of byId.get(id).imports) collect(e.targetModuleId);
    }
    collect(unit.moduleId);
    const typeInterfaces = { schema: "lykn.type-interfaces", version: 2, currentModuleId: unit.moduleId,
      modules: units.filter((u) => reachable.has(u.moduleId)).map((u) => records.get(u.moduleId)) };
    try { readTypeInterfaces(typeInterfaces, unit.moduleId); }
    catch (e) { fail(unit.moduleId + ": " + e.message); }
    return { moduleId: unit.moduleId, javascript: javascript.get(unit.moduleId), typeInterfaces };
  });
}

/** Internal rebuild for a consumer with several independent dependency roots. */
export function rebuildProducerForest(input) {
  const request = freezeData(closureInputs(input));
  return freezeData(buildClosureData(request, createProducerCompiler().build, true));
}

/** Each instance issues and recognizes its own receipts. No persistent authority is exported. */
export function createProducerCompiler() {
  const receipts = new WeakMap();
  const closures = new WeakMap();
  const issuer = {
    build(source, input) {
      if (typeof source !== "string") fail("source must be text");
      const options = optionsFor(input);
      const forms = read(source);
      admit(forms, options);
      const selection = options.owner
        ? { adtProducerProfile: "frozen-outer-v2", adtProducerOwner: options.owner } : {};
      const owners = [];
      const collect = Object.assign((owner) => owners.push(owner), {
        prepare: preserveApplicationGuards, frozenDefault: !options.profile,
      });
      const unit = prepareProducerExpansion(forms, { strict: true, ...selection }, collect);
      const javascript = compile(unit.result);
      const typeInterfaces = interfaceFor(options.moduleId, owners, unit.typeContext.parametricTypes, forms);
      readTypeInterfaces(typeInterfaces, options.moduleId);
      checkEmittedExports(typeInterfaces, unit.result);
      freezeData(typeInterfaces);
      const receipt = Object.freeze(Object.create(null));
      receipts.set(receipt, { source, options, javascript, typeInterfaces });
      return Object.freeze({ receipt, javascript, typeInterfaces });
    },
    verify(receipt, input) {
      const built = receipts.get(receipt);
      if (!built) fail("foreign or unknown receipt; rebuild with this compiler instance");
      const e = dataRecord(input, ["source", "options", "javascript", "typeInterfaces"],
        ["source", "options", "javascript", "typeInterfaces"], "verification");
      if (e.source !== built.source) fail("source mismatch");
      if (!sameData(built.options, optionsFor(e.options))) fail("options mismatch");
      if (e.javascript !== built.javascript) fail("JavaScript mismatch");
      if (!sameData(built.typeInterfaces, e.typeInterfaces)) fail("interface mismatch");
      return true;
    },
  };
  return Object.freeze({
    ...issuer,
    buildClosure(input) {
      const request = freezeData(closureInputs(input));
      const products = freezeData(buildClosureData(request, issuer.build));
      const receipt = Object.freeze(Object.create(null));
      closures.set(receipt, { request, products });
      return Object.freeze({ receipt, products });
    },
    verifyClosure(receipt, input) {
      const built = closures.get(receipt);
      if (!built) fail("foreign or unknown closure receipt; rebuild with this compiler instance");
      const e = dataRecord(input, ["currentModuleId", "units", "products"],
        ["currentModuleId", "units", "products"], "closure verification");
      const request = closureInputs({ currentModuleId: e.currentModuleId, units: e.units });
      if (!sameData(built.request, request)) fail("closure inputs mismatch");
      if (!sameData(built.products, e.products)) fail("closure products mismatch");
      return true;
    },
  });
}
