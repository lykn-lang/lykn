import { buildModules, compile } from "../../packages/lang/modules.js";
import { lykn } from "../../packages/lang/mod.js";
import { resetGensym } from "../../packages/lang/expander-core.js";

const leaf = "(type (Receipt T) :constructors ((Issued :T value) Pending)) (exports (type Receipt))";
const barrel = '(import "./a.js" ((alias Receipt Bill))) (exports Bill)';
const source = `(import "./a.js" ((alias Receipt Direct)))
  (import "./bill.js" (Bill))
  (import "./b.js" ((alias Receipt Other)))
  (bind (:Bill :string) receipt (Bill:Issued "paid"))
  (bind (:Direct :string) direct receipt)
  (bind (:Other :number) other (Other:Issued 12))
  (bind result (match receipt ((Bill:Issued value) value) (Bill:Pending "pending")))
  (exports receipt direct other result)`;
function fixture() {
  const unit = (moduleId, text, imports = [], profile = "lykn.adt.v1") => ({
    moduleId, source: text, imports, options: { moduleId, profile,
      ...(profile === "lykn.adt.v2" ? { owner: "Receipt" } : {}) },
  });
  const edge = (specifier, targetModuleId) => ({ specifier, targetModuleId });
  const units = [unit("a", leaf, [], "lykn.adt.v2"),
    unit("bill", barrel, [edge("./a.js", "a")]), unit("b", leaf)];
  const products = buildModules({ currentModuleId: "bill", units });
  return { moduleId: "use", modules: { units, products,
    imports: [edge("./a.js", "a"), edge("./bill.js", "bill"), edge("./b.js", "b")] } };
}
function rejects(action, fragment) {
  try { action(); } catch (error) {
    if (!String(error).includes(fragment)) throw error;
    return;
  }
  throw new Error("expected rejection: " + fragment);
}

Deno.test("source-backed imports share original identity through a barrel", () => {
  const options = fixture();
  const output = compile(source, options);
  if (!output.includes("./bill.js") || !output.includes("__lykn_adt_v2_owner_Receipt")) {
    throw new Error(output);
  }
  rejects(() => compile(source.replace('"paid"', "42"), options), "payload");
  rejects(() => compile(source.replace("direct receipt", "direct other"), options), "parametric type");
  rejects(() => compile(source.replace(":Direct :string", ":Direct :number"), options), "parametric type");
  if (compile(source, options) !== output) throw new Error("compilation is not reproducible");
  lykn("(bind unrelated (match 1 (1 2) (_ 3)))");
  if (compile(source, options) !== output) throw new Error("ambient compiler state leaked");
});

Deno.test("source-backed imports reject stale products and edges", () => {
  for (const change of [
    (o) => { o.modules.units[0].source += " "; },
    (o) => { o.modules.units[0].options.profile = "lykn.adt.v1"; delete o.modules.units[0].options.owner; },
    (o) => { o.modules.imports[0].targetModuleId = "missing"; },
    (o) => { o.modules.imports.pop(); },
    (o) => { o.modules.imports.push(o.modules.imports[0]); },
  ]) {
    const original = fixture();
    const options = structuredClone(original);
    options.modules.products = original.modules.products;
    change(options);
    let failed = false;
    try { compile(source, options); } catch { failed = true; }
    if (!failed) throw new Error("expected rejection");
  }
  const options = fixture();
  const altered = structuredClone(options.modules.products);
  altered[0].javascript += "\n";
  rejects(() => compile(source, { ...options, modules: { ...options.modules, products: altered } }), "foreign");
});

Deno.test("rebuilt products and emitted consumer run through actual ESM boundaries", async () => {
  const options = fixture();
  const directory = new URL("../../target/m1/s04/public/runtime/", import.meta.url);
  await Deno.mkdir(directory, { recursive: true });
  for (const [index, name] of ["a.js", "bill.js", "b.js"].entries()) {
    await Deno.writeTextFile(new URL(name, directory), options.modules.products[index].javascript);
  }
  await Deno.writeTextFile(new URL("use.js", directory), compile(source, options));
  const result = await import(new URL("use.js", directory).href);
  const a = await import(new URL("a.js", directory).href);
  const b = await import(new URL("b.js", directory).href);
  const bill = await import(new URL("bill.js", directory).href);
  if (result.result !== "paid" || result.receipt !== result.direct ||
      a.__lykn_adt_v2_owner_Receipt !== bill.__lykn_adt_v2_owner_Bill ||
      a.__lykn_adt_v2_owner_Receipt === b.__lykn_adt_v1_owner_Receipt) {
    throw new Error("runtime identity or match failed");
  }
});

Deno.test("opt-in entry preserves local compilation and rejects unsupported options", () => {
  const local = "(bind x 1)";
  if (compile(local) !== lykn(local)) throw new Error("local output differs");
  rejects(() => compile(source, { ...fixture(), strict: false }), "strict");
  rejects(() => compile(source, { ...fixture(), typeInterfaces: {} }), "strict");
  rejects(() => compile(source, { ...fixture(), assertions: "stripped" }), "invalid option");
  rejects(() => compile(source.replace("(Bill:Issued", "(Bill:Absent"), fixture()), "case");
});

Deno.test("nested positional arguments and private fields remain scoped", () => {
  const text = `(type (Receipt T) :constructors ((Issued :T value) Pending))
    (type (Pair L R) :constructors ((Both :L left :R right)))
    (type (Secret T) :constructors ((Hidden :T value)))
    (type (Envelope T) :constructors ((Wrap (:Pair :string (:Receipt :T)) data)
      (Private (:Secret :T) secret) Empty))
    (exports (type Receipt) (type Pair) (type Envelope))`;
  const units = [{ moduleId: "nested", source: text, imports: [], options: { moduleId: "nested" } }];
  const products = buildModules({ currentModuleId: "nested", units });
  const options = { moduleId: "use-nested", modules: { units, products,
    imports: [{ specifier: "./nested.js", targetModuleId: "nested" }] } };
  const input = `(import "./nested.js" (Receipt Pair Envelope))
    (bind (:Receipt :number) r (Receipt:Issued 7))
    (bind (:Pair :string (:Receipt :number)) p (Pair:Both "ok" r))
    (bind (:Envelope :number) e (Envelope:Wrap p))
    (bind (:Envelope :number) empty Envelope:Empty)
    (bind result (match e ((Envelope:Wrap data) data)
      ((Envelope:Private _) p) (Envelope:Empty p)))
    (exports result)`;
  if (!compile(input, options).includes("Envelope.Wrap")) throw new Error("missing construction");
  rejects(() => compile(input.replace(":string (:Receipt :number)", "(:Receipt :number) :string"), options),
    "parametric type");
  rejects(() => compile(input.replace("(Receipt:Issued 7)", '(Receipt:Issued "bad")'), options),
    "parametric type");
  rejects(() => compile(input.replace("(Receipt Pair Envelope)", "(Receipt Pair Envelope Secret)"), options),
    "unsupported export Secret");
});

Deno.test("imported owners respect local shadowing and reject cross-installation matches", () => {
  const options = fixture();
  const shadow = `(import "./bill.js" (Bill))
    (func identity :args (:number Bill) :returns :number :body Bill)
    (exports identity)`;
  const units = options.modules.units.slice(0, 2);
  if (!compile(shadow, { ...options, modules: {
    imports: [options.modules.imports[1]], units, products: buildModules({ currentModuleId: "bill", units }),
  } })) throw new Error("shadow failed");
  rejects(() => compile(source.replace("((Bill:Issued value) value)", "((Other:Issued value) value)"), options),
    "parametric type");
  rejects(() => compile(source + `
    (func choose :args ((:Bill :string) item :object Bill) :returns :string :body
      (match item ((Bill:Issued payload) payload) (Bill:Pending "pending")))`, options),
    "unknown owner");
});

Deno.test("mutable imported payload writes invalidate applied evidence", () => {
  const original = fixture();
  const units = [original.modules.units[2]];
  const options = { moduleId: "use", modules: {
    units, products: buildModules({ currentModuleId: "b", units }),
    imports: [{ specifier: "./b.js", targetModuleId: "b" }],
  } };
  const input = `(import "./b.js" (Receipt))
    (bind (:Receipt :string) value (Receipt:Issued "ok"))
    (set! value:value 9)
    (bind (:Receipt :string) stale value)`;
  rejects(() => compile(input, options), "parametric type");
});

Deno.test("typed modules cannot hide extra dependency routes in nested forms", () => {
  const options = fixture();
  for (const form of ['(kernel:import "./extra.js" (Hidden))',
    '(kernel:exports Other)', '(do (export "./extra.js" (Hidden)))']) {
    rejects(() => compile(source + "\n" + form, options), "unsupported typed interop");
  }
});

Deno.test("opt-in entry retains the exact legacy v1 interface route", () => {
  const ref = { moduleId: "legacy", declarationId: "Label" };
  const interfaces = { schema: "lykn.type-interfaces", version: 1, runtimeAbi: "lykn.adt.v1",
    currentModuleId: "consumer", modules: [
      { moduleId: "legacy", imports: [], typeDefinitions: [{ ownerRef: ref, name: "Label",
        visibility: "public", cases: [{ name: "Text", fields: [{ name: "value",
          type: { kind: "builtin", keyword: "string" } }] }] }],
      exports: [{ name: "Label", ownerRef: ref, namespaceExport: "Label",
        ownerTokenExport: "__lykn_adt_v1_owner_Label", caseExports: { Text: "__lykn_adt_v1_case_Label_Text" } }] },
      { moduleId: "consumer", imports: [{ specifier: "./legacy.js", targetModuleId: "legacy" }],
        typeDefinitions: [], exports: [] },
    ] };
  const input = '(import "./legacy.js" (Label)) (bind text (Label:Text "hello"))';
  const options = { moduleId: "consumer", typeInterfaces: interfaces };
  resetGensym();
  const output = compile(input, options);
  resetGensym();
  if (output !== lykn(input, options)) throw new Error("legacy output differs");
});

Deno.test("fixed nominal fields distinguish fresh installations through aliases", async () => {
  const provider = `(type Badge :constructors ((Named :string text)))
    (type (Envelope T) :constructors ((Stamped :Badge badge)))
    (exports (type Badge) (type Envelope))`;
  const units = ["primary", "copy"].map((moduleId) => ({
    moduleId, source: provider, imports: [], options: { moduleId },
  }));
  const products = buildModules({ currentModuleId: "primary", units });
  const options = { moduleId: "consumer", modules: { units, products, imports: [
    { specifier: "./primary.js", targetModuleId: "primary" },
    { specifier: "./copy.js", targetModuleId: "copy" },
  ] } };
  const source = `(import "./primary.js" ((alias Badge Seal) Envelope))
    (import "./copy.js" ((alias Badge Twin)))
    (bind :Seal badge (Seal:Named "approved"))
    (bind (:Envelope :number) stamped (Envelope:Stamped badge))
    (exports stamped badge)`;
  const output = compile(source, options);
  rejects(() => compile(source.replace(":Seal badge (Seal:Named", ":Twin badge (Twin:Named"), options),
    "parametric type");
  rejects(() => compile(source.replace("(Seal:Named \"approved\")", '(obj :tag "Named" :text "approved")'), options),
    "parametric type");
  rejects(() => compile(source, { ...options, modules: { ...options.modules,
    products: products.map((product, index) => index ? product : { ...product, javascript: product.javascript + "\n" }),
  } }), "foreign");
  const directory = await Deno.makeTempDir({ prefix: "lykn-nominal-" });
  try {
    await Deno.writeTextFile(`${directory}/primary.js`, products[0].javascript);
    await Deno.writeTextFile(`${directory}/copy.js`, products[1].javascript);
    await Deno.writeTextFile(`${directory}/consumer.js`, output);
    const result = await import(new URL(`file://${directory}/consumer.js`).href);
    if (result.stamped.badge !== result.badge || result.badge.text !== "approved") {
      throw new Error("fixed nominal payload identity was lost");
    }
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
});
