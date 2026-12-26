import { lykn } from "../../packages/lang/mod.js";
import { compileLykn } from "../../packages/browser/compiler.js";
import { validateTypeInterfaces } from "../../packages/lang/type-interfaces.js";

function fixture() {
  const ownerRef = { moduleId: "pkg/label", declarationId: "Label" };
  const exported = (name) => ({
    name, ownerRef: { ...ownerRef }, namespaceExport: name,
    ownerTokenExport: `__lykn_adt_v1_owner_${name}`,
    caseExports: Object.fromEntries(["MissingField", "Text"].map((c) =>
      [c, `__lykn_adt_v1_case_${name}_${c}`])),
  });
  return {
    schema: "lykn.type-interfaces", version: 1, runtimeAbi: "lykn.adt.v1",
    currentModuleId: "app/main",
    modules: [
      { moduleId: "pkg/label", imports: [], typeDefinitions: [{
        ownerRef, name: "Label", visibility: "public", cases: [
          { name: "MissingField", fields: [] },
          { name: "Text", fields: [{ name: "value", type: { kind: "builtin", keyword: "string" } }] },
        ],
      }], exports: [exported("Label")] },
      { moduleId: "app/barrel", imports: [{ specifier: "./label.js", targetModuleId: "pkg/label" }],
        typeDefinitions: [], exports: [exported("Renamed")] },
      { moduleId: "app/main", imports: [{ specifier: "./barrel.js", targetModuleId: "app/barrel" }],
        typeDefinitions: [], exports: [] },
    ],
  };
}

function equal(actual, expected) {
  if (actual !== expected) throw new Error(`expected ${expected}, got ${actual}`);
}
function legacyProducerGraph() {
  const graph = fixture();
  graph.currentModuleId = "pkg/label";
  graph.modules = [graph.modules[0]];
  return graph;
}
function rejects(action, message) {
  try { action(); } catch (error) {
    if (!String(error).includes(message)) throw error;
    return;
  }
  throw new Error(`expected rejection containing ${message}`);
}

Deno.test("v1 graph validates exact shapes, identity and routes", () => {
  const input = fixture();
  const graph = validateTypeInterfaces(input, "app/main");
  equal(graph.resolveExport("./barrel.js", "Renamed").ownerRef.moduleId, "pkg/label");
  equal(graph.case({ moduleId: "pkg/label", declarationId: "Label" }, "Text").fields[0].name, "value");
  input.modules[0].typeDefinitions[0].cases[1].fields[0].name = "changed";
  equal(graph.case({ moduleId: "pkg/label", declarationId: "Label" }, "Text").fields[0].name, "value");
  rejects(() => graph.resolveExport("./wrong.js", "Renamed"), "no import");
  rejects(() => graph.resolveExport("./barrel.js", "Missing"), "not found");
  rejects(() => validateTypeInterfaces(fixture(), "other"), "moduleId");
  for (const change of [
    (f) => { f.version = 999; },
    (f) => { f.extra = true; },
    (f) => { f.modules[0].typeDefinitions[0].visibility = "private"; },
    (f) => { f.modules[0].typeDefinitions[0].cases[1].fields[0].type = {
      kind: "adt", ownerRef: { moduleId: "absent", declarationId: "Missing" },
    }; },
    (f) => { f.modules[1].exports[0].caseExports.Extra = "extra"; },
    (f) => { f.modules[1].imports = []; },
    (f) => { f.modules[2].imports[0].targetModuleId = "absent"; },
    (f) => { f.modules.push({ moduleId: "unreachable", imports: [], typeDefinitions: [], exports: [] }); },
    (f) => { f.modules[0].typeDefinitions[0].cases.push({ name: "Text", fields: [] }); },
    (f) => { f.modules[1].exports[0].ownerTokenExport = "Renamed"; },
    (f) => { f.modules[0].typeDefinitions[0].cases[1].fields[0].type.keyword = "void"; },
  ]) {
    const candidate = fixture();
    change(candidate);
    rejects(() => validateTypeInterfaces(candidate), "typeInterfaces:");
  }
});

Deno.test("v1 graph rejects accessors and sparse arrays without reading them", () => {
  let reads = 0;
  const accessor = (object, key) => Object.defineProperty(object, key, {
    configurable: true, enumerable: true,
    get() { reads++; throw new Error("getter was invoked"); },
  });
  for (const change of [
    (f) => accessor(f, "version"),
    (f) => accessor(f.modules[0].typeDefinitions[0].cases[1].fields[0].type, "kind"),
    (f) => accessor(f.modules[0].typeDefinitions[0].cases[1].fields[0].type, "keyword"),
    (f) => accessor(f.modules, "0"),
    (f) => { delete f.modules[1]; },
    (f) => accessor(f.modules[0].exports[0].caseExports, "Text"),
  ]) {
    const graph = fixture();
    change(graph);
    rejects(() => validateTypeInterfaces(graph), "typeInterfaces:");
  }
  equal(reads, 0);
});

Deno.test("Public and browser resolve renamed imports independently per call", () => {
  const source = `(import "./barrel.js" ((alias Renamed label)))
(bind value (label:Text "hello"))
(bind absent label:MissingField)`;
  for (const compile of [lykn, compileLykn]) {
    const options = { moduleId: "app/main", typeInterfaces: fixture() };
    const output = compile(source, options);
    equal(typeof output, "string");
    rejects(() => compile(source.replace('Text "hello"', 'Text'), options), "expects 1 argument");
    rejects(() => compile(source.replace("label:MissingField", "label:Unknown"), options), "unknown case");
    rejects(() => compile(source.replace("./barrel.js", "./absent.js"), options), "no import");
    rejects(() => compile("(bind value 1)", options), "unused import");
    const invalid = fixture();
    invalid.version = 999;
    rejects(() => compile(source, { typeInterfaces: invalid }), "expected lykn.type-interfaces v1");
    equal(compile(source, options).includes("__lykn_adt_v1_owner_Renamed"), true);
    equal(compile(source).includes("__lykn_adt_v1_owner_Renamed"), false);
    equal(compile("(bind value 1)"), compile("(bind value 1)", {}));
  }
});

Deno.test("kernel module escapes obey exact routes and resolve typed imports", () => {
  const graph = fixture();
  const source = `(kernel:import "./barrel.js" ((alias Renamed label)))
    (func consume :args (:label item) :body
      (match item ((label:Text value) value) (label:MissingField "missing")))`;
  for (const compile of [lykn, compileLykn]) {
    const output = compile(source, { typeInterfaces: graph });
    equal(output.includes("__lykn_adt_v1_owner_Renamed"), true);
    rejects(() => compile(source.replace("label:Text value", "label:Text"), {
      typeInterfaces: graph,
    }), "expects 1 pattern field");
    rejects(() => compile('(kernel:import "./missing.js" (Renamed))', {
      typeInterfaces: graph,
    }), "no import");
    rejects(() => compile('(kernel:export "./missing.js" (names Renamed))', {
      typeInterfaces: graph,
    }), "no import");
    rejects(() => compile("(kernel:import module (Renamed))", {
      typeInterfaces: graph,
    }), "literal module specifier");
    rejects(() => compile("(import module (Renamed))", {
      typeInterfaces: graph,
    }), "literal module specifier");
    const plain = { schema: "lykn.type-interfaces", version: 1, runtimeAbi: "lykn.adt.v1",
      currentModuleId: "plain", modules: [
        { moduleId: "plain", imports: [{ specifier: "./ordinary.js", targetModuleId: "ordinary" }],
          typeDefinitions: [], exports: [] },
        { moduleId: "ordinary", imports: [], typeDefinitions: [], exports: [] },
      ] };
    equal(compile('(kernel:export "./ordinary.js" (names value))', { typeInterfaces: plain })
      .includes('from "./ordinary.js"'), true);
  }
});

Deno.test("Lykn import names and physical namespace exports remain separate", () => {
  const graph = fixture();
  graph.modules[1].exports[0].namespaceExport = "ActualNamespace";
  const source = '(import "./barrel.js" ((alias Renamed label))) (bind value (label:Text "x"))';
  for (const compile of [lykn, compileLykn]) {
    const output = compile(source, { typeInterfaces: graph });
    equal(output.includes("ActualNamespace as label"), true);
    const shadowed = compile(`${source}
      (func call :args (:any label) :body (label:Text 42))`, { typeInterfaces: graph });
    equal(shadowed.includes("label.Text(42)"), true);
  }
});

Deno.test("current source declarations and ABI must match the supplied graph", () => {
  const graph = fixture();
  graph.currentModuleId = "pkg/label";
  graph.modules = [graph.modules[0]];
  const source = "(type Label :constructors (MissingField (Text :string value))) (exports (type Label))";
  for (const compile of [lykn, compileLykn]) {
    equal(compile(source, { typeInterfaces: graph }).includes("__lykn_adt_v1_owner_Label"), true);
    rejects(() => compile(source.replace(":string", ":number"), { typeInterfaces: graph }), "different field");
    rejects(() => compile(source.replace("(exports (type Label))", ""), { typeInterfaces: graph }), "different visibility");
    const stale = structuredClone(graph);
    stale.modules[0].exports[0].ownerTokenExport = "WrongToken";
    rejects(() => compile(source, { typeInterfaces: stale }), "different ABI export");
    rejects(() => compile(source, {
      typeInterfaces: graph, adtProducerProfile: "frozen-outer-v2", adtProducerOwner: "Label",
    }), "cannot be combined");
    const nested = structuredClone(graph);
    nested.modules[0].typeDefinitions.push({
      ownerRef: { moduleId: "pkg/label", declarationId: "Wrapper" },
      name: "Wrapper", visibility: "private",
      cases: [{ name: "Wrap", fields: [{
        name: "label", type: { kind: "adt", ownerRef: { moduleId: "pkg/label", declarationId: "Label" } },
      }] }],
    });
    equal(typeof compile(`${source} (type Wrapper :constructors ((Wrap :Label label)))`, { typeInterfaces: nested }), "string");
  }
});

Deno.test("imported full guards require a token for each nominal field owner", () => {
  const graph = fixture();
  const secretRef = { moduleId: "pkg/label", declarationId: "Secret" };
  graph.modules[0].typeDefinitions.push({
    ownerRef: secretRef, name: "Secret", visibility: "private",
    cases: [{ name: "Hidden", fields: [] }],
  });
  graph.modules[0].typeDefinitions[0].cases[1].fields[0].type = { kind: "adt", ownerRef: secretRef };
  const prefix = '(import "./barrel.js" ((alias Renamed label)))';
  const guard = '(func consume :args (:label item) :body item)';
  for (const compile of [lykn, compileLykn]) {
    equal(typeof compile(`${prefix} (bind item (label:Text input))`, { typeInterfaces: graph }), "string");
    equal(typeof compile(`${prefix} (match item ((label:Text value) value) (_ null))`, {
      typeInterfaces: graph,
    }), "string");
    rejects(() => compile(`${prefix} ${guard}`, { typeInterfaces: graph }), "check the field inside the producer");
    const publicGraph = structuredClone(graph);
    publicGraph.modules[0].typeDefinitions[1].visibility = "public";
    for (const module of publicGraph.modules.slice(0, 2)) {
      module.exports.push({
        name: "Secret", ownerRef: secretRef, namespaceExport: "Secret",
        ownerTokenExport: "__lykn_adt_v1_owner_Secret",
        caseExports: { Hidden: "__lykn_adt_v1_case_Secret_Hidden" },
      });
    }
    const both = '(import "./barrel.js" ((alias Renamed label) Secret))';
    equal(typeof compile(`${both} ${guard}`, { typeInterfaces: publicGraph }), "string");
  }
});

Deno.test("real renamed ESM preserves token, guards and qualified patterns", async () => {
  const directory = await Deno.makeTempDir();
  try {
    const producer = `(type Label :constructors (MissingField (Text :string value))) (exports (type Label))`;
    const barrel = `(import "./label.js" ((alias Label Renamed))) (exports Renamed)`;
    const consumer = `(import "./barrel.js" ((alias Renamed label) (alias Renamed alternate)))
      (func consume :args (:label item) :returns :string :body
        (match item ((alternate:Text value) value) (alternate:MissingField "missing")))
      (func recognize :args (:any item) :returns :string :body
        (match item ((label:Text value) value) (label:MissingField "missing") (_ "foreign")))
      (exports consume recognize)`;
    const barrelGraph = fixture();
    barrelGraph.currentModuleId = "app/barrel";
    barrelGraph.modules.pop();
    for (const [index, compile] of [lykn, compileLykn].entries()) {
    const root = `${directory}/${index}`;
    await Deno.mkdir(root);
    await Deno.writeTextFile(`${root}/label.js`, compile(producer, { typeInterfaces: legacyProducerGraph() }));
    await Deno.writeTextFile(`${root}/barrel.js`, compile(barrel, { typeInterfaces: barrelGraph }));
    const source = index === 0 ? consumer : consumer.replace("(import ", "(kernel:import ");
    await Deno.writeTextFile(`${root}/main.js`, compile(source, { typeInterfaces: fixture() }));
    const url = (name) => new URL(`file://${root}/${name}`).href;
    const label = await import(url("label.js"));
    const renamed = await import(url("barrel.js"));
    const main = await import(url("main.js"));
    const second = await import(url("label.js?other"));
    equal(renamed.Renamed, label.Label);
    equal(renamed.__lykn_adt_v1_owner_Renamed, label.__lykn_adt_v1_owner_Label);
    equal(renamed.__lykn_adt_v1_case_Renamed_Text, label.__lykn_adt_v1_case_Label_Text);
    equal(main.consume(renamed.Renamed.Text("hello")), "hello");
    equal(main.recognize(label.Label.MissingField), "missing");
    equal(main.recognize(second.Label.Text("foreign")), "foreign");
    equal(main.recognize({ tag: "Text", value: "forged" }), "foreign");
    rejects(() => main.consume(second.Label.Text("foreign")), "expected label");
    rejects(() => main.consume({ tag: "Text", value: "forged" }), "expected label");
    }
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
});

Deno.test("generated ABI imports preserve authored ESM evaluation order", async () => {
  const directory = await Deno.makeTempDir();
  try {
    for (const [index, compile] of [lykn, compileLykn].entries()) {
      const root = `${directory}/${index}`;
      await Deno.mkdir(root);
      const graph = fixture();
      graph.modules[2].imports.unshift({ specifier: "./effect.js", targetModuleId: "app/effect" });
      graph.modules.push({ moduleId: "app/effect", imports: [], typeDefinitions: [], exports: [] });
      const barrel = fixture();
      barrel.currentModuleId = "app/barrel";
      barrel.modules.pop();
      await Deno.writeTextFile(`${root}/effect.js`, compile('(globalThis:__li01Order:push "effect")'));
      await Deno.writeTextFile(`${root}/label.js`, compile(`
        (globalThis:__li01Order:push "label")
        (type Label :constructors (MissingField (Text :string value))) (exports (type Label))`, { typeInterfaces: legacyProducerGraph() }));
      await Deno.writeTextFile(`${root}/barrel.js`, compile(`
        (import "./label.js" ((alias Label Renamed))) (exports Renamed)
        (globalThis:__li01Order:push "barrel")`, { typeInterfaces: barrel }));
      await Deno.writeTextFile(`${root}/main.js`, compile(`
        (import "./effect.js")
        (import "./barrel.js" ((alias Renamed label)))
        (bind value (label:Text "hello"))`, { typeInterfaces: graph }));
      globalThis.__li01Order = [];
      await import(new URL(`file://${root}/main.js`).href);
      equal(globalThis.__li01Order.join(","), "effect,label,barrel");
    }
  } finally {
    delete globalThis.__li01Order;
    await Deno.remove(directory, { recursive: true });
  }
});

Deno.test("graph-described private owners retain nominal constructor field checks", async () => {
  const graph = {
    schema: "lykn.type-interfaces", version: 1, runtimeAbi: "lykn.adt.v1",
    currentModuleId: "producer", modules: [{
      moduleId: "producer", imports: [], typeDefinitions: [
        { ownerRef: { moduleId: "producer", declarationId: "Metadata" }, name: "Metadata",
          visibility: "private", cases: [{ name: "Code", fields: [
            { name: "code", type: { kind: "builtin", keyword: "string" } },
          ] }] },
        { ownerRef: { moduleId: "producer", declarationId: "Label" }, name: "Label",
          visibility: "public", cases: [{ name: "Stamped", fields: [
            { name: "metadata", type: { kind: "adt",
              ownerRef: { moduleId: "producer", declarationId: "Metadata" } } },
          ] }] },
      ], exports: [{ name: "Label", ownerRef: { moduleId: "producer", declarationId: "Label" },
        namespaceExport: "Label", ownerTokenExport: "__lykn_adt_v1_owner_Label",
        caseExports: { Stamped: "__lykn_adt_v1_case_Label_Stamped" } }],
    }],
  };
  const source = `(type Metadata :constructors ((Code :string code)))
    (type Label :constructors ((Stamped :Metadata metadata))) (exports (type Label))`;
  const directory = await Deno.makeTempDir();
  try {
    for (const [index, compile] of [lykn, compileLykn].entries()) {
      equal(compile(source).includes("function Code("), true);
      const output = compile(source, { typeInterfaces: graph });
      equal(output.includes("const Metadata ="), true);
      const path = `${directory}/producer-${index}.js`;
      await Deno.writeTextFile(path, output);
      const producer = await import(new URL(`file://${path}`).href);
      equal("Metadata" in producer, false);
      equal("__lykn_adt_v1_owner_Metadata" in producer, false);
      rejects(() => producer.Label.Stamped({ tag: "Code", code: "fake" }), "expected Metadata");
      const withFactory = `${source}
        (func make :args (:string code) :body (Metadata:Code code)) (exports make)`;
      const factoryPath = `${directory}/factory-${index}.js`;
      await Deno.writeTextFile(factoryPath, compile(withFactory, { typeInterfaces: graph }));
      const factory = await import(new URL(`file://${factoryPath}`).href);
      equal(factory.Label.Stamped(factory.make("real")).metadata.code, "real");
    }
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
});
