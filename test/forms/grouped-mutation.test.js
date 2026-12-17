import { assertEquals, assertRejects, assertStringIncludes } from "jsr:@std/assert";
import { read } from "../../packages/lang/reader.js";
import { expand } from "../../packages/lang/expander.js";
import { compile } from "../../packages/lang/compiler.js";
import { compileLykn } from "../../packages/browser/compiler.js";

async function run(source) {
  const output = compile(expand(read(source)));
  return await import(`data:text/javascript;base64,${btoa(output)}`);
}

Deno.test("grouped set preserves source order and repeated targets", async () => {
  const { result } = await run(`
    (exports result)
    (bind box (obj :x 0 :y 0))
    (bind trace (cell #a()))
    (multi-set! ((box:x (do (swap! trace (fn (:array xs) (conj xs 1))) 2))
                 (box:x (do (swap! trace (fn (:array xs) (conj xs 2))) (+ box:x 3)))
                 (box:y box:x)))
    (bind result #a(box:x box:y (express trace)))`);
  assertEquals(result, [5, 5, [1, 2]]);
});

Deno.test("grouped swap preserves extra arguments and sequential writes", async () => {
  const { result } = await run(`
    (exports result)
    (bind c (cell 1))
    (multi-swap! ((c (fn (:number n :number by) (+ n by)) 2)
                  (c (fn (:number n :number by) (* n by)) 3)))
    (bind result (express c))`);
  assertEquals(result, 9);
});

Deno.test("throw preserves earlier writes and skips later grouped operands", async () => {
  const { result } = await run(`
    (exports result)
    (bind box (obj :first 0 :second 0 :third 0))
    (bind reached (cell false))
    (func fail :args () :body (throw (new Error "stop")))
    (try
      (multi-set! ((box:first 1)
                   (box:second (fail))
                   (box:third (reset! reached true))))
      (catch error null))
    (bind result #a(box:first box:second box:third (express reached)))`);
  assertEquals(result, [1, 0, 0, false]);
});

Deno.test("grouped async operands use callable async context", async () => {
  const { result } = await run(`
    (exports result)
    (bind box (obj :value 0))
    (async (func update :args () :body (multi-set! ((box:value (await (Promise:resolve 8)))))))
    (await (update))
    (bind result box:value)`);
  assertEquals(result, 8);
});

Deno.test("checked function prefixes accept grouped statements", async () => {
  const { result } = await run(`
    (exports result)
    (bind box (obj :x 0))
    (func build :args () :returns :array :body
      (multi-set! ((box:x 4)))
      #a(box:x "ready"))
    (bind result (build))`);
  assertEquals(result, [4, "ready"]);
});

Deno.test("checked loop bodies accept grouped statements", async () => {
  const { result } = await run(`
    (exports result)
    (bind box (obj :x 0))
    (func build :args () :returns :array :body
      (bind index (cell 0))
      (while (< (express index) 1)
        (multi-set! ((box:x (+ box:x 1))))
        (swap! index (fn (:number n) (+ n 1))))
      #a(box:x))
    (bind result (build))`);
  assertEquals(result, [1]);
});

Deno.test("grouped mutation rejects malformed clauses", async () => {
  await assertRejects(() => Promise.resolve().then(() => expand(read("(multi-set! ((x 1)))"))), Error, "property path");
  await assertRejects(() => Promise.resolve().then(() => expand(read("(multi-swap! ((c)))"))), Error, "at least 2");
  await assertRejects(() => Promise.resolve().then(() => expand(read("(multi-swap! (((get-cell) update)))"))), Error, "first argument must be a symbol");
});

Deno.test("grouped statement cannot be consumed and sole callback body yields undefined", async () => {
  await assertRejects(
    () => Promise.resolve().then(() => compileLykn("(bind value (multi-set! ((box:x 1))))")),
    Error,
    "statement form",
  );
  const { result, callback } = await run(`
    (exports result callback)
    (bind box (obj :x 0))
    (bind callback (fn () (multi-set! ((box:x 4)))))
    (bind result (callback))`);
  assertEquals(result, undefined);
  assertEquals(callback(), undefined);
});

Deno.test("grouped mutation emits ordered statement operations", () => {
  const output = compile(expand(read("(multi-set! ((box:x 1) (box:y 2)))")));
  assertStringIncludes(output, "box.x = 1;");
  assertStringIncludes(output, "box.y = 2;");
});

Deno.test("new grouped names follow lexical shadowing", async () => {
  const { result } = await run(`
    (exports result)
    (bind multi-set! (fn (:number value) (+ value 1)))
    (bind result (multi-set! 4))`);
  assertEquals(result, 5);
});

Deno.test("browser compiler accepts grouped statements and rejects value positions", async () => {
  const js = compileLykn(`(bind box (obj :x 0)) (multi-set! ((box:x 2)))`);
  assertStringIncludes(js, "box.x = 2;");
  await assertRejects(
    () => Promise.resolve().then(() => compileLykn("(bind value (multi-set! ((box:x 2))))")),
    Error,
    "statement form",
  );
  await assertRejects(
    () => Promise.resolve().then(() => compileLykn("(func f :args () :body (return (multi-set! ((box:x 2)))))")),
    Error,
    "statement form",
  );
  await assertRejects(
    () => Promise.resolve().then(() => compileLykn("(func f :args () :returns :number :body (bind value (multi-set! ((box:x 2)))) 1)")),
    Error,
    "statement form",
  );
  await assertRejects(
    () => Promise.resolve().then(() => compileLykn("(func f :args () :returns :number :body (return (multi-swap! ((counter inc)))) )")),
    Error,
    "statement form",
  );
  await assertRejects(
    () => Promise.resolve().then(() => compileLykn("(func f :args () :returns :array :body (if true (multi-set! ((box:x 2))) #a()))")),
    Error,
    "statement form",
  );
});
