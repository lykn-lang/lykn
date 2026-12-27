import { assertEquals, assertThrows } from "jsr:@std/assert";
import { read, isSyntaxList } from "../../packages/lang/reader.js";
import { lykn } from "../../packages/lang/mod.js";
import { compileLykn } from "../../packages/browser/compiler.js";
import { buildModules } from "../../packages/browser/modules.js";
import { compile as compileModules } from "../../packages/lang/modules.js";
import { createProducerCompiler } from "../../packages/lang/producer-build.js";
import { formatSExpr, resetMacros } from "../../packages/lang/expander.js";

Deno.test("reader origin belongs to each container and survives source printing", () => {
  for (const [source, origin] of [
    ["#a()", "array"], ["#o()", "object"], ["'Ready", "quote"],
    ["`Ready", "quasiquote"], [",Ready", "unquote"], [",@Ready", "unquote-splicing"],
  ]) {
    const [node] = read(source);
    assertEquals(node.origin, origin);
    assertEquals(isSyntaxList(node), false);
    assertEquals(formatSExpr(node), source);
    assertEquals(isSyntaxList({ type: "list", values: node.values }), true);
    assertEquals(node.values[0].origin, undefined);
  }
  assertEquals(isSyntaxList(read("(array Ready)")[0]), true);
  assertEquals(isSyntaxList(read("(quote Ready)")[0]), true);
  assertThrows(() => read("#a #o()"), Error, "followed by");
  assertEquals(formatSExpr(read("#a(#o())")[0]), "#a(#o())");
});

Deno.test("structural groups reject reader containers and accept ordinary lists", () => {
  const negatives = [
    ["(type #a(T) :constructors ((Box :T value)))", "syntax list"],
    ["(type Signal :constructors #a(Ready))", "syntax list"],
    ["(type Signal :constructors 'Ready)", "syntax list"],
    ["(type Signal :constructors (#o(Ready)))", "syntax list"],
    ["(cond #a(42) (:else 0))", "syntax list"],
    ["(match 1 #o(42))", "syntax list"],
    ["(let #a(42) array)", "binding list"],
    ["(fn #a() 42)", "parameter"],
    ["(genfn #o() :yields :number 42)", "parameter"],
    ["(func f :args #a() :body 42)", "syntax list"],
    ["(kernel:function f #a() (return 42))", "params must be a list"],
    ["(class Sample () #a(() (return 42)))", "syntax list"],
    ["(class Sample () (method #a() (return 42)))", "syntax list"],
    ["(class Sample #a() (method () (return 42)))", "syntax list"],
    ["(bind item #o(#a(42)))", "syntax list"],
    ["(export (func bad :args () :body (cond #a(42) (:else 0))))", "syntax list"],
    ["(macro f #a() `42) (f)", "syntax list"],
  ];
  for (const compile of [lykn, compileLykn]) {
    for (const [source, diagnostic] of negatives) {
      resetMacros();
      assertThrows(() => compile(source), Error, diagnostic);
    }
    resetMacros();
    const output = compile(`
      (type Signal :constructors (array Ready))
      (bind conditional (cond (array 42) (:else 0)))
      (bind grouped (let (array 42) array))
      (bind matched (match 1 (object 42)))
      (bind first 1)
      (bind second 2)
    `);
    assertEquals(new Function(output + "\nreturn [conditional, grouped, matched, first, second];")(), [42, 42, 42, 1, 2]);
    const data = compile("(bind data #o((array #a(1 2))))");
    assertEquals(new Function(data + "\nreturn data;")(), { array: [1, 2] });
  }
  resetMacros();
});

Deno.test("macro identity and templates retain origin while fresh lists do not", () => {
  for (const compile of [lykn, compileLykn]) {
    for (const source of [
      "(macro identity (x) x) (type Signal :constructors (identity #a(Ready)))",
      "(macro identity (x) `(type Signal :constructors ,x)) (identity #o(Ready))",
      "(macro generated () `(type Signal :constructors #a(Ready))) (generated)",
    ]) {
      resetMacros();
      try {
        assertThrows(() => compile(source), Error, "syntax list");
      } catch (error) {
        throw new Error(source, { cause: error });
      }
    }
    resetMacros();
    const output = compile(`
      (macro fresh (x) \`(type Signal :constructors (,@x)))
      (fresh #a(Ready))
      (bind value (match Signal:array (Signal:array 42) (Signal:Ready 0)))
    `);
    assertEquals(new Function(output + "\nreturn value;")(), 42);
    resetMacros();
    const reused = compile(`
      (macro fresh-head (x) \`(type Signal :constructors (,($first x) Ready)))
      (fresh-head #a())
      (bind value (match Signal:array (Signal:array 42) (Signal:Ready 0)))
    `);
    assertEquals(new Function(reused + "\nreturn value;")(), 42);
  }
  resetMacros();
});

Deno.test("module builds reject reader constructor groups", () => {
  const unit = (source) => ({ moduleId: "example", source, imports: [],
    options: { moduleId: "example", profile: "lykn.adt.v2", owner: "Signal" } });
  assertThrows(() => buildModules({ currentModuleId: "example",
    units: [unit("(type Signal :constructors #a(Ready)) (exports (type Signal))")] }),
    Error, "syntax list");
  const products = buildModules({ currentModuleId: "example",
    units: [unit("(type Signal :constructors (array Ready)) (exports (type Signal))")] });
  assertEquals(typeof products, "object");
});

Deno.test("named import groups retain reader intent through source expansion", () => {
  const literals = ["#a(Name)", "#o(Name)", "'Name", "`Name", ",Name", ",@Name", "#a()", "#o()"];
  for (const compile of [lykn, compileLykn]) {
    for (const literal of literals) {
      for (const source of [
        `(import "./missing.js" ${literal})`,
        `(import "./missing.js" Default ${literal})`,
        `(import "./missing.js" (${literal}))`,
      ]) {
        resetMacros();
        assertThrows(() => compile(source), Error, "syntax list");
      }
    }
    resetMacros();
    assertThrows(() => compile('(macro identity (x) x) (identity (import "./missing.js" #a(Name)))'),
      Error, "syntax list");
    for (const source of [
      '(import "./missing.js")',
      '(import "./missing.js" Default)',
      '(import "./missing.js" (array object Name (alias Other Local)))',
      '(import "./missing.js" Default (array object Name))',
      '(macro fresh (path x) `(import ,path (,@x))) (fresh "./missing.js" #a(Name))',
      '(macro fresh (path x) `(import ,path (,($first x) Name))) (fresh "./missing.js" #a())',
      '(macro discard (data) `42) (discard \'(import "./missing.js" #a(Name)))',
      '(dynamic-import (get paths #a(0)))',
      '(bind data #o(((computed key) #a(1 2))))',
    ]) {
      resetMacros();
      try { compile(source); } catch (error) { throw new Error(source, { cause: error }); }
    }
  }
  resetMacros();
});

Deno.test("source-backed module decoders reject reader import groups before resolving names", () => {
  const leaf = "(type (Receipt T) :constructors ((Issued :T value) Pending)) (exports (type Receipt))";
  const edge = (specifier, targetModuleId) => ({ specifier, targetModuleId });
  const unit = (moduleId, source, imports, options = {}) => ({
    moduleId, source, imports, options: { moduleId, ...options },
  });
  const units = [
    unit("leaf", leaf, [], { profile: "lykn.adt.v2", owner: "Receipt" }),
    unit("barrel", '(import "./leaf.js" ((alias Receipt array) (alias Receipt object) (alias Receipt Choice))) (exports array object Choice)',
      [edge("./leaf.js", "leaf")]),
  ];
  const products = buildModules({ currentModuleId: "barrel", units });
  const options = { moduleId: "consumer", modules: { units, products,
    imports: [edge("./barrel.js", "barrel")] } };
  const issuer = createProducerCompiler();
  for (const literal of ["#a(Choice)", "#o(Choice)", "'Choice", "`Choice", ",Choice", ",@Choice"]) {
    assertThrows(() => compileModules(`(import "./barrel.js" ${literal})`, options), Error, "syntax list");
    const invalid = unit("consumer", `(import "./barrel.js" ${literal}) (exports Choice)`,
      [edge("./barrel.js", "barrel")]);
    assertThrows(() => buildModules({ currentModuleId: "consumer", units: [...units, invalid] }), Error, "syntax list");
    assertThrows(() => issuer.buildClosure({ currentModuleId: "consumer", units: [...units, invalid] }), Error, "syntax list");
  }
  compileModules('(import "./barrel.js" (array object Choice))', options);
  buildModules({ currentModuleId: "consumer", units: [...units,
    unit("consumer", '(import "./barrel.js" (array object Choice)) (exports Choice)', [edge("./barrel.js", "barrel")])] });
});
