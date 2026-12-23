/** Internal, non-evaluating readers for the two type-interface wire versions. */
import { decodeIdentifierEscapes, toJsIdentifier } from "./identifier.js";
import { validateTypeInterfaces } from "./type-interfaces.js";
import { parseInterfaceJson } from "./interface-json.js";

const builtins = new Set(["any", "number", "string", "boolean", "function", "object",
  "array", "symbol", "bigint", "promise", "void"]);
const fail = (message) => { throw new TypeError("typeInterfaces: " + message); };
const freeze = Object.freeze;
const physical = (name) => decodeIdentifierEscapes(toJsIdentifier(name));
const key = (ref) => JSON.stringify([ref.moduleId, ref.declarationId]);
const scopeKey = (ref) => JSON.stringify([ref.kind, ref.moduleId, ref.declarationId]);
const binderKey = (ref) => JSON.stringify([ref.kind, ref.moduleId, ref.declarationId, ref.binderId]);
const nonempty = (x) => typeof x === "string" && x.trim().length > 0;
const integer = (x) => Number.isSafeInteger(x) && x >= 0 && !Object.is(x, -0);
const identifier = (x) => typeof x === "string" &&
  /^[$_\p{ID_Start}][$\u200c\u200d\p{ID_Continue}]*$/u.test(decodeIdentifierEscapes(x));

function record(x, keys, where) {
  if (!x || typeof x !== "object" || Array.isArray(x) ||
      ![null, Object.prototype].includes(Object.getPrototypeOf(x))) fail(where + " must be a data record");
  const own = Reflect.ownKeys(x);
  if (own.length !== keys.length || own.some((k) => !keys.includes(k))) fail(where + " has incorrect fields");
  for (const k of keys) {
    if (!Object.hasOwn(Object.getOwnPropertyDescriptor(x, k) ?? {}, "value")) fail(where + "." + k + " must be data");
  }
  return x;
}

function list(x, where) {
  if (!Array.isArray(x)) fail(where + " must be an array");
  const out = [];
  for (let i = 0; i < x.length; i++) {
    const d = Object.getOwnPropertyDescriptor(x, String(i));
    if (!d || !Object.hasOwn(d, "value")) fail(where + " must be a dense data array");
    out.push(d.value);
  }
  if (Reflect.ownKeys(x).length !== x.length + 1) fail(where + " has extra properties");
  return out;
}

function string(x, where) {
  if (!nonempty(x)) fail(where + " must be a nonempty string");
  return x;
}

function ref(x, where) {
  record(x, ["moduleId", "declarationId"], where);
  return freeze({ moduleId: string(x.moduleId, "moduleId"), declarationId: string(x.declarationId, "declarationId") });
}

function sourceName(x, names, where) {
  string(x, where);
  const p = physical(x);
  if (!identifier(p) || names.has(p)) fail(where + " has colliding or invalid JS name " + p);
  names.add(p);
  return x;
}

function physicalName(x, names, where) {
  if (!identifier(x)) fail(where + " has invalid ESM name");
  const p = decodeIdentifierEscapes(x);
  if (names.has(p)) fail(where + " has colliding ESM name " + p);
  names.add(p);
  return x;
}

function binders(value, scope, declarationName) {
  const ids = new Set();
  const names = new Set();
  return freeze(list(value, "parameters").map((p) => {
    record(p, ["binderId", "name"], "binder");
    if (!integer(p.binderId) || ids.has(p.binderId)) fail("duplicate or invalid binderId");
    const n = string(p.name, "binder name");
    if (/[\s:.\[\]\/(){}"';,`]/.test(n) || !identifier(physical(n)) ||
        n === "_" || builtins.has(n) || n === declarationName || names.has(n)) {
      fail("duplicate or invalid binder name " + n);
    }
    ids.add(p.binderId);
    names.add(n);
    return freeze({ binderId: p.binderId, name: n,
      identity: freeze({ ...scope, binderId: p.binderId }) });
  }));
}

function profile(x, abi) {
  record(x, ["id", "version", "capabilities"], "producerProfile");
  const expected = abi === "lykn.adt.v1" ? [1, "mutable-payload"] :
    abi === "lykn.adt.v2" ? [2, "outer-case-frozen"] : null;
  const caps = list(x.capabilities, "capabilities");
  if (!expected || x.id !== "lykn.adt.producer" || x.version !== expected[0] ||
      caps.length !== 1 || caps[0] !== expected[1]) fail("unsupported or mismatched producer profile");
  return freeze({ id: x.id, version: x.version, capabilities: freeze(caps) });
}

function checkAbiName(name, abi, role) {
  const p = decodeIdentifierEscapes(name);
  const match = /^__lykn_adt_v(\d+)_(owner|case)_/.exec(p);
  if (match && (abi !== "lykn.adt.v" + match[1] || match[2] !== role)) {
    fail("ESM " + role + " name conflicts with defining owner ABI");
  }
}

/** Read JSON while retaining duplicate-key and numeric-lexeme checks. */
export function readTypeInterfacesText(text, moduleId) {
  return readTypeInterfaces(parseInterfaceJson(text), moduleId);
}

function liftType(type) {
  return type.kind === "builtin" ? { ...type } :
    { kind: "owner", ownerRef: type.ownerRef, arguments: [] };
}

function liftV1(input) {
  return {
    schema: "lykn.type-interfaces", version: 2, currentModuleId: input.currentModuleId,
    modules: list(input.modules, "modules").map((m) => ({
      moduleId: m.moduleId, imports: list(m.imports, "imports"),
      typeDefinitions: list(m.typeDefinitions, "typeDefinitions").map((d) => ({
        ...d, parameters: [], runtimeAbi: "lykn.adt.v1",
        producerProfile: { id: "lykn.adt.producer", version: 1, capabilities: ["mutable-payload"] },
        cases: list(d.cases, "cases").map((c) => ({ name: c.name,
          fields: list(c.fields, "fields").map((f) => ({ name: f.name, type: liftType(f.type) })) })),
      })),
      callables: [], exports: list(m.exports, "exports"),
    })),
  };
}

/** Read either exact wire version. A failed v2 decode is never retried as v1. */
export function readTypeInterfaces(input, moduleId) {
  if (!input || typeof input !== "object") fail("envelope must be a data record");
  const version = Object.getOwnPropertyDescriptor(input, "version")?.value;
  if (!integer(version)) fail("invalid wire version");
  if (version === 1) {
    validateTypeInterfaces(input, moduleId);
    return readV2(liftV1(input), moduleId, 1);
  }
  if (version === 2) return readV2(input, moduleId, 2);
  fail("unsupported wire version " + version);
}

function readV2(input, moduleId, wireVersion) {
  record(input, ["schema", "version", "currentModuleId", "modules"], "envelope");
  if (input.schema !== "lykn.type-interfaces" || input.version !== 2) fail("expected lykn.type-interfaces v2");
  const current = string(input.currentModuleId, "currentModuleId");
  if (moduleId !== undefined && current !== moduleId) fail("moduleId must agree with currentModuleId");
  const modules = new Map();
  const owners = new Map();
  const callables = new Map();
  const scopes = new Map();
  const rawOwners = [];
  const rawCallables = [];
  const nodes = new WeakSet();
  const activeTypes = new WeakSet();
  function node(value) { nodes.add(value); return freeze(value); }

  for (const m of list(input.modules, "modules")) {
    record(m, ["moduleId", "imports", "typeDefinitions", "callables", "exports"], "module");
    const id = string(m.moduleId, "moduleId");
    if (modules.has(id)) fail("duplicate module " + id);
    const imports = new Map();
    for (const i of list(m.imports, "imports")) {
      record(i, ["specifier", "targetModuleId"], "import");
      const s = string(i.specifier, "specifier");
      if (imports.has(s)) fail("duplicate import " + s);
      imports.set(s, string(i.targetModuleId, "targetModuleId"));
    }
    const names = new Set();
    modules.set(id, { imports, exports: new Map(), rawExports: list(m.exports, "exports") });
    for (const d of list(m.typeDefinitions, "typeDefinitions")) {
      record(d, ["ownerRef", "name", "visibility", "runtimeAbi", "parameters", "producerProfile", "cases"], "owner");
      const r = ref(d.ownerRef, "OwnerRef");
      if (r.moduleId !== id || owners.has(key(r))) fail("invalid or duplicate OwnerRef");
      const name = sourceName(d.name, names, "owner");
      if (!["public", "private"].includes(d.visibility)) fail("invalid owner visibility");
      const scope = freeze({ kind: "owner", ...r });
      const parameters = binders(d.parameters, scope, name);
      const owner = { ownerRef: r, name, visibility: d.visibility, runtimeAbi: d.runtimeAbi,
        producerProfile: profile(d.producerProfile, d.runtimeAbi), parameters, cases: null };
      owners.set(key(r), owner);
      scopes.set(scopeKey(scope), { scope, parameters });
      rawOwners.push([owner, d.cases]);
    }
    for (const c of list(m.callables, "callables")) {
      record(c, ["callableRef", "name", "parameters", "signature"], "callable");
      const r = ref(c.callableRef, "CallableRef");
      if (r.moduleId !== id || callables.has(key(r))) fail("invalid or duplicate CallableRef");
      const name = sourceName(c.name, names, "callable");
      const scope = freeze({ kind: "callable", ...r });
      const parameters = binders(c.parameters, scope, name);
      const callable = { callableRef: r, name, parameters, signature: null };
      callables.set(key(r), callable);
      scopes.set(scopeKey(scope), { scope, parameters });
      rawCallables.push([callable, c.signature]);
    }
  }
  if (!modules.has(current)) fail("currentModuleId has no module record");
  for (const m of modules.values()) for (const target of m.imports.values()) {
    if (!modules.has(target)) fail("unresolved import target " + target);
  }

  function resolveType(t, scope, result = false) {
    if (!t || typeof t !== "object") fail("type must be a data record");
    if (activeTypes.has(t)) fail("cyclic type record");
    activeTypes.add(t);
    try {
      const kind = Object.getOwnPropertyDescriptor(t, "kind")?.value;
      if (kind === "builtin") {
        record(t, ["kind", "keyword"], "builtin");
        if (!builtins.has(t.keyword) || (t.keyword === "void" && !result)) fail("invalid builtin or non-return void");
        return node({ kind, keyword: t.keyword });
      }
      if (kind === "param") {
        record(t, ["kind", "binderId"], "param");
        const binder = scope?.parameters.find((p) => p.binderId === t.binderId);
        if (!integer(t.binderId) || !binder) fail("unbound or invalid binderId");
        return node({ kind, binder: binder.identity });
      }
      if (kind === "owner") {
        record(t, ["kind", "ownerRef", "arguments"], "owner application");
        const r = ref(t.ownerRef, "OwnerRef");
        const owner = owners.get(key(r));
        if (!owner) fail("unresolved OwnerRef " + key(r));
        const from = scope?.scope.moduleId ?? current;
        if (wireVersion !== 1 && from !== r.moduleId) {
          if (owner.visibility !== "public") fail("private OwnerRef " + key(r));
          const m = modules.get(from);
          if (![...m.imports.values()].some((target) =>
            modules.get(target).rawExports.some((e) => {
              const er = Object.getOwnPropertyDescriptor(e ?? {}, "ownerRef")?.value;
              return er && typeof er === "object" &&
                Object.getOwnPropertyDescriptor(er, "moduleId")?.value === r.moduleId &&
                Object.getOwnPropertyDescriptor(er, "declarationId")?.value === r.declarationId;
            }))) fail("no import route for OwnerRef " + key(r));
        }
        const args = list(t.arguments, "owner arguments").map((a) => resolveType(a, scope));
        if (args.length !== owner.parameters.length) fail("owner application arity mismatch " + key(r));
        if (scope?.scope.kind === "owner" && key(scope.scope) === key(r) &&
            args.some((a, i) => a.kind !== "param" || binderKey(a.binder) !== binderKey(scope.parameters[i].identity))) {
          fail("nonregular recursive owner application " + key(r));
        }
        return node({ kind, ownerRef: r, arguments: freeze(args) });
      }
      if (kind === "function") {
        record(t, ["kind", "parameters", "result"], "function");
        const params = list(t.parameters, "function parameters").map((p) => resolveType(p, scope));
        return node({ kind, parameters: freeze(params), result: resolveType(t.result, scope, true) });
      }
      fail("unknown type node");
    } finally { activeTypes.delete(t); }
  }

  for (const [owner, cases] of rawOwners) {
    const scope = scopes.get(scopeKey({ kind: "owner", ...owner.ownerRef }));
    const names = new Set();
    owner.cases = freeze(list(cases, "cases").map((c) => {
      record(c, ["name", "fields"], "case");
      const name = sourceName(c.name, names, "case");
      const fields = new Set();
      return freeze({ name, fields: freeze(list(c.fields, "fields").map((f) => {
        record(f, ["name", "type"], "field");
        const n = sourceName(f.name, fields, "field");
        if (physical(n) === "tag") fail("field name tag is reserved");
        return freeze({ name: n, type: resolveType(f.type, scope) });
      })) });
    }));
    if (!owner.cases.length) fail("owner has no cases");
  }
  for (const [callable, signature] of rawCallables) {
    const scope = scopes.get(scopeKey({ kind: "callable", ...callable.callableRef }));
    callable.signature = resolveType(signature, scope);
    if (callable.signature.kind !== "function") fail("callable signature must be a function");
  }

  // A cycle between different owners is outside the regular self-recursion rule.
  function references(t, into) {
    if (t.kind === "owner") { into.add(key(t.ownerRef)); t.arguments.forEach((a) => references(a, into)); }
    if (t.kind === "function") { t.parameters.forEach((a) => references(a, into)); references(t.result, into); }
  }
  const done = new Set();
  const visiting = new Set();
  function visit(id) {
    if (visiting.has(id)) fail("mutually recursive owners are unsupported");
    if (done.has(id)) return;
    visiting.add(id);
    const refs = new Set();
    for (const c of owners.get(id).cases) for (const f of c.fields) references(f.type, refs);
    refs.delete(id);
    for (const target of refs) visit(target);
    visiting.delete(id);
    done.add(id);
  }
  if (wireVersion !== 1) for (const id of owners.keys()) visit(id);

  for (const m of modules.values()) {
    const names = new Set();
    const actual = new Set();
    for (const e of m.rawExports) {
      const callable = e && typeof e === "object" && Object.hasOwn(e, "callableRef");
      record(e, callable ? ["name", "callableRef", "valueExport"] :
        ["name", "ownerRef", "namespaceExport", "ownerTokenExport", "caseExports"], "export");
      const name = sourceName(e.name, names, "export");
      if (callable) {
        const r = ref(e.callableRef, "CallableRef");
        if (!callables.has(key(r))) fail("unresolved CallableRef");
        const valueExport = physicalName(e.valueExport, actual, "callable export");
        m.exports.set(physical(name), freeze({ name, callableRef: r, valueExport }));
      } else {
        const r = ref(e.ownerRef, "OwnerRef");
        const owner = owners.get(key(r));
        if (!owner || owner.visibility !== "public") fail("unresolved or private exported OwnerRef");
        const namespaceExport = physicalName(e.namespaceExport, actual, "namespace export");
        const ownerTokenExport = physicalName(e.ownerTokenExport, actual, "owner token export");
        if (wireVersion !== 1) checkAbiName(ownerTokenExport, owner.runtimeAbi, "owner");
        if (!e.caseExports || typeof e.caseExports !== "object" || Array.isArray(e.caseExports)) fail("invalid caseExports");
        record(e.caseExports, owner.cases.map((c) => c.name), "caseExports");
        const cases = Object.create(null);
        for (const c of owner.cases) {
          cases[c.name] = physicalName(e.caseExports[c.name], actual, "case export");
          if (wireVersion !== 1) checkAbiName(cases[c.name], owner.runtimeAbi, "case");
        }
        m.exports.set(physical(name), freeze({ name, ownerRef: r, namespaceExport,
          ownerTokenExport, caseExports: freeze(cases) }));
      }
    }
  }

  function origin(e) { return e.ownerRef ? "owner:" + key(e.ownerRef) : "callable:" + key(e.callableRef); }
  function originModule(e) { return (e.ownerRef ?? e.callableRef).moduleId; }
  function grounded(id, e, seen) {
    if (id === originModule(e)) return true;
    if (seen.has(id)) return false;
    const next = new Set(seen); next.add(id);
    for (const child of modules.get(id).imports.values()) {
      for (const candidate of modules.get(child).exports.values()) {
        if (origin(candidate) === origin(e) && grounded(child, candidate, next)) return true;
      }
    }
    return false;
  }
  for (const [id, m] of modules) for (const e of m.exports.values()) {
    if (wireVersion !== 1 && !grounded(id, e, new Set())) fail("ungrounded reexport in " + id + " for " + e.name);
  }
  const reached = new Set();
  function reach(id) {
    if (reached.has(id)) return;
    reached.add(id);
    for (const target of modules.get(id).imports.values()) reach(target);
  }
  reach(current);
  if (reached.size !== modules.size) fail("unreachable module records");

  for (const owner of owners.values()) freeze(owner);
  for (const callable of callables.values()) freeze(callable);
  function substitute(t, substitutions) {
    if (t.kind === "param") return substitutions.get(binderKey(t.binder)) ?? t;
    if (t.kind === "owner") return node({ ...t, arguments: freeze(t.arguments.map((a) => substitute(a, substitutions))) });
    if (t.kind === "function") return node({ ...t,
      parameters: freeze(t.parameters.map((a) => substitute(a, substitutions))),
      result: substitute(t.result, substitutions) });
    return t;
  }
  function substitutions(decl, args) {
    const values = list(args, "instantiation arguments");
    if (values.length !== decl.parameters.length) fail("instantiation arity mismatch");
    const map = new Map();
    for (const [i, arg] of values.entries()) {
      if (!nodes.has(arg) || (arg.kind === "builtin" && arg.keyword === "void")) fail("invalid instantiation argument");
      map.set(binderKey(decl.parameters[i].identity), arg);
    }
    return map;
  }
  return freeze({
    wireVersion, currentModuleId: current,
    owner(r) { return owners.get(key(ref(r, "OwnerRef"))) ?? null; },
    callable(r) { return callables.get(key(ref(r, "CallableRef"))) ?? null; },
    resolveExport(specifier, name) {
      const id = modules.get(current).imports.get(specifier);
      if (id === undefined) fail("unknown import specifier " + specifier);
      return modules.get(id).exports.get(physical(name)) ?? null;
    },
    moduleExport(id, name) {
      const m = modules.get(id);
      if (!m) fail("unknown module " + id);
      return m.exports.get(physical(name)) ?? null;
    },
    resolveType(t, scopeRef) {
      let scope = null;
      if (scopeRef !== undefined) {
        record(scopeRef, ["kind", "moduleId", "declarationId"], "scope");
        scope = scopes.get(scopeKey(scopeRef));
        if (!scope) fail("unknown declaration scope");
      }
      return resolveType(t, scope);
    },
    instantiateOwner(r, args) {
      const owner = owners.get(key(ref(r, "OwnerRef")));
      if (!owner) fail("unknown OwnerRef");
      const subs = substitutions(owner, args);
      return freeze({ ownerRef: owner.ownerRef, arguments: freeze([...args]),
        runtimeAbi: owner.runtimeAbi, producerProfile: owner.producerProfile,
        cases: freeze(owner.cases.map((c) => freeze({ name: c.name,
          fields: freeze(c.fields.map((f) => freeze({ name: f.name, type: substitute(f.type, subs) }))) }))) });
    },
    instantiateCallable(r, args) {
      const callable = callables.get(key(ref(r, "CallableRef")));
      if (!callable) fail("unknown CallableRef");
      const subs = substitutions(callable, args);
      return freeze({ callableRef: callable.callableRef, arguments: freeze([...args]),
        signature: substitute(callable.signature, subs) });
    },
  });
}
