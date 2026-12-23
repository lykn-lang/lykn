/** Closed, explicit v1 type interfaces. This reader never loads a module. */
import { decodeIdentifierEscapes, toJsIdentifier } from "./identifier.js";

const BUILTINS = new Set([
  "any", "number", "string", "boolean", "function", "object", "array",
  "symbol", "bigint", "promise",
]);
const physical = (name) => decodeIdentifierEscapes(toJsIdentifier(name));
const ownerKey = (ref) => JSON.stringify([ref.moduleId, ref.declarationId]);
const label = (ref) => `${ref.moduleId}/${ref.declarationId}`;
const fail = (message) => { throw new TypeError(`typeInterfaces: ${message}`); };
const nonempty = (value) => typeof value === "string" && value.trim().length > 0;
const identifier = (value) => typeof value === "string" &&
  /^[$_\p{ID_Start}][$\u200c\u200d\p{ID_Continue}]*$/u.test(decodeIdentifierEscapes(value));

function record(value, keys, where) {
  if (value === null || typeof value !== "object" || Array.isArray(value) ||
      ![Object.prototype, null].includes(Object.getPrototypeOf(value))) {
    fail(`${where} must be an object`);
  }
  const own = Reflect.ownKeys(value);
  if (own.length !== keys.length || own.some((key) => !keys.includes(key))) {
    fail(`${where} requires exactly ${keys.join(", ")}`);
  }
  for (const key of keys) {
    const descriptor = Object.getOwnPropertyDescriptor(value, key);
    if (!descriptor || !Object.hasOwn(descriptor, "value")) fail(`${where}.${key} must be a data property`);
  }
  return value;
}

function array(value, where) {
  if (!Array.isArray(value)) fail(`${where} must be an array`);
  const result = [];
  for (let i = 0; i < value.length; i++) {
    const descriptor = Object.getOwnPropertyDescriptor(value, String(i));
    if (!descriptor || !Object.hasOwn(descriptor, "value")) fail(`${where} must contain data elements`);
    result.push(descriptor.value);
  }
  if (Reflect.ownKeys(value).length !== value.length + 1) fail(`${where} has extra properties`);
  return result;
}

function string(value, where) {
  if (!nonempty(value)) fail(`${where} must be a nonempty string`);
  return value;
}

function name(value, names, moduleId) {
  string(value, "name");
  const normalized = physical(value);
  if (!identifier(normalized) || names.has(normalized)) {
    fail(`module "${moduleId}" has colliding JS name "${normalized}"`);
  }
  names.add(normalized);
  return value;
}

function ref(value) {
  record(value, ["moduleId", "declarationId"], "OwnerRef");
  return Object.freeze({
    moduleId: string(value.moduleId, "moduleId"),
    declarationId: string(value.declarationId, "declarationId"),
  });
}

function fieldType(value) {
  const kind = value && typeof value === "object" ? Object.getOwnPropertyDescriptor(value, "kind")?.value : null;
  if (kind === "builtin") {
    record(value, ["kind", "keyword"], "builtin");
    if (!BUILTINS.has(value.keyword)) fail(`unsupported builtin "${value.keyword}"`);
    return Object.freeze({ kind: "builtin", keyword: value.keyword });
  }
  if (kind === "adt") {
    record(value, ["kind", "ownerRef"], "adt");
    return Object.freeze({ kind: "adt", ownerRef: ref(value.ownerRef) });
  }
  fail("unknown field type");
}

/** Validate and snapshot an explicit graph for one compilation. */
export function validateTypeInterfaces(input, moduleId) {
  record(input, ["schema", "version", "runtimeAbi", "currentModuleId", "modules"], "envelope");
  if (input.schema !== "lykn.type-interfaces" || input.version !== 1 || input.runtimeAbi !== "lykn.adt.v1") {
    fail("expected lykn.type-interfaces v1 with runtimeAbi lykn.adt.v1");
  }
  const current = string(input.currentModuleId, "currentModuleId");
  if (moduleId !== undefined && moduleId !== current) fail("moduleId must agree with currentModuleId");
  const modules = new Map();
  const definitions = new Map();
  for (const source of array(input.modules, "modules")) {
    record(source, ["moduleId", "imports", "typeDefinitions", "exports"], "module");
    const id = string(source.moduleId, "moduleId");
    if (modules.has(id)) fail(`duplicate module "${id}"`);
    const declaredNames = new Set();
    array(source.typeDefinitions, "typeDefinitions").forEach((definition) => {
      record(definition, ["ownerRef", "name", "visibility", "cases"], "definition");
      const ownerRef = ref(definition.ownerRef);
      const key = ownerKey(ownerRef);
      if (ownerRef.moduleId !== id || definitions.has(key)) fail(`invalid or duplicate OwnerRef "${label(ownerRef)}"`);
      const declaredName = name(definition.name, declaredNames, id);
      if (!["public", "private"].includes(definition.visibility)) fail("invalid visibility");
      const caseNames = new Set();
      const cases = array(definition.cases, "cases").map((variant) => {
        record(variant, ["name", "fields"], "case");
        const caseName = name(variant.name, caseNames, id);
        const fieldNames = new Set();
        const fields = array(variant.fields, "fields").map((field) => {
          record(field, ["name", "type"], "field");
          const fieldName = name(field.name, fieldNames, id);
          if (physical(fieldName) === "tag") fail('field name "tag" is reserved');
          return Object.freeze({ name: fieldName, type: fieldType(field.type) });
        });
        return Object.freeze({ name: caseName, fields: Object.freeze(fields) });
      });
      if (!cases.length) fail(`owner "${label(ownerRef)}" has no cases`);
      const result = Object.freeze({
        ownerRef, name: declaredName, visibility: definition.visibility, cases: Object.freeze(cases),
      });
      definitions.set(key, result);
    });
    const imports = new Map();
    for (const item of array(source.imports, "imports")) {
      record(item, ["specifier", "targetModuleId"], "import");
      const specifier = string(item.specifier, "specifier");
      if (imports.has(specifier)) fail(`module "${id}" has duplicate import "${specifier}"`);
      imports.set(specifier, string(item.targetModuleId, "targetModuleId"));
    }
    const exports = new Map();
    const exportNames = new Set();
    const actualNames = new Set();
    for (const item of array(source.exports, "exports")) {
      record(item, ["name", "ownerRef", "namespaceExport", "ownerTokenExport", "caseExports"], "export");
      const exportName = name(item.name, exportNames, id);
      const ownerRef = ref(item.ownerRef);
      const caseExports = item.caseExports;
      if (!caseExports || typeof caseExports !== "object" || Array.isArray(caseExports) ||
          ![Object.prototype, null].includes(Object.getPrototypeOf(caseExports))) fail("caseExports must be an object");
      const copiedCases = Object.create(null);
      for (const key of Reflect.ownKeys(caseExports)) {
        const descriptor = Object.getOwnPropertyDescriptor(caseExports, key);
        if (typeof key !== "string" || !Object.hasOwn(descriptor, "value")) fail("invalid caseExports property");
        copiedCases[key] = descriptor.value;
      }
      for (const actual of [item.namespaceExport, item.ownerTokenExport, ...Object.values(copiedCases)]) {
        if (!identifier(actual) || actualNames.has(decodeIdentifierEscapes(actual))) {
          fail(`module "${id}" has invalid or colliding ESM name "${actual}"`);
        }
        actualNames.add(decodeIdentifierEscapes(actual));
      }
      exports.set(physical(exportName), Object.freeze({
        name: exportName, ownerRef, namespaceExport: item.namespaceExport,
        ownerTokenExport: item.ownerTokenExport, caseExports: Object.freeze(copiedCases),
      }));
    }
    modules.set(id, { imports, exports });
  }
  if (!modules.has(current)) fail(`currentModuleId "${current}" has no module record`);
  const definition = (owner) => definitions.get(ownerKey(owner)) ?? null;
  for (const module of modules.values()) {
    for (const target of module.imports.values()) {
      if (!modules.has(target)) fail(`module "${target}" has no module record`);
    }
  }
  for (const [id, module] of modules) {
    for (const item of definitions.values()) {
      if (item.ownerRef.moduleId !== id) continue;
      for (const variant of item.cases) for (const field of variant.fields) {
        if (field.type.kind === "adt" && !definition(field.type.ownerRef)) {
          fail(`OwnerRef "${label(field.type.ownerRef)}" is unresolved`);
        }
      }
    }
    for (const item of module.exports.values()) {
      const owner = definition(item.ownerRef);
      if (!owner) fail(`OwnerRef "${label(item.ownerRef)}" is unresolved`);
      if (owner.visibility !== "public") fail(`OwnerRef "${label(item.ownerRef)}" is private`);
      const expected = new Set(owner.cases.map((variant) => variant.name));
      const keys = Object.keys(item.caseExports);
      if (keys.length !== expected.size || keys.some((key) => !expected.has(key))) {
        fail(`module "${id}" has malformed caseExports for "${item.name}"`);
      }
      const target = item.ownerRef.moduleId;
      const pending = [id];
      const seen = new Set();
      let found = false;
      while (pending.length) {
        const next = pending.pop();
        if (seen.has(next)) continue;
        seen.add(next);
        if (next === target) { found = true; break; }
        for (const child of modules.get(next).imports.values()) {
          if ([...modules.get(child).exports.values()].some((e) => ownerKey(e.ownerRef) === ownerKey(item.ownerRef))) {
            pending.push(child);
          }
        }
      }
      if (!found) fail(`module "${id}" has no import route for reexport "${item.name}"`);
    }
  }
  const reached = new Set();
  const pending = [current];
  while (pending.length) {
    const id = pending.pop();
    if (reached.has(id)) continue;
    reached.add(id);
    pending.push(...modules.get(id).imports.values());
  }
  if (reached.size !== modules.size) fail("modules contains records unreachable from currentModuleId");
  return Object.freeze({
    currentModuleId: current,
    definition,
    currentDefinitions() {
      return [...definitions.values()].filter((item) => item.ownerRef.moduleId === current);
    },
    currentExports() {
      return [...modules.get(current).exports.values()];
    },
    checkRoutes(specifiers) {
      const imports = modules.get(current).imports;
      for (const specifier of specifiers) {
        if (!imports.has(specifier)) fail(`module "${current}" has no import "${specifier}"`);
      }
      for (const specifier of imports.keys()) {
        if (!specifiers.has(specifier)) fail(`module "${current}" has unused import "${specifier}"`);
      }
    },
    case(owner, caseName) {
      return definition(owner)?.cases.find((variant) => physical(variant.name) === physical(caseName)) ?? null;
    },
    findExport(specifier, importedName) {
      const target = modules.get(current).imports.get(specifier);
      return target === undefined ? null : modules.get(target).exports.get(physical(importedName)) ?? null;
    },
    resolveExport(specifier, importedName) {
      const target = modules.get(current).imports.get(specifier);
      if (target === undefined) fail(`module "${current}" has no import "${specifier}"`);
      const normalized = physical(importedName);
      const result = modules.get(target).exports.get(normalized);
      if (!result) fail(`export "${normalized}" not found in module "${target}"`);
      return result;
    },
  });
}
