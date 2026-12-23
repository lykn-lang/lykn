/** Private, synchronous producer builds. Receipts have meaning only to their issuer. */
import { read } from "./reader.js";
import { prepareProducerExpansion } from "./expander-core.js";
import { compile, compileExpr } from "./compiler.js";
import { decodeIdentifierEscapes } from "./identifier.js";
import { isBuiltinTypeName } from "./surface-type-context.js";
import { readTypeInterfaces } from "./versioned-type-interfaces.js";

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
  const profile = Object.hasOwn(o, "profile") ? o.profile : "lykn.adt.v1";
  if (profile !== "lykn.adt.v1" && profile !== "lykn.adt.v2") fail("unsupported profile");
  if (profile === "lykn.adt.v2" ? typeof o.owner !== "string" || !o.owner : Object.hasOwn(o, "owner")) {
    fail("v2 requires an owner and v1 forbids one");
  }
  return Object.freeze({ moduleId: o.moduleId, assertions, profile, ...(o.owner ? { owner: o.owner } : {}) });
}

// Admit only direct, monomorphic type declarations and explicit type exports.
// No imports, macro definitions or calls, executable expressions or kernel escapes.
function admit(forms, options) {
  const owners = new Set();
  const exported = new Set();
  const fields = [];
  for (const form of forms) {
    if (head(form, "type")) {
      const name = form.values[1];
      if (!atom(name) || owners.has(name.value) || isBuiltinTypeName(name.value) || form.values.length < 3) {
        fail("expected a unique direct monomorphic type");
      }
      owners.add(name.value);
      for (const variant of form.values.slice(2)) {
        if (atom(variant)) continue;
        if (variant?.type !== "list" || !atom(variant.values[0]) || variant.values.length < 1 ||
            variant.values.length % 2 !== 1) fail("expected a case with typed fields");
        for (let i = 1; i < variant.values.length; i += 2) {
          const type = variant.values[i];
          if (type?.type !== "keyword" || !atom(variant.values[i + 1])) fail("expected a typed field");
          fields.push(type.value);
        }
      }
    } else if (head(form, "exports")) {
      if (form.values.length < 2) fail("expected an explicit type export");
      for (const item of form.values.slice(1)) {
        if (!head(item, "type") || item.values.length !== 2 || !atom(item.values[1]) ||
            exported.has(item.values[1].value)) fail("expected unique explicit type exports");
        exported.add(item.values[1].value);
      }
    } else fail("only direct type declarations and explicit type exports are supported");
  }
  if (!owners.size || !exported.size) fail("a producer needs a type and an explicit type export");
  for (const name of exported) if (!owners.has(name)) fail("unknown exported type " + name);
  for (const name of fields) if (!builtins.has(name) && !owners.has(name)) fail("unknown field type " + name);
  if (options.profile === "lykn.adt.v2" && !owners.has(options.owner)) fail("unknown selected owner");
  if (options.profile === "lykn.adt.v2" && !exported.has(options.owner)) fail("selected owner must be explicitly exported");
}

function freezeData(value) {
  if (value && typeof value === "object") {
    for (const child of Object.values(value)) freezeData(child);
    Object.freeze(value);
  }
  return value;
}

function interfaceFor(moduleId, owners) {
  const ref = (name) => ({ moduleId, declarationId: name });
  const names = new Set(owners.map((owner) => owner.name));
  const typeDefinitions = owners.map((owner) => {
    const version = owner.frozen ? 2 : 1;
    const cases = owner.cases.map((variant) => ({
      name: variant.name, fields: variant.fields.map(({ name, keyword, owner: target }) => {
        if (builtins.has(keyword)) return { name, type: { kind: "builtin", keyword } };
        if (!target || !names.has(target)) fail("unresolved field owner " + keyword);
        return { name, type: { kind: "owner", ownerRef: ref(target), arguments: [] } };
      }),
    }));
    return { ownerRef: ref(owner.name), name: owner.name, visibility: owner.abi ? "public" : "private",
      runtimeAbi: "lykn.adt.v" + version, parameters: [],
      producerProfile: { id: "lykn.adt.producer", version,
        capabilities: [version === 1 ? "mutable-payload" : "outer-case-frozen"] }, cases };
  });
  const exports = owners.filter((owner) => owner.abi).map((owner) =>
    ({ name: owner.name, ownerRef: ref(owner.name), ...owner.abi }));
  return { schema: "lykn.type-interfaces", version: 2, currentModuleId: moduleId,
    modules: [{ moduleId, imports: [], typeDefinitions, callables: [], exports }] };
}

function checkEmittedExports(typeInterfaces, forms) {
  const expected = typeInterfaces.modules[0].exports.flatMap((item) =>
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
function sameData(expected, actual) {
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

/** Each instance issues and recognizes its own receipts. No persistent authority is exported. */
export function createProducerCompiler() {
  const receipts = new WeakMap();
  return Object.freeze({
    build(source, input) {
      if (typeof source !== "string") fail("source must be text");
      const options = optionsFor(input);
      const forms = read(source);
      admit(forms, options);
      const selection = options.profile === "lykn.adt.v2"
        ? { adtProducerProfile: "frozen-outer-v2", adtProducerOwner: options.owner } : {};
      const owners = [];
      const unit = prepareProducerExpansion(forms, { strict: true, ...selection }, (owner) => owners.push(owner));
      const javascript = compile(unit.result);
      const typeInterfaces = interfaceFor(options.moduleId, owners);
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
  });
}
