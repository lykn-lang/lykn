import { createProducerCompiler } from "../../packages/lang/producer-build.js";
import { readTypeInterfaces } from "../../packages/lang/versioned-type-interfaces.js";

const leaf = "(type (Receipt T) :constructors ((Issued :T value) Pending)) " +
  "(type Partner :constructors ((Made :number count))) (exports (type Receipt) (type Partner))";
const bill = '(import "./a.js" ((alias Receipt Bill))) (exports Bill)';
const catalog = `(import "./bill.js" ((alias Bill Through)))
  (import "./a.js" ((alias Receipt Direct) Partner))
  (import "./b.js" ((alias Receipt Second)))
  (import "./a.js?copy=1" ((alias Receipt Query)))
  (import "./a.js#copy" ((alias Receipt Fragment)))
  (exports Through Direct Second Query Fragment Partner)`;
function assert(value, message = "assertion failed") { if (!value) throw new Error(message); }
function rejects(f, fragment) {
  try { f(); } catch (e) { if (String(e).includes(fragment)) return; throw e; }
  throw new Error("expected rejection " + fragment);
}
function request(base = "file:///install/") {
  const id = (path) => new URL(path, base).href;
  const edge = (specifier) => ({ specifier, targetModuleId: id(specifier) });
  const producer = (path) => ({ moduleId: id(path), source: leaf, imports: [],
    options: { moduleId: id(path), profile: "lykn.adt.v2", owner: "Receipt" } });
  const barrel = (path, source, imports) => ({ moduleId: id(path), source, imports,
    options: { moduleId: id(path) } });
  return { currentModuleId: id("catalog.js"), units: [
    barrel("catalog.js", catalog, ["./bill.js", "./a.js", "./b.js", "./a.js?copy=1", "./a.js#copy"].map(edge)),
    barrel("bill.js", bill, [edge("./a.js")]),
    ...["a.js", "b.js", "a.js?copy=1", "a.js#copy"].map(producer),
  ] };
}

Deno.test("resolved closure binds exact inputs and every reachable product", () => {
  const issuer = createProducerCompiler();
  const input = request();
  const built = issuer.buildClosure(input);
  const verification = { ...input, products: built.products };
  assert(issuer.verifyClosure(built.receipt, verification));
  assert(issuer.verifyClosure(built.receipt, structuredClone(verification)));
  rejects(() => createProducerCompiler().verifyClosure(built.receipt, verification), "foreign");
  for (const change of [
    (v) => { v.units[2].source += " "; },
    (v) => { v.units[2].options.owner = "Partner"; },
    (v) => { v.units[0].imports[1].targetModuleId = v.units[3].moduleId; },
    (v) => { v.units.reverse(); },
    (v) => { v.products[0].javascript += "\n"; },
    (v) => { v.products[0].typeInterfaces.modules[0].exports[0].ownerTokenExport = "wrong"; },
    (v) => { v.products.pop(); },
  ]) {
    const changed = structuredClone(verification);
    change(changed);
    rejects(() => issuer.verifyClosure(built.receipt, changed), "mismatch");
  }
  const root = built.products[0].typeInterfaces;
  const graph = readTypeInterfaces(root);
  const via = graph.moduleExport(root.currentModuleId, "Through");
  const direct = graph.moduleExport(root.currentModuleId, "Direct");
  assert(via.ownerRef.moduleId === direct.ownerRef.moduleId);
  assert(via.ownerRef.declarationId === "Receipt");
  assert(via.ownerTokenExport === "__lykn_adt_v2_owner_Through");
  assert(graph.moduleExport(root.currentModuleId, "Partner").ownerTokenExport === "__lykn_adt_v1_owner_Partner");
  assert(graph.moduleExport(root.currentModuleId, "Second").ownerRef.moduleId !== direct.ownerRef.moduleId);
  assert(graph.moduleExport(root.currentModuleId, "Query").ownerRef.moduleId !== direct.ownerRef.moduleId);
  assert(graph.moduleExport(root.currentModuleId, "Fragment").ownerRef.moduleId !== direct.ownerRef.moduleId);
  const original = structuredClone(verification);
  input.units[2].source += " changed";
  input.units[0].imports[0].targetModuleId = "other";
  assert(issuer.verifyClosure(built.receipt, original));
  rejects(() => issuer.verifyClosure(built.receipt, verification), "mismatch");
  let reads = 0;
  const accessor = structuredClone(original);
  Object.defineProperty(accessor.units[0], "source", { get() { reads++; return ""; } });
  rejects(() => issuer.verifyClosure(built.receipt, accessor), "invalid unit field");
  assert(reads === 0);
});

Deno.test("closure rejects incomplete, conflicting, unsupported and ungrounded inputs", () => {
  const issuer = createProducerCompiler();
  for (const [change, reason] of [
    [(r) => { r.units[0].imports.pop(); }, "missing edge"],
    [(r) => { r.units[0].imports.push(r.units[0].imports[0]); }, "duplicate edge"],
    [(r) => { r.units.push(r.units[2]); }, "duplicate module"],
    [(r) => { r.units[0].imports[0].targetModuleId = "absent"; }, "missing target"],
    [(r) => { r.units[0].imports.push({ specifier: "./extra.js", targetModuleId: r.units[2].moduleId }); }, "unrepresented"],
    [(r) => { r.units[1].source = '(import "./a.js" ((alias Hidden Bill))) (exports Bill)'; }, "missing or private"],
    [(r) => { r.units[1].source += " (console:log 1)"; }, "only named imports"],
    [(r) => { r.units[1].source += " (macro bad () 1)"; }, "only named imports"],
    [(r) => { r.units[1].source = '(import "./a.js" ())'; }, "unsupported import"],
    [(r) => { r.units[1].source = '(import "https://example/a.js" (Receipt))'; }, "unsupported import"],
    [(r) => { r.units[1].source = '(import "./a.js" ((alias Receipt class))) (exports class)'; }, "reserved word"],
    [(r) => { r.units[1].source = '(import "./a.js" (Absent))'; }, "missing or private"],
    [(r) => { r.units[1].source = '(import "./a.js" ((alias Receipt foo-bar) (alias Partner fooBar)))'; }, "duplicate local"],
    [(r) => { r.units[0].source += " (exports foo-bar fooBar)"; }, "duplicate"],
    [(r) => { r.units[1].options.moduleId = "other"; }, "moduleId mismatch"],
    [(r) => { r.units[1].source = '(import "./a.js" ((alias Receipt Bill) (alias Partner Bill))) (exports Bill)'; }, "duplicate local"],
    [(r) => { r.units[1].options = { moduleId: r.units[1].moduleId, profile: "lykn.adt.v2", owner: "Bill" }; }, "cannot select"],
    [(r) => { r.units[2].options.assertions = "stripped"; }, "only checked"],
    [(r) => {
      r.units[1].source = '(import "./a.js" (Bill)) (exports Bill)';
      r.units[1].imports[0].targetModuleId = r.units[1].moduleId;
    }, "ungrounded export cycle"],
    [(r) => { r.units[0].source += " (exports Through)"; }, "duplicate"],
  ]) {
    const input = request();
    change(input);
    rejects(() => issuer.buildClosure(input), reason);
  }
  const detached = request();
  const extra = structuredClone(detached.units[2]);
  extra.moduleId = extra.options.moduleId = "file:///extra.js";
  detached.units.push(extra);
  rejects(() => issuer.buildClosure(detached), "detached");
});

Deno.test("grounded static cycles and unused imports retain real dependencies", async () => {
  const dir = await Deno.makeTempDir({ prefix: "lykn-grounded-" });
  try {
    const base = new URL("file://" + dir + "/").href;
    const id = (path) => new URL(path, base).href;
    const unit = (path, source, imports) => ({ moduleId: id(path), source,
      options: { moduleId: id(path) },
      imports: imports.map((specifier) => ({ specifier, targetModuleId: id(specifier) })) });
    const input = { currentModuleId: id("a.js"), units: [
      unit("a.js", '(import "./b.js" ((alias B Unused))) (import "./leaf.js" ((alias Receipt X))) (exports X)', ["./b.js", "./leaf.js"]),
      unit("b.js", '(import "./a.js" ((alias X B))) (exports B)', ["./a.js"]),
      unit("leaf.js", leaf, []),
      // The no-forwarding unit still emits its static dependency.
    ] };
    const issuer = createProducerCompiler();
    const built = issuer.buildClosure(input);
    for (const p of built.products) await Deno.writeTextFile(decodeURIComponent(new URL(p.moduleId).pathname), p.javascript);
    const a = await import(id("a.js"));
    const b = await import(id("b.js"));
    const original = await import(id("leaf.js"));
    assert(a.X === b.B && a.X === original.Receipt);
    const only = { currentModuleId: id("only.js"), units: [
      unit("only.js", '(import "./leaf.js")', ["./leaf.js"]), unit("leaf.js", leaf, []),
    ] };
    const sideEffect = issuer.buildClosure(only).products[0];
    assert(sideEffect.javascript.includes('import "./leaf.js"'));
    assert(sideEffect.typeInterfaces.modules[0].exports.length === 0);
  } finally { await Deno.remove(dir, { recursive: true }); }
});

Deno.test("normalized names resolve through both defining and forwarding boundaries", async () => {
  const dir = await Deno.makeTempDir({ prefix: "lykn-normalized-" });
  try {
    const base = new URL("file://" + dir + "/").href;
    const id = (path) => new URL(path, base).href;
    const unit = (path, source, imports) => ({ moduleId: id(path), source,
      options: { moduleId: id(path) },
      imports: imports.map((specifier) => ({ specifier, targetModuleId: id(specifier) })) });
    const input = { currentModuleId: id("c.js"), units: [
      unit("a.js", "(type tax-receipt :constructors (Paid)) (exports (type tax-receipt))", []),
      unit("b.js", '(import "./a.js" ((alias taxReceipt my-bill))) (exports my-bill)', ["./a.js"]),
      unit("c.js", '(import "./b.js" ((alias myBill Final))) (exports Final)', ["./b.js"]),
    ] };
    const issuer = createProducerCompiler();
    const built = issuer.buildClosure(input);
    const graph = readTypeInterfaces(built.products[2].typeInterfaces);
    const final = graph.moduleExport(id("c.js"), "Final");
    assert(final.ownerRef.declarationId === "tax-receipt");
    assert(final.ownerRef.moduleId === id("a.js"));
    for (const p of built.products) await Deno.writeTextFile(decodeURIComponent(new URL(p.moduleId).pathname), p.javascript);
    const a = await import(id("a.js"));
    const b = await import(id("b.js"));
    const c = await import(id("c.js"));
    assert(a.taxReceipt === b.myBill && b.myBill === c.Final);
    assert(a.__lykn_adt_v1_owner_taxReceipt === c.__lykn_adt_v1_owner_Final);
    assert(a.taxReceipt.Paid === c.Final.Paid);
    const alternate = structuredClone(input);
    alternate.units[1].source = alternate.units[1].source.replace("(exports my-bill)", "(exports myBill)");
    rejects(() => issuer.buildClosure(alternate), "unresolved local export myBill");
  } finally { await Deno.remove(dir, { recursive: true }); }
});

Deno.test("actual ESM forwarding preserves identity across diamonds and installations", async () => {
  const dir = await Deno.makeTempDir({ prefix: "lykn-closure-" });
  try {
    const base = new URL("file://" + dir + "/").href;
    const input = request(base);
    const built = createProducerCompiler().buildClosure(input);
    const written = new Map();
    for (const product of built.products) {
      const path = decodeURIComponent(new URL(product.moduleId).pathname);
      if (written.has(path)) assert(written.get(path) === product.javascript);
      else { await Deno.writeTextFile(path, product.javascript); written.set(path, product.javascript); }
    }
    assert(written.size === 4);
    const root = await import(new URL("catalog.js", base).href);
    const direct = await import(new URL("a.js", base).href);
    assert(root.Through === root.Direct && root.Direct === direct.Receipt);
    assert(root.Through.Issued === direct.Receipt.Issued && root.Through.Pending === direct.Receipt.Pending);
    assert(new Set([root.Through, root.Second, root.Query, root.Fragment]).size === 4);
    assert(new Set([root.Through.Issued, root.Second.Issued, root.Query.Issued, root.Fragment.Issued]).size === 4);
    assert(root.__lykn_adt_v2_owner_Through === direct.__lykn_adt_v2_owner_Receipt);
    assert(root.__lykn_adt_v2_case_Through_Issued === direct.Receipt.Issued);
    assert(root.__lykn_adt_v1_owner_Partner === direct.__lykn_adt_v1_owner_Partner);
    assert(Object.isFrozen(root.Through.Issued(42)));
    assert(!Object.isFrozen(root.Partner.Made(1)));
  } finally { await Deno.remove(dir, { recursive: true }); }
});
