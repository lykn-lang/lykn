import { assertEquals, assertThrows } from "jsr:@std/assert";
import { lykn, read, expandExpr, compile } from "lang/mod.js";
import { expand as browserExpand } from "lang/expander-browser.js";
import { compileLykn } from "browser/compiler.js";
import { resetMacros } from "lang/expander.js";

const rejected = [
  ["(class C () (async (constructor () (await 41))))", "synchronous"],
  ["(class C () (async (get value () (return (await 41)))))", "synchronous"],
  ["(class C () (async (set value (x) (await x))))", "synchronous"],
  ["(func f :args () :body (await 1))", "synchronous"],
  ["(bind f (fn () (await 1)))", "synchronous"],
  ["(bind f (lambda () (await 1)))", "synchronous"],
  ["(setTimeout (fn () (await 1)) 0)", "synchronous"],
  ["(async (func outer :args () :body (func inner :args () :body (await 1)) (inner)))", "synchronous"],
  ["(macro wait-value () `(await (Promise:resolve 41))) (func f :args () :body (wait-value))", "synchronous"],
  ["(genfunc f :args () :yields :number :body (yield (await 1)))", "synchronous"],
  ["(func f :args () :body (for-await-of item #a(1 2) (console:log item)))", "for-await-of"],
  ["(kernel:function f () (return (await 1)))", "synchronous"],
  ["(func f :args () :body (kernel:await 1))", "synchronous"],
  ["(func f :args ((default :any x (await 1))) :body x)", "formal"],
  ["(async (func f :args ((default :any x (await 1))) :body x))", "formal"],
  ["(class C () (method () (await 1)))", "synchronous"],
  ["(class C () (field value (await 1)))", "field"],
  ["(class C () (static (field value (await 1))))", "field"],
  ["(class C () (constructor () (await 1)))", "synchronous"],
  ["(class C () (get value () (await 1)))", "synchronous"],
  ["(class C () (set value (x) (await 1)))", "synchronous"],
  ["(func f :args () :pre (await 1) :body 1)", "synchronous"],
  ["(func f :args () :post (await 1) :body 1)", "synchronous"],
];

Deno.test("public await authority rejects executable suspension in restricted regions", () => {
  const routes = [lykn, compileLykn, (s) => compile(browserExpand(read(s))),
    (s) => lykn(s, { strict: false })];
  for (const route of routes) for (const [source, reason] of rejected) {
    resetMacros();
    assertThrows(() => route(source), Error, reason, source);
  }
  resetMacros();
});

Deno.test("fragment authority and raw writer remain distinct", () => {
  assertThrows(() => expandExpr(read("(fn () (await 1))")[0]), Error, "synchronous");
  assertEquals(typeof compile(read("(function f () (return (await 1)))")), "string");
  assertEquals(typeof lykn("(func f :args () :body '(await 1))"), "string");
  assertThrows(() => lykn("(func default :args () :body (await 1))"), Error, "reserved");
});

async function runGenerated(generated) {
  const dir = await Deno.makeTempDir();
  try {
    const path = `${dir}/output.mjs`;
    await Deno.writeTextFile(path, generated);
    const result = await new Deno.Command(Deno.execPath(), {
      args: ["run", "--no-config", "--no-prompt", "--no-npm", "--cached-only", path],
      stdout: "piped", stderr: "piped",
    }).output();
    const decoder = new TextDecoder();
    assertEquals(result.code, 0, decoder.decode(result.stderr));
    return decoder.decode(result.stdout).trimEnd();
  } finally {
    await Deno.remove(dir, { recursive: true });
  }
}

Deno.test("public await authority executes admitted controls", async () => {
  const cases = [
    ["(class C () (async (method () (return (await 41))))) (bind c (new C)) (console:log (await (c:method)))", "41"],
    ["(class C () (constructor () (assign this:run (async (fn () (await 41)))))) (bind c (new C)) (console:log (await (c:run)))", "41"],
    ["(class C () (get run () (return (async (fn () (await 41)))))) (bind c (new C)) (bind run c:run) (console:log (await (run)))", "41"],
    ["(class C () (set run (x) (assign this:value (async (fn () (await x)))))) (bind c (new C)) (set! c:run 41) (bind run c:value) (console:log (await (run)))", "41"],
    ["(console:log (await (Promise:resolve 41)))", "41"],
    ["(async (func f :args () :body (await 41))) (console:log (await (f)))", "41"],
    ["(bind f (async (lambda () (await 41)))) (console:log (await (f)))", "41"],
    ["(func outer :args () :body (async (fn () (await 41)))) (bind f (outer)) (console:log (await (f)))", "41"],
    ["(async (genfunc f :args () :yields :number :body (bind value (await 41)) (yield value))) (kernel:for-await-of x (f) (console:log x))", "41"],
    ["(func f :args () :body (object (await 5))) (console:log (JSON:stringify (f)))", '{"await":5}'],
    ["(func f :args () :pre true (await 1) :body 41) (console:log (f))", "41"],
    ["(bind async (fn (:number x) (+ x 1))) (console:log (async 5))", "6"],
    ["(async (func f :args ((default :function x (async (=> () (await 41))))) :body (await (x)))) (console:log (await (f)))", "41"],
    ["(async (func f :args () :body (let (a (await 40) b (+ a 1)) (try b (finally (console:log \"done\")))))) (console:log (await (f)))", "done\n41"],
    ["(class C () (async (method () (return (await 41))))) (bind c (new C)) (console:log (await (c:method)))", "41"],
    ["(console:log (let (async (kernel:=> (x) \"answer\") (object (alias (computed (async 5)) answer)) (object (answer 41))) answer))", "41"],
    ["(macro suspend (v) `(await ,v)) (console:log (await (suspend (Promise:resolve 41))))", "41"],
  ];
  for (const route of [lykn, compileLykn, (s) => compile(browserExpand(read(s))),
    (s) => lykn(s, { strict: false })]) {
    for (const [source, expected] of cases) {
      resetMacros();
      assertEquals(await runGenerated(route(source)), expected, source);
    }
  }
  resetMacros();
});

Deno.test("imported await macros retain their owning module and call-site authority", async () => {
  const { expand, resetModuleCache } = await import("lang/expander.js");
  const filePath = decodeURIComponent(new URL("../../crates/lykn-cli/tests/fixtures/await-authority/probe.lykn", import.meta.url).pathname);
  const prefix = '(import-macros "./one.lykn" ((alias suspend wait))) (import-macros "./two.lykn" ((alias suspend plus))) ';
  resetMacros();
  resetModuleCache();
  try {
    assertThrows(() => compile(expand(read(prefix + "(fn () (wait 41))"), { filePath })), Error, "synchronous");
    resetMacros();
    const generated = compile(expand(read(prefix + "(console:log (await (wait (plus 40))))"), { filePath }));
    assertEquals(await runGenerated(generated), "41");
  } finally {
    resetMacros();
    resetModuleCache();
  }
});

Deno.test("computed binding expressions retain their source execution regions", async () => {
  const names = ["computed-formal", "bind-computed-sync", "const-computed-sync",
    "method-computed-formal", "loop-computed-key", "macro-computed-formal"];
  for (const name of names) {
    const source = await Deno.readTextFile(new URL(`../fixtures/await-computed-key/${name}.lykn`, import.meta.url));
    for (const route of [lykn, compileLykn, (s) => compile(browserExpand(read(s))),
      (s) => lykn(s, { strict: false })]) {
      resetMacros();
      assertThrows(() => route(source), Error, "await is not allowed", name);
    }
  }
  resetMacros();
});

Deno.test("frozen public source discriminators retain their intended policy", async () => {
  const load = (name) => Deno.readTextFile(new URL(`../../crates/lykn-cli/tests/fixtures/await-authority/${name}.lykn`, import.meta.url));
  const routes = [lykn, compileLykn, (s) => compile(browserExpand(read(s))),
    (s) => lykn(s, { strict: false })];
  for (const name of ["async-wrapper-descendant", "computed-key", "macro-computed-key", "fragment-sync"]) {
    const source = await load(name);
    for (const route of routes) {
      resetMacros();
      assertThrows(() => route(source), Error, "await is not allowed", name);
    }
  }
  for (const name of ["fragment-sync", "fragment-async", "fragment-module"]) {
    const source = await load(name);
    resetMacros();
    if (name === "fragment-sync") assertThrows(() => expandExpr(read(source)[0]), Error, "synchronous");
    else assertEquals(typeof compile([expandExpr(read(source)[0])]), "string");
  }
  const lax = await load("lax-sync");
  assertThrows(() => lykn(lax, { strict: false }), Error, "synchronous");
  const raw = await load("kernel-raw");
  assertEquals(typeof compile(read(raw)), "string");
  assertThrows(() => lykn(raw), Error, "kernel-only");
  assertThrows(() => lykn(raw, { strict: false }), Error, "synchronous");
  resetMacros();
});
