/** Restricted, source-backed helper definitions for the opt-in module compiler. */
import { prepareImportedExpansion } from "./expander-core.js";
import { compile, compileExpr } from "./compiler.js";
import { surfaceGraph, importedOwners } from "./checked-imports.js";
import { decodeIdentifierEscapes, toJsIdentifier } from "./identifier.js";

const fail = (message) => { throw new TypeError("verified helper: " + message); };
const atom = (value) => ({ type: "atom", value });
const list = (...values) => ({ type: "list", values });
const head = (node, name) => node?.type === "list" && node.values[0]?.type === "atom" &&
  node.values[0].value === name;
const physical = (name) => decodeIdentifierEscapes(toJsIdentifier(name));
const builtins = new Set(["number", "string", "boolean"]);

/** Check the admitted source grammar before using the existing rigid checker. */
export function buildHelper(unit, parsed, dependencies) {
  if (unit.options.profile !== "lykn.adt.v1") fail("unsupported helper profile");
  const wire = { schema: "lykn.type-interfaces", version: 2, currentModuleId: unit.moduleId,
    modules: [{ moduleId: unit.moduleId, imports: unit.imports, typeDefinitions: [],
      callables: [], exports: [] }, ...dependencies] };
  const graph = surfaceGraph(wire).graph;
  const bindings = [...parsed.bindings.values()];
  for (const binding of bindings) {
    if (!graph.resolveExport(binding.specifier, binding.from)?.ownerRef) {
      fail("only imported owners may be used");
    }
  }
  const owners = new Map(bindings.map((b) =>
    [b.local, graph.resolveExport(b.specifier, b.from).ownerRef]));
  const callables = [];
  for (const [name, form] of parsed.functions) {
    const h = form.values[1];
    const parameters = h?.type === "list" ? h.values.slice(1) : [];
    if (h?.type === "list" && !parameters.length) fail("empty generic binder list");
    const slots = new Map();
    for (const p of parameters) {
      if (p?.type !== "atom" || p.value === "_" || slots.has(p.value) || builtins.has(p.value)) fail("invalid binder");
      slots.set(p.value, slots.size);
    }
    const clauses = new Map();
    if (form.values.length !== 8) fail("complete fixed signature required");
    for (let i = 2; i < 8; i += 2) {
      const key = form.values[i];
      if (key?.type !== "keyword" || key.value !== ["args", "returns", "body"][(i - 2) / 2] ||
          clauses.has(key.value)) fail("invalid function clauses");
      clauses.set(key.value, form.values[i + 1]);
    }
    const type = (t, result = false) => {
      if (t?.type === "keyword") {
        if (slots.has(t.value)) return { kind: "param", binderId: slots.get(t.value) };
        if (builtins.has(t.value)) return { kind: "builtin", keyword: t.value };
      }
      if (result && t?.type === "list" && t.values[0]?.type === "keyword" &&
          owners.has(t.values[0].value)) {
        return { kind: "owner", ownerRef: owners.get(t.values[0].value),
          arguments: t.values.slice(1).map((a) => type(a)) };
      }
      fail("unsupported signature type");
    };
    const args = clauses.get("args");
    if (args?.type !== "list" || args.values.length % 2) fail("fixed positional arguments required");
    const values = new Map();
    const inputs = [];
    for (let i = 0; i < args.values.length; i += 2) {
      const t = type(args.values[i]);
      const n = args.values[i + 1];
      if (n?.type !== "atom" || ["_", "true", "false", "null"].includes(n.value) ||
          [...values.keys()].some((name) => physical(name) === physical(n.value)) ||
          [...owners.keys()].some((owner) => physical(owner) === physical(n.value)) ||
          [...parsed.functions.keys()].some((name) => physical(name) === physical(n.value))) fail("invalid parameter");
      values.set(n.value, t);
      inputs.push(t);
    }
    const result = type(clauses.get("returns"), true);
    if (result.kind !== "owner" || !result.arguments.length) fail("applied imported return required");
    const ownerKey = JSON.stringify(result.ownerRef);
    const leaf = (n) => {
      if (n?.type === "atom" && (values.has(n.value) || ["true", "false"].includes(n.value))) return;
      if (n?.type === "string" || n?.type === "number" && Number.isFinite(n.value)) return;
      fail("only parameter references and exact literals are supported");
    };
    const body = (n) => {
      if (head(n, "if")) {
        if (n.values.length !== 4) fail("total conditional required");
        const condition = n.values[1];
        if (!(condition?.type === "atom" && (["true", "false"].includes(condition.value) ||
            values.get(condition.value)?.keyword === "boolean"))) fail("boolean condition required");
        body(n.values[2]); body(n.values[3]); return;
      }
      const target = n?.type === "list" ? n.values[0] : n;
      if (target?.type !== "atom") fail("qualified constructor required");
      const parts = target.value.split(":");
      if (parts.length !== 2 || !owners.has(parts[0]) ||
          JSON.stringify(owners.get(parts[0])) !== ownerKey) fail("return must construct the imported owner");
      const variant = graph.owner(result.ownerRef).cases.find((c) => physical(c.name) === physical(parts[1]));
      if (!variant || (n.type === "list" ? n.values.length - 1 !== variant.fields.length || !variant.fields.length
        : variant.fields.length !== 0)) fail("invalid constructor application");
      for (const arg of n.type === "list" ? n.values.slice(1) : []) leaf(arg);
    };
    body(clauses.get("body"));
    callables.push({ callableRef: { moduleId: unit.moduleId, declarationId: name }, name,
      parameters: [...slots].map(([name, binderId]) => ({ name, binderId })),
      signature: { kind: "function", parameters: inputs, result } });
  }
  // The original source expressions undergo the ordinary rigid constructor
  // checker. Exports are emitted separately after the checked functions.
  const forms = parsed.forms.filter((f) => !head(f, "exports")).map((f) => {
    if (!head(f, "func") || f.values[1]?.type !== "atom") return f;
    const values = [...f.values];
    values[1] = list(values[1]);
    return { ...f, values };
  });
  const imported = importedOwners(graph, wire, bindings, forms);
  imported.localHelpers = true;
  const expanded = prepareImportedExpansion(forms, surfaceGraph(wire), imported);
  const exports = parsed.exports.map((name) => {
    const callable = callables.find((c) => c.name === name);
    if (!callable) fail("only local helpers may be exported here");
    return { name, callableRef: callable.callableRef, valueExport: physical(name) };
  });
  const exportForm = list(atom("export"), list(atom("names"), ...exports.map((e) => atom(e.name))));
  const exportJs = exports.length ? compile([exportForm]) : "";
  if (exports.length && compileExpr(exportForm).specifiers.some((s, i) =>
    decodeIdentifierEscapes(s.exported.name) !== exports[i].valueExport)) fail("export binding mismatch");
  return { javascript: compile(expanded.result) + (exportJs ? "\n" + exportJs : ""),
    record: { moduleId: unit.moduleId, imports: unit.imports, typeDefinitions: [], callables, exports } };
}
