import { createProducerCompiler } from "../../packages/lang/producer-build.js";
import { macroEnv } from "../../packages/lang/expander-core.js";
import { readTypeInterfaces } from "../../packages/lang/versioned-type-interfaces.js";

const source = "(type Reading (Recorded :object measurement) Missing) " +
  "(type Partner (Made)) (exports (type Reading) (type Partner))";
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
  assert(readTypeInterfaces(product.typeInterfaces).owner({ moduleId: "reading", declarationId: "Reading" }).runtimeAbi === "lykn.adt.v1");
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
    const config = version === 1 ? options : { ...options, profile: "lykn.adt.v2", owner: "Reading" };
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
});

Deno.test("private field owners are nominal and stay private", async () => {
  const text = "(type Metadata (Code :number code)) (type Label (Stamped :Metadata metadata)) (exports (type Label))";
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
  const text = "(type Δείγμα (Νέα-τιμή :number μέτρο) Κενό) (exports (type Δείγμα))";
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
  const text = "(type Hidden (Secret :number value)) (type Public (Wrap :Hidden item)) (exports (type Public))";
  rejects(() => compiler.build(text, { moduleId: "p", profile: "lykn.adt.v2", owner: "Hidden" }),
    "explicitly exported");
  rejects(() => compiler.build(text, { moduleId: "p", profile: "lykn.adt.v2", owner: "Absent" }),
    "unknown selected owner");
  rejects(() => compiler.build(text + " (exports (type Public))", { moduleId: "p" }), "unique explicit");
  for (const name of ["void", "any", "number", "string", "boolean", "function", "object",
    "array", "symbol", "bigint", "promise"]) {
    rejects(() => compiler.build(`(type ${name} Empty) (exports (type ${name}))`, { moduleId: "p" }),
      "unique direct");
  }
  assert(compiler.build("(type voiding Empty) (exports (type voiding))",
    { moduleId: "p", profile: "lykn.adt.v2", owner: "voiding" }).javascript.length > 0);
  assert(compiler.build(text, { moduleId: "p", profile: "lykn.adt.v2", owner: "Public" })
    .typeInterfaces.modules[0].typeDefinitions[0].visibility === "private");
});
