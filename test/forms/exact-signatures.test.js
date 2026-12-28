import { assertEquals, assertMatch, assertThrows } from "jsr:@std/assert";
import { lykn } from "lang/mod.js";
import { compileLykn } from "../../packages/browser/compiler.js";
import { buildModules, compile as compileModule } from "../../packages/lang/modules.js";

for (const head of [":->", ":function"]) {
  const other = head === ":->" ? ":function" : ":->";
  const signature = `(${head} (:number) :number)`;
  const alias = `(${other} (:number) :number)`;
  Deno.test(`exact ${head} signatures retain mixed lexical evidence`, () => {
    for (const compile of [lykn, compileLykn]) {
      const source = `
        (func apply-id :args (${signature} f :number n) :returns :number :body (f n))
        (bind ${signature} inc (fn (:number n) (+ n 1)))
        (bind ${alias} again inc)
        (let (${signature} local again)
          (apply-id local 41))`;
      try {
        assertEquals((0, eval)(compile(source)), 42);
      } catch (cause) {
        throw new Error(`${compile.name} failed mixed signature source`, { cause });
      }
      assertEquals((0, eval)(compile(`(bind (${head} () :number) f (fn () 42)) (f)`)), 42);
      assertEquals((0, eval)(compile(`(bind (${head} (:number :number) :number)
        f (fn (:number a :number b) (+ a 2))) (f 40 22)`)), 42);
    }
  });
  Deno.test(`exact ${head} signatures reject unproved and malformed values`, () => {
    for (const compile of [lykn, compileLykn]) {
      for (const source of [
        `(bind ${signature} f (fn (:string s) s))`,
        `(bind ${signature} f (fn (:number n) "wrong"))`,
        `(bind ${signature} f (fn () 1))`,
        `(bind ${signature} f (fn (:number n) n)) (f "bad")`,
        `(bind :function f (fn (:number n) n)) (bind ${signature} g f)`,
        `(bind (${head} :number :number) f (fn (:number n) n))`,
        `(func bad :args ((${head} (:number)) f) :returns :number :body 1)`,
      ]) assertThrows(() => compile(source), Error);
    }
  });
  Deno.test(`exact ${head} singleton diagnostics retain owner and location`, () => {
    for (const compile of [lykn, compileLykn]) {
      const error = assertThrows(() => compile(`(type Marker :constructors ((Count :number value) Empty))
;; Marker:Empty occurs here too
(bind (${head} (:number) :Marker) make
  Marker:Empty)`));
      assertMatch(error.message, /Marker/);
      assertMatch(error.message, /function|:->/);
      assertMatch(error.message, /4:3/);
      assertEquals((0, eval)(compile(`(type Marker :constructors ((Count :number value) Empty))
        (bind (${head} (:number) :Marker) make Marker:Count)
        (bind result (make 42)) result:value`)), 42);
    }
  });
}

Deno.test("mixed exact signatures survive a source-backed package boundary", async () => {
  let previous;
  for (const head of [":->", ":function"]) {
    const other = head === ":->" ? ":function" : ":->";
    const provider = `(type (Box T) :constructors ((Boxed :T value)))
      (func (apply-id A) :args ((${head} (:A) :A) f :A n)
      :returns :A :body (f n)) (exports (type Box) apply-id)`;
    const units = [{ moduleId: "provider", source: provider, imports: [], options: { moduleId: "provider" } }];
    const products = buildModules({ currentModuleId: "provider", units });
    const metadata = products[0].typeInterfaces;
    if (previous) assertEquals(metadata, previous);
    previous = metadata;
    const options = { moduleId: "consumer", modules: { units, products,
      imports: [{ specifier: "./provider.js", targetModuleId: "provider" }] } };
    const source = `(import "./provider.js" (apply-id))
      (bind (${other} (:number) :number) identity (fn (:number n) n))
      (bind result (apply-id identity 42)) (exports result)`;
    const output = compileModule(source, options);
    assertThrows(() => compileModule(source.replace("identity 42", 'identity "bad"'), options));
    assertThrows(() => compileModule(source.replace("identity 42", "identity"), options));
    const directory = await Deno.makeTempDir();
    try {
      await Deno.writeTextFile(`${directory}/provider.js`, products[0].javascript);
      await Deno.writeTextFile(`${directory}/consumer.js`, output);
      const result = await import(`file://${directory}/consumer.js`);
      assertEquals(result.result, 42);
    } finally {
      await Deno.remove(directory, { recursive: true });
    }
  }
});
