import { buildModules, compile } from "../../packages/lang/modules.js";

function assertEquals(actual, expected) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
  }
}

function assertThrows(callback, _type, message) {
  try {
    callback();
  } catch (error) {
    if (message && !String(error).includes(message)) throw error;
    return;
  }
  throw new Error("expected callback to throw");
}

const receipt = "(type (Receipt T) :constructors ((Issued :T value) Pending)) (exports (type Receipt))";
const helper = `(import "./receipt.js" (Receipt))
  (func (issue T) :args (:boolean ready :T value) :returns (:Receipt :T)
    :body (if ready (Receipt:Issued value) Receipt:Pending))
  (exports issue)`;
const barrel = '(import "./helper.js" ((alias issue sell))) (exports sell)';
const consumer = `(import "./receipt.js" (Receipt))
  (import "./shop.js" ((alias sell buy)))
  (bind (:Receipt :string) item (buy true "paid"))
  (bind answer (match item ((Receipt:Issued value) value) (Receipt:Pending "pending")))
  (exports item answer)`;
const edge = (specifier, targetModuleId) => ({ specifier, targetModuleId });
const unit = (moduleId, source, imports = [], profile = "lykn.adt.v1") => ({
  moduleId, source, imports, options: { moduleId, profile,
    ...(profile === "lykn.adt.v2" ? { owner: "Receipt" } : {}) },
});
function fixture(helperSource = helper, profile = "lykn.adt.v1") {
  const units = [
    unit("receipt", receipt, [], profile),
    unit("helper", helperSource, [edge("./receipt.js", "receipt")]),
    unit("shop", barrel, [edge("./helper.js", "helper")]),
  ];
  const products = buildModules({ currentModuleId: "shop", units });
  return { moduleId: "consumer", modules: { units, products,
    imports: [edge("./receipt.js", "receipt"), edge("./shop.js", "shop")] } };
}

Deno.test("verified helper checks both exits and preserves a renamed callable", () => {
  const options = fixture();
  const output = compile(consumer, options);
  if (!output.includes('buy(true, "paid")')) throw new Error(output);
  assertEquals(options.modules.products[1].typeInterfaces.modules[1].callables[0].name, "issue");
  assertThrows(() => compile(consumer.replace('"paid"', "42"), options), Error, "parametric type");
  assertThrows(() => compile(consumer.replace(" (Receipt:Pending \"pending\")", ""), options), Error, "non-exhaustive");
  assertThrows(() => compile(consumer.replace(":Receipt :string", ":Receipt :number"), options), Error, "parametric type");
  assertThrows(() => fixture(helper.replace("Receipt:Pending", '(Receipt:Issued "wrong")')), Error, "parametric type");
  assertThrows(() => fixture(helper.replace("if ready", "if true").replace("Receipt:Pending", '(Receipt:Issued "wrong")')), Error, "parametric type");
});

Deno.test("helper proof rejects unsupported source and copied or stale products", () => {
  for (const replacement of ["(foreign value)", "(set! value 3)", "(if ready Receipt:Pending)"]) {
    assertThrows(() => fixture(helper.replace("(if ready (Receipt:Issued value) Receipt:Pending)", replacement)));
  }
  const options = fixture();
  assertThrows(() => compile(consumer, { ...options, modules: { ...options.modules,
    products: structuredClone(options.modules.products) } }));
  const units = options.modules.units.map((u) => ({ ...u }));
  units[1].source = helper.replace("if ready", "if true");
  assertThrows(() => compile(consumer, { ...options, modules: { ...options.modules, units } }));
});

Deno.test("monomorphic helpers check every exit and singleton syntax", () => {
  const fixed = `(import "./receipt.js" (Receipt))
    (func issue :args (:boolean ready :number value) :returns (:Receipt :number)
      :body (if ready (Receipt:Issued value) Receipt:Pending))
    (exports issue)`;
  const options = fixture(fixed);
  compile(consumer.replace(":Receipt :string", ":Receipt :number").replace('"paid"', "42")
    .replace('(Receipt:Pending "pending")', "(Receipt:Pending 0)"), options);
  for (const text of [
    fixed.replace("if ready", "if true").replace("Receipt:Pending", '(Receipt:Issued "bad")'),
    fixed.replace("Receipt:Pending", "(Receipt:Pending)"),
    fixed.replace(":args (:boolean ready :number value) :returns (:Receipt :number)",
      ":returns (:Receipt :number) :args (:boolean ready :number value)"),
    fixed.replace(":number value", ":number Receipt"),
    fixed.replace(":number value", ":number _").replace("Issued value", "Issued _"),
  ]) assertThrows(() => fixture(text));
});

Deno.test("helper names and parameters cannot capture literals or imported bindings", () => {
  for (const name of ["true", "false", "_", "null", "if"]) {
    assertThrows(() => fixture(helper.replace(":T value", `:T ${name}`)
      .replace("Issued value", `Issued ${name}`)));
  }
  for (const name of ["func", "body", "args", "ready-value"]) {
    fixture(helper.replace(":T value", `:T ${name}`).replace("Issued value", `Issued ${name}`));
  }
  assertThrows(() => fixture(helper.replace("(issue T)", "(Receipt T)").replace("(exports issue)", "(exports Receipt)")));
  assertThrows(() => fixture(helper.replace("(Receipt)", "((alias Receipt issue-name))")
    .replaceAll("Receipt:", "issue-name:").replace(":Receipt ", ":issue-name ")
    .replace("(issue T)", "(issueName T)").replace("(exports issue)", "(exports issueName)")));
});

Deno.test("verified calls respect lexical shadowing and invalidated results", () => {
  const options = fixture();
  const prefix = `(import "./receipt.js" (Receipt))
    (import "./shop.js" ((alias sell buy)))`;
  const shadow = `${prefix}
    (func use :args () :returns :number
      :body (let (buy (fn (:number x) x)) (buy 42)))
    (bind result (use)) (exports result)`;
  compile(shadow, options);
  const invalid = `${prefix}
    (bind (:Receipt :string) item (buy true "paid"))
    (set! item:value 9)
    (bind (:Receipt :string) stale item)`;
  assertThrows(() => compile(invalid, options));
  assertThrows(() => compile(consumer.replace("(buy true \"paid\")", "(buy 42 \"paid\")"), options));
});

Deno.test("direct and forwarded calls retain distinct installation identities", () => {
  const options = fixture();
  const units = [...options.modules.units,
    unit("receipt-other", receipt),
    unit("helper-other", helper, [edge("./receipt.js", "receipt-other")])];
  const products = buildModules({ currentModuleId: "shop", units });
  const config = { moduleId: "consumer", modules: { units, products, imports: [
    edge("./receipt.js", "receipt"), edge("./shop.js", "shop"),
    edge("./helper-other.js", "helper-other"), edge("./other.js", "receipt-other"),
  ] } };
  const source = `(import "./receipt.js" (Receipt))
    (import "./shop.js" ((alias sell buy)))
    (import "./helper-other.js" ((alias issue other-issue)))
    (import "./other.js" ((alias Receipt Other)))
    (bind (:Receipt :string) first (buy true "paid"))
    (bind (:Other :number) second (other-issue false 42))
    (bind result (match first ((Receipt:Issued value) value) (Receipt:Pending "pending")))
    (exports result)`;
  compile(source, config);
  assertThrows(() => compile(source.replace("(:Other :number) second", "(:Receipt :number) second"), config),
    Error, "parametric type");
  assertThrows(() => compile(source.replace("((Receipt:Issued value)", "((Other:Issued value)"), config),
    Error, "mixed constructor types");
});

Deno.test("verified helper modules execute through actual ESM boundaries", async () => {
  const path = await Deno.makeTempDir();
  const directory = new URL("file://" + path + "/");
  try {
    for (const profile of ["lykn.adt.v1", "lykn.adt.v2"]) {
    const options = fixture(helper, profile);
    const sub = new URL(profile + "/", directory);
    await Deno.mkdir(sub, { recursive: true });
    for (const [i, file] of ["receipt.js", "helper.js", "shop.js"].entries()) {
      await Deno.writeTextFile(new URL(file, sub), options.modules.products[i].javascript);
    }
    const source = consumer.replace('(exports item answer)', `
      (bind (:Receipt :number) other (buy false 42))
      (bind second (match other ((Receipt:Issued value) value) (Receipt:Pending 0)))
      (exports item answer other second)`);
    await Deno.writeTextFile(new URL("consumer.js", sub), compile(source, options));
    const result = await import(new URL("consumer.js", sub).href);
      assertEquals([result.answer, result.second, result.other.tag], ["paid", 0, "Pending"]);
      const shadow = `(import "./receipt.js" (Receipt))
        (import "./shop.js" ((alias sell buy)))
        (func use :args () :returns :number :body (let (buy (fn (:number x) x)) (buy 42)))
        (bind result (use)) (exports result)`;
      await Deno.writeTextFile(new URL("shadow.js", sub), compile(shadow, options));
      assertEquals((await import(new URL("shadow.js", sub).href)).result, 42);
    }
    for (const name of ["func", "body", "args", "ready-value"]) {
      const options = fixture(helper.replace(":T value", `:T ${name}`).replace("Issued value", `Issued ${name}`));
      const sub = new URL("name-" + name + "/", directory);
      await Deno.mkdir(sub, { recursive: true });
      for (const [i, file] of ["receipt.js", "helper.js", "shop.js"].entries()) {
        await Deno.writeTextFile(new URL(file, sub), options.modules.products[i].javascript);
      }
      const direct = await import(new URL("helper.js", sub).href);
      const forwarded = await import(new URL("shop.js", sub).href);
      assertEquals(direct.issue(true, "paid").value, "paid");
      assertEquals(direct.issue(false, 42).tag, "Pending");
      if (direct.issue !== forwarded.sell) throw new Error("forwarded callable identity changed");
    }
  } finally {
    await Deno.remove(path, { recursive: true });
  }
});
