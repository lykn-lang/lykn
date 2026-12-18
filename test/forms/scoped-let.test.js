import { assertEquals, assertThrows, assertStringIncludes } from "jsr:@std/assert";
import { read } from "lang/reader.js";
import { compile } from "lang/compiler.js";
import { expand } from "lang/expander.js";
import { lykn } from "../../packages/lang/mod.js";
import { compileLykn as browserCompileLykn } from "../../packages/browser/compiler.js";

function compileSource(source) {
  return compile(expand(read(source)));
}

Deno.test("scoped let values and explicit kernel declarations retain their roles", () => {
  const rawTail = "(func raw-tail :args () :returns :number :body (kernel:let value 3))";
  const rawStatement = "(func raw-statement :args () :returns :number :body (kernel:let value 3) 4)";
  const scopedTail = "(func scoped-tail :args () :returns :number :body (let (value 3) (+ value 1)))";
  for (const compiler of [lykn, browserCompileLykn]) {
    assertThrows(() => compiler(rawTail), Error, "statement-only form");
    assertEquals(compiler(rawStatement).includes("let value = 3"), true);
    assertEquals(compiler(scopedTail).includes("value + 1"), true);
  }
});

async function execute(source) {
  const directory = await Deno.makeTempDir({ prefix: "lykn-scoped-let-" });
  try {
    const path = `${directory}/main.mjs`;
    await Deno.writeTextFile(path, `${compileSource(source)}\n`);
    const result = await new Deno.Command(Deno.execPath(), {
      args: ["run", "--no-config", "--no-prompt", "--no-npm", "--cached-only", path],
      cwd: directory,
      stdout: "piped",
      stderr: "piped",
    }).output();
    assertEquals(result.code, 0, new TextDecoder().decode(result.stderr));
    assertEquals(new TextDecoder().decode(result.stderr), "");
    return new TextDecoder().decode(result.stdout);
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

Deno.test("surface let stages shadowing initializers and preserves outer values", async () => {
  assertEquals(
    await execute(`
      (bind x 41)
      (console:log (let (x (+ x 1) y (* x 2)) (+ x y)) x)
    `),
    "126 41\n",
  );
});

Deno.test("surface let accepts a macro-produced form", async () => {
  assertEquals(
    await execute(`
      (macro local-answer (value) \`(let (answer ,value) answer))
      (console:log (local-answer 42))
    `),
    "42\n",
  );
});

Deno.test("surface let preserves await in an async completion position", async () => {
  assertEquals(
    await execute(`
      (async
        (func report :args ()
          :body
          (console:log
            (let (first (await (Promise:resolve 41)))
              (+ first 1)))))
      (await (report))
    `),
    "42\n",
  );
});

Deno.test("surface let avoids source collisions with staged names", async () => {
  assertEquals(
    await execute(`
      (bind let-init__gensym0 99)
      (console:log (let (answer 41) (+ answer 1)) let-init__gensym0)
    `),
    "42 99\n",
  );
});

Deno.test("surface let accepts array and object as binding names", async () => {
  assertEquals(
    await execute(`
      (console:log
        (let (array (fn (:number value) (+ value 40))) (array 2))
        (let (object (fn (:number value) (+ value 50))) (object 2)))
    `),
    "42 52\n",
  );
});

Deno.test("empty surface let still scopes its body in statement and value positions", async () => {
  assertEquals(
    await execute(`
      (let () (bind own-value 42) (console:log own-value))
      (console:log (js:typeof own-value))
      (console:log (let () (+ 21 21)))
    `),
    "42\nundefined\n42\n",
  );
});

Deno.test("surface let expands macros in destructuring default expressions", async () => {
  assertEquals(
    await execute(`
      (macro default-probe () \`40)
      (console:log (let ((array (default x (default-probe))) #a()) x))
    `),
    "40\n",
  );
});

Deno.test("surface let keeps generated bind operations when bind is shadowed", async () => {
  assertEquals(
    await execute(`
      (console:log
        (let (bind (fn (:number value) (+ value 1)))
          (bind 41)))
    `),
    "42\n",
  );
});

Deno.test("surface let evaluates each initializer and destructuring default once", async () => {
  assertEquals(
    await execute(`
      (console:log
        (let (:number scale
                  (do (console:log "initializer-ran") 1)
              (object amount
                (default fallback
                        (do (console:log "default-ran") 3)))
                (obj :amount 4)
              (array _ (rest tail)) #a(0 2 5)
              )
          (+ scale amount fallback tail:length))
        )
    `),
    "initializer-ran\ndefault-ran\n10\n",
  );
});

Deno.test("surface let validates shape, duplicate and reserved targets", () => {
  assertThrows(() => compileSource("(let (x 1 dangling) x)"), Error,
    "incomplete name/value pair");
  assertThrows(() => compileSource("(let (:number x 1 :string y) x)"), Error,
    "requires (:type name value)");
  assertThrows(
    () => compileSource('(console:log (let (:number n "wrong") n))'),
    Error,
    "type annotation is :number but initializer is a string literal",
  );
  assertThrows(() => compileSource("(let (x 1 x 2) x)"), Error,
    "declares 'x' more than once");
  assertThrows(() => compileSource("(let (do 1) do)"), Error,
    "JavaScript reserved word");
  assertStringIncludes(compileSource("(let (bind (fn (:number x) x)) (bind 3))"), "bind(3)");
});

Deno.test("surface and kernel let keep distinct meanings", () => {
  assertStringIncludes(compileSource("(let () 42)"), "42;");
  assertStringIncludes(compileSource("(kernel:let count 1)"), "let count = 1;");
});

Deno.test("raw kernel role transport preserves object property keys", () => {
  const forms = expand(read('(const item (object (let 42))) (console:log (get item "let"))'),
    { strict: false, kernelDialect: true });
  assertStringIncludes(compile(forms), 'let: 42');
  const quoted = expand(read("(quote (let name value))"),
    { strict: false, kernelDialect: true });
  assertEquals(JSON.stringify(quoted).includes("kernel:let"), false);
  assertStringIncludes(JSON.stringify(quoted), '"let"');
});
