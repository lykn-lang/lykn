import { createProducerCompiler } from "../../packages/lang/producer-build.js";
import { macroEnv } from "../../packages/lang/expander-core.js";
import { readTypeInterfaces } from "../../packages/lang/versioned-type-interfaces.js";
import { lykn } from "../../packages/lang/mod.js";

const source = "(type Reading :constructors ((Recorded :object measurement) Missing)) " +
  "(type Partner :constructors ((Made))) (exports (type Reading) (type Partner))";
const options = { moduleId: "reading" };
function assert(value, message = "assertion failed") { if (!value) throw new Error(message); }
function rejects(f, fragment) {
  try { f(); } catch (e) { if (String(e).includes(fragment)) return; throw e; }
  throw new Error("expected rejection " + fragment);
}
function expected(product, text = source, config = options) {
  return { source: text, options: config, javascript: product.javascript, typeInterfaces: product.typeInterfaces };
}

Deno.test("producer receipts bind actual products and the issuing instance", () => {
  const compiler = createProducerCompiler();
  const product = compiler.build(source, options);
  assert(compiler.verify(product.receipt, expected(product)));
  assert(readTypeInterfaces(product.typeInterfaces).owner({ moduleId: "reading", declarationId: "Reading" }).runtimeAbi === "lykn.adt.v2");
  rejects(() => createProducerCompiler().verify(product.receipt, expected(product)), "foreign");
  rejects(() => compiler.verify({}, expected(product)), "foreign");
  rejects(() => compiler.verify(product.receipt, { ...expected(product), source: source + " " }), "source mismatch");
  rejects(() => compiler.verify(product.receipt, { ...expected(product), options: { moduleId: "other" } }), "options mismatch");
  rejects(() => compiler.verify(product.receipt, { ...expected(product), javascript: product.javascript + "\n" }), "JavaScript mismatch");
  const changed = structuredClone(product.typeInterfaces);
  changed.modules[0].exports[0].namespaceExport = "Other";
  rejects(() => compiler.verify(product.receipt, { ...expected(product), typeInterfaces: changed }), "interface mismatch");
  assert(compiler.verify(product.receipt, { ...expected(product), typeInterfaces: structuredClone(product.typeInterfaces) }));
  assert(compiler.build(source, options).javascript === product.javascript);
});

Deno.test("private producer builds emit actual mutable and frozen bindings", async () => {
  const compiler = createProducerCompiler();
  for (const version of [1, 2]) {
    const config = version === 1 ? { ...options, profile: "lykn.adt.v1" } : { ...options, profile: "lykn.adt.v2", owner: "Reading" };
    const product = compiler.build(source, config);
    assert(compiler.verify(product.receipt, expected(product, source, config)));
    const module = await import("data:text/javascript," + encodeURIComponent(product.javascript));
    const exported = product.typeInterfaces.modules[0].exports[0];
    assert(typeof module[exported.ownerTokenExport] === "symbol");
    assert(module[exported.caseExports.Recorded] === module.Reading.Recorded);
    const payload = { count: 1 };
    const value = module.Reading.Recorded(payload);
    assert(Object.isFrozen(value) === (version === 2));
    assert(Reflect.set(value, "measurement", {}) === (version === 1));
    assert(Object.isFrozen(module.Reading.Missing));
    assert(Object.isFrozen(module.Partner.Made));
    if (version === 2) {
      assert(value.measurement === payload);
      payload.count++;
      assert(value.measurement.count === 2);
      assert(product.typeInterfaces.modules[0].typeDefinitions[1].runtimeAbi === "lykn.adt.v1");
    }
  }
  const product = compiler.build(source, options);
  const module = await import("data:text/javascript," + encodeURIComponent(product.javascript));
  for (const value of [module.Reading.Recorded({ count: 1 }), module.Partner.Made]) {
    assert(Object.isFrozen(value));
    assert(!Reflect.set(value, "extra", true));
  }
  assert(product.typeInterfaces.modules[0].typeDefinitions.every((owner) => owner.runtimeAbi === "lykn.adt.v2"));
});

Deno.test("private field owners are nominal and stay private", async () => {
  const text = "(type Metadata :constructors ((Code :number code))) (type Label :constructors ((Stamped :Metadata metadata))) (exports (type Label))";
  const product = createProducerCompiler().build(text, { moduleId: "private", profile: "lykn.adt.v2", owner: "Label" });
  const graph = product.typeInterfaces.modules[0];
  assert(graph.typeDefinitions[0].visibility === "private");
  assert(graph.typeDefinitions[1].cases[0].fields[0].type.ownerRef.declarationId === "Metadata");
  const module = await import("data:text/javascript," + encodeURIComponent(product.javascript));
  assert(!Object.keys(module).some((key) => key.includes("Metadata")));
  let rejected = false;
  try { module.Label.Stamped({ tag: "Code", code: 1 }); } catch { rejected = true; }
  assert(rejected, "structural lookalike accepted");
});

Deno.test("source spelling survives Unicode and hyphenated names", async () => {
  const text = "(type Δείγμα :constructors ((Νέα-τιμή :number μέτρο) Κενό)) (exports (type Δείγμα))";
  const product = createProducerCompiler().build(text, { moduleId: "unicode" });
  const definition = product.typeInterfaces.modules[0].typeDefinitions[0];
  assert(definition.ownerRef.declarationId === "Δείγμα");
  assert(definition.cases[0].name === "Νέα-τιμή");
  const module = await import("data:text/javascript," + encodeURIComponent(product.javascript));
  const exported = product.typeInterfaces.modules[0].exports[0];
  assert(Object.values(module[exported.namespaceExport]).includes(module[exported.caseExports["Νέα-τιμή"]]));
});

Deno.test("unsupported inputs and ambient macros cannot execute during a build", () => {
  const compiler = createProducerCompiler();
  rejects(() => compiler.build(source, { ...options, assertions: "stripped" }), "only checked");
  rejects(() => compiler.build(source, { ...options, assertions: null }), "only checked");
  rejects(() => compiler.build(source, { ...options, profile: null }), "unsupported profile");
  rejects(() => compiler.build(source, { ...options, owner: "Reading" }), "forbids");
  rejects(() => compiler.build('(import "./x.js" (X)) ' + source, options), "only direct");
  rejects(() => compiler.build("(console:log 1) " + source, options), "only direct");
  rejects(() => compiler.build("(macro evil () 1) " + source, options), "only direct");
  const previous = macroEnv.get("type");
  const present = macroEnv.has("type");
  let calls = 0;
  try {
    macroEnv.set("type", () => { calls++; throw new Error("ambient macro ran"); });
    compiler.build(source, options);
    assert(calls === 0);
    assert(macroEnv.has("type"));
  } finally {
    if (present) macroEnv.set("type", previous);
    else macroEnv.delete("type");
  }
});

Deno.test("frozen selection requires an exported non-builtin owner", () => {
  const compiler = createProducerCompiler();
  const text = "(type Hidden :constructors ((Secret :number value))) (type Public :constructors ((Wrap :Hidden item))) (exports (type Public))";
  rejects(() => compiler.build(text, { moduleId: "p", profile: "lykn.adt.v2", owner: "Hidden" }),
    "explicitly exported");
  rejects(() => compiler.build(text, { moduleId: "p", profile: "lykn.adt.v2", owner: "Absent" }),
    "unknown selected owner");
  rejects(() => compiler.build(text + " (exports (type Public))", { moduleId: "p" }), "unique explicit");
  for (const name of ["void", "any", "number", "string", "boolean", "function", "object",
    "array", "symbol", "bigint", "promise"]) {
    rejects(() => compiler.build(`(type ${name} :constructors (Empty)) (exports (type ${name}))`, { moduleId: "p" }),
      "unique direct");
  }
  assert(compiler.build("(type voiding :constructors (Empty)) (exports (type voiding))",
    { moduleId: "p", profile: "lykn.adt.v2", owner: "voiding" }).javascript.length > 0);
  assert(compiler.build(text, { moduleId: "p", profile: "lykn.adt.v2", owner: "Public" })
    .typeInterfaces.modules[0].typeDefinitions[0].visibility === "private");
});

const mixed = `(type (Receipt T) :constructors ((Issued :T value) Pending))
(type (Pair L R) :constructors ((Both :L left :R right)))
(type (Batch T) :constructors (
  (Pack (:Pair :string (:Receipt :T)) data :number count)
  (Next (:Batch :T) tail)
  (Hidden (:Tag :T) label)
  Empty))
(type (Tag T) :constructors ((Label :T item)))
(exports (type Receipt) (type Pair) (type Batch))`;

Deno.test("generic producers retain scoped applications and actual nominal guards", async () => {
  const compiler = createProducerCompiler();
  for (const owner of ["Receipt", "Batch"]) {
    const config = { moduleId: "mixed", profile: "lykn.adt.v2", owner };
    const product = compiler.build(mixed, config);
    assert(compiler.verify(product.receipt, expected(product, mixed, config)));
    const graph = readTypeInterfaces(product.typeInterfaces);
    const ref = (declarationId) => ({ moduleId: "mixed", declarationId });
    const batch = graph.owner(ref("Batch"));
    const pair = graph.owner(ref("Pair"));
    const receipt = graph.owner(ref("Receipt"));
    assert(batch.parameters[0].name === "T" && receipt.parameters[0].name === "T");
    const batchSlot = batch.cases[0].fields[0].type.arguments[1].arguments[0].binder;
    const receiptSlot = receipt.cases[0].fields[0].type.binder;
    assert(batchSlot.declarationId === "Batch" && receiptSlot.declarationId === "Receipt");
    assert(pair.parameters[0].name === "L" && pair.parameters[1].name === "R");
    assert(batch.cases[1].fields[0].type.ownerRef.declarationId === "Batch");
    assert(batch.cases[2].fields[0].type.ownerRef.declarationId === "Tag");
    assert(graph.owner(ref("Tag")).visibility === "private");
    const module = await import("data:text/javascript," + encodeURIComponent(product.javascript));
    const issued = module.Receipt.Issued(42);
    const data = module.Pair.Both("x", issued);
    const packed = module.Batch.Pack(data, 3);
    assert(Object.isFrozen(packed) === (owner === "Batch"));
    assert(Object.isFrozen(issued) === (owner === "Receipt"));
    assert(module.Batch.Next(module.Batch.Empty).tail === module.Batch.Empty);
    assert(module.Receipt.Pending === module.Receipt.Pending);
    assert(!Object.keys(module).some((key) => key.includes("Tag")));
    rejects(() => module.Batch.Pack({ tag: "Both", left: "x", right: issued }, 3), "expected");
    rejects(() => module.Batch.Pack(data, "wrong"), "number");
    rejects(() => module.Batch.Next({ tag: "Empty" }), "expected");
    rejects(() => module.Batch.Hidden({ tag: "Label", item: 42 }), "expected");
    // A token identifies Pair, without establishing its erased arguments.
    assert(module.Batch.Pack(module.Pair.Both(99, false), 1).data.left === 99);
    assert(Reflect.set(packed, "count", 4) === (owner !== "Batch"));
  }
  rejects(() => lykn(mixed), "generic owner exports are not supported");
});

Deno.test("generic producer rejects malformed scopes, applications and export routes", () => {
  const compiler = createProducerCompiler();
  const config = { moduleId: "mixed" };
  for (const [text, reason] of [
    [mixed.replace("(:Pair :string (:Receipt :T))", "(:Pair :string)"), "expects 2"],
    [mixed.replace("(:Receipt :T)", "(:Receipt :Missing)"), "unknown field type"],
    [mixed.replace("(:Batch :T)", "(:Batch :string)"), "changes slots"],
    [mixed.replace("(type (Pair L R)", "(type (Pair L L)"), "invalid type parameter"],
    [mixed.replace("(exports (type Receipt)", "(exports Receipt"), "unique explicit"],
    [mixed.replace("(:Receipt :T)", "(:Receipt :T :T)"), "expects 1"],
  ]) rejects(() => compiler.build(text, config), reason);
});

Deno.test("monomorphic producers retain applied generic fields", async () => {
  const text = "(type (Receipt T) :constructors ((Issued :T value) Pending)) " +
    "(type Invoice :constructors ((Billed (:Receipt :number) paid))) (exports (type Invoice) (type Receipt))";
  const product = createProducerCompiler().build(text, { moduleId: "invoice" });
  const graph = readTypeInterfaces(product.typeInterfaces);
  const field = graph.owner({ moduleId: "invoice", declarationId: "Invoice" }).cases[0].fields[0];
  assert(field.type.ownerRef.declarationId === "Receipt" && field.type.arguments[0].keyword === "number");
  const module = await import("data:text/javascript," + encodeURIComponent(product.javascript));
  const paid = module.Receipt.Issued(42);
  assert(module.Invoice.Billed(paid).paid === paid);
  rejects(() => module.Invoice.Billed({ tag: "Issued", value: 42 }), "expected");
});
