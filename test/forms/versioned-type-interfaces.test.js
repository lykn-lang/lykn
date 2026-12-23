import { readTypeInterfaces, readTypeInterfacesText } from "../../packages/lang/versioned-type-interfaces.js";
import { validateTypeInterfaces } from "../../packages/lang/type-interfaces.js";

const ref = (moduleId, declarationId) => ({ moduleId, declarationId });
const param = (binderId) => ({ kind: "param", binderId });
const builtin = (keyword) => ({ kind: "builtin", keyword });
const owner = (moduleId, id, ...args) => ({ kind: "owner", ownerRef: ref(moduleId, id), arguments: args });
const fn = (parameters, result) => ({ kind: "function", parameters, result });
const binders = (...names) => names.map((name, binderId) => ({ name, binderId }));
const profile = (version) => ({
  id: "lykn.adt.producer", version, capabilities: [version === 1 ? "mutable-payload" : "outer-case-frozen"],
});
const definition = (moduleId, name, parameters, cases, version = 2, visibility = "public") => ({
  ownerRef: ref(moduleId, name), name, visibility, parameters, runtimeAbi: "lykn.adt.v" + version,
  producerProfile: profile(version), cases,
});
const exported = (moduleId, id, name, cases, version) => ({
  name, ownerRef: ref(moduleId, id), namespaceExport: name,
  ownerTokenExport: "__lykn_adt_v" + version + "_owner_" + name,
  caseExports: Object.fromEntries(cases.map((c) => [c, "__lykn_adt_v" + version + "_case_" + name + "_" + c])),
});
const moduleRecord = (moduleId, imports = [], typeDefinitions = [], callables = [], exports = []) => ({
  moduleId, imports, typeDefinitions, callables, exports,
});
const imp = (specifier, targetModuleId) => ({ specifier, targetModuleId });

function fixture() {
  const pair = definition("a", "Pair", binders("T", "E"), [{ name: "Both", fields: [
    { name: "left", type: param(0) }, { name: "right", type: param(1) },
    { name: "link", type: owner("a", "Link", param(0)) },
  ] }]);
  const link = definition("a", "Link", binders("T"), [{ name: "Node", fields: [
    { name: "value", type: param(0) }, { name: "next", type: owner("a", "Link", param(0)) },
  ] }], 1, "private");
  const map = { callableRef: ref("a", "map-pair"), name: "map-pair", parameters: binders("T", "E", "U"),
    signature: fn([owner("a", "Pair", param(0), param(1)), fn([param(0)], param(2))],
      owner("a", "Pair", param(2), param(1))) };
  const legacy = definition("a", "Legacy", [], [{ name: "Old", fields: [] }], 1);
  const other = definition("b", "Pair", binders("T", "E"), [{ name: "Both", fields: [
    { name: "left", type: param(0) }, { name: "right", type: param(1) },
  ] }]);
  return { schema: "lykn.type-interfaces", version: 2, currentModuleId: "app", modules: [
    moduleRecord("a", [], [pair, link, legacy], [map], [
      exported("a", "Pair", "Pair", ["Both"], 2),
      exported("a", "Legacy", "Legacy", ["Old"], 1),
      { name: "map-pair", callableRef: ref("a", "map-pair"), valueExport: "mapPair" },
    ]),
    moduleRecord("barrel", [imp("./a.js", "a")], [], [], [
      exported("a", "Pair", "Bill", ["Both"], 2),
      exported("a", "Legacy", "OldBill", ["Old"], 1),
      { name: "map-bill", callableRef: ref("a", "map-pair"), valueExport: "mapBill" },
    ]),
    moduleRecord("b", [], [other], [], [exported("b", "Pair", "Pair", ["Both"], 2)]),
    moduleRecord("app", [imp("./barrel.js", "barrel"), imp("./b.js", "b")]),
  ] };
}
function equal(a, b) { if (JSON.stringify(a) !== JSON.stringify(b)) throw new Error(JSON.stringify(a) + " != " + JSON.stringify(b)); }
function rejects(f, fragment = "typeInterfaces:") {
  try { f(); } catch (e) { if (String(e).includes(fragment)) return; throw e; }
  throw new Error("expected rejection: " + fragment);
}

Deno.test("versioned graph preserves mixed profiles, aliases, scopes and simultaneous substitution", () => {
  const graph = readTypeInterfaces(fixture(), "app");
  equal(graph.wireVersion, 2);
  equal(graph.resolveExport("./barrel.js", "Bill").ownerRef, ref("a", "Pair"));
  equal(graph.resolveExport("./barrel.js", "OldBill").ownerRef, ref("a", "Legacy"));
  equal(graph.owner(ref("a", "Legacy")).runtimeAbi, "lykn.adt.v1");
  equal(graph.owner(ref("a", "Pair")).runtimeAbi, "lykn.adt.v2");
  equal(graph.resolveExport("./barrel.js", "map-bill").callableRef, ref("a", "map-pair"));
  equal(graph.moduleExport("a", "Pair").ownerRef, ref("a", "Pair"));
  rejects(() => graph.resolveExport("barrel", "Bill"), "unknown import specifier");
  const a = graph.owner(ref("a", "Pair")).cases[0].fields[0].type;
  const b = graph.owner(ref("b", "Pair")).cases[0].fields[0].type;
  const c = graph.callable(ref("a", "map-pair")).signature.parameters[1].parameters[0];
  equal(a.binder.binderId, b.binder.binderId);
  if (JSON.stringify(a.binder) === JSON.stringify(b.binder) ||
      JSON.stringify(a.binder) === JSON.stringify(c.binder)) throw new Error("scope capture");
  const swapped = graph.instantiateOwner(ref("a", "Pair"), [
    graph.resolveType(param(1), { kind: "owner", ...ref("a", "Pair") }),
    graph.resolveType(param(0), { kind: "owner", ...ref("a", "Pair") }),
  ]);
  equal(swapped.cases[0].fields[0].type.binder.binderId, 1);
  equal(swapped.cases[0].fields[1].type.binder.binderId, 0);
  equal(swapped.cases[0].fields[2].type.arguments[0].binder.binderId, 1);
  const concrete = graph.instantiateCallable(ref("a", "map-pair"),
    ["string", "number", "boolean"].map((k) => graph.resolveType(builtin(k))));
  equal(concrete.signature.parameters[1].parameters[0], builtin("string"));
  equal(concrete.signature.result.arguments, [builtin("boolean"), builtin("number")]);
  equal(graph.instantiateOwner(ref("a", "Link"), [graph.resolveType(builtin("string"))])
    .cases[0].fields[1].type.arguments, [builtin("string")]);
  rejects(() => graph.instantiateOwner(ref("a", "Pair"), []), "arity");
  rejects(() => graph.instantiateOwner(ref("a", "Pair"), [builtin("string"), builtin("number")]), "argument");
});

Deno.test("versioned graph rejects malformed scopes, profiles, references and exports", () => {
  for (const change of [
    (g) => { g.version = 3; },
    (g) => { g.runtimeAbi = "lykn.adt.v1"; },
    (g) => { g.modules[0].typeDefinitions[0].producerProfile.capabilities.push("outer-case-frozen"); },
    (g) => { g.modules[0].typeDefinitions[0].runtimeAbi = "lykn.adt.v1"; },
    (g) => { g.modules[0].exports[0].ownerTokenExport = "__lykn_adt_v1_owner_Pair"; },
    (g) => { g.modules[0].typeDefinitions[0].parameters[1].binderId = 0; },
    (g) => { g.modules[0].typeDefinitions[0].parameters[1].name = "T"; },
    (g) => { g.modules[0].typeDefinitions[0].parameters[0].name = "string"; },
    (g) => { g.modules[0].typeDefinitions[0].cases[0].fields[0].type = param(2); },
    (g) => { g.modules[0].typeDefinitions[0].cases[0].fields[0].type = builtin("void"); },
    (g) => { g.modules[0].typeDefinitions[1].cases[0].fields[1].type = owner("a", "Link", builtin("string")); },
    (g) => { g.modules[0].typeDefinitions[0].cases[0].fields[2].type = owner("a", "Link"); },
    (g) => { g.modules[0].typeDefinitions[1].cases[0].fields[0].type = owner("a", "Pair", param(0), param(0)); },
    (g) => { g.modules[0].callables[0].signature = builtin("number"); },
    (g) => { g.modules[1].exports[0].ownerRef = ref("a", "Link"); },
    (g) => { g.modules[1].exports[0].namespaceExport = "mapBill"; },
    (g) => { g.modules[1].imports = []; },
    (g) => { g.modules.push(moduleRecord("orphan")); },
  ]) {
    const graph = fixture(); change(graph); rejects(() => readTypeInterfaces(graph));
  }
  const graph = readTypeInterfaces(fixture());
  rejects(() => graph.resolveType(param(0)), "unbound");
  rejects(() => graph.resolveType(builtin("void")), "void");
  equal(graph.resolveType(fn([], builtin("void"))).result, builtin("void"));
});

Deno.test("versioned reader validates v1 before lifting and never downgrades v2", () => {
  const old = { schema: "lykn.type-interfaces", version: 1, runtimeAbi: "lykn.adt.v1", currentModuleId: "old",
    modules: [{ moduleId: "old", imports: [], typeDefinitions: [{
      ownerRef: ref("old", "Legacy"), name: "Legacy", visibility: "public",
      cases: [{ name: "Old", fields: [{ name: "value", type: builtin("string") }] }],
    }], exports: [exported("old", "Legacy", "Legacy", ["Old"], 1)] }] };
  const graph = readTypeInterfacesText(JSON.stringify(old), "old");
  equal(graph.wireVersion, 1);
  equal(graph.owner(ref("old", "Legacy")).parameters, []);
  equal(graph.owner(ref("old", "Legacy")).producerProfile, profile(1));
  equal(graph.instantiateOwner(ref("old", "Legacy"), []).cases[0].fields[0].type, builtin("string"));
  rejects(() => readTypeInterfaces({ ...old, version: 2 }));
  rejects(() => readTypeInterfaces({ ...old, runtimeAbi: "lykn.adt.v2" }));
  rejects(() => readTypeInterfaces(old, "other"));
});

Deno.test("v1 lift preserves legacy accepted graphs without applying v2 restrictions", () => {
  const adt = (moduleId, declarationId) => ({ kind: "adt", ownerRef: ref(moduleId, declarationId) });
  const definition = (id, visibility, type) => ({
    ownerRef: ref("old", id), name: id, visibility,
    cases: [{ name: "Wrap", fields: [{ name: "value", type }] }],
  });
  const old = { schema: "lykn.type-interfaces", version: 1, runtimeAbi: "lykn.adt.v1",
    currentModuleId: "app", modules: [
      { moduleId: "old", imports: [], typeDefinitions: [
        definition("A", "public", adt("old", "B")),
        definition("B", "private", adt("old", "A")),
      ], exports: [{ name: "A", ownerRef: ref("old", "A"), namespaceExport: "A",
        ownerTokenExport: "__lykn_adt_v2_owner_A", caseExports: { Wrap: "wrapA" } }] },
      { moduleId: "app", imports: [imp("./old.js", "old")], typeDefinitions: [], exports: [] },
    ] };
  validateTypeInterfaces(old);
  const graph = readTypeInterfaces(old);
  equal(graph.resolveExport("./old.js", "A").ownerTokenExport, "__lykn_adt_v2_owner_A");
  equal(graph.owner(ref("old", "B")).cases[0].fields[0].type.ownerRef, ref("old", "A"));
});

Deno.test("wire text and data records reject duplicate keys, unsafe numbers and accessors", () => {
  const json = JSON.stringify(fixture());
  rejects(() => readTypeInterfacesText(json.replace('"version":2', '"version":2,"version":2')), "duplicate JSON key");
  rejects(() => readTypeInterfacesText(json.replace('"binderId":0', '"binderId":0,"binderId":1')), "duplicate JSON key");
  for (const spelling of ["-0", "0.0", "0e0", "9007199254740992"]) {
    rejects(() => readTypeInterfacesText(json.replace('"binderId":0', '"binderId":' + spelling)), "integer lexemes");
  }
  const g = fixture();
  g.modules[0].typeDefinitions[0].parameters[0].binderId = -0;
  rejects(() => readTypeInterfaces(g));
  let reads = 0;
  const h = fixture();
  Object.defineProperty(h.modules[0].typeDefinitions[0].parameters[0], "binderId", {
    get() { reads++; return 0; }, enumerable: true,
  });
  rejects(() => readTypeInterfaces(h));
  equal(reads, 0);
  const sparse = fixture(); delete sparse.modules[0];
  rejects(() => readTypeInterfaces(sparse));
});
