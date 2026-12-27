import { assertEquals, assertThrows } from "jsr:@std/assert";
import {
  compileExpr,
  expandExpr,
  lykn,
  read,
} from "../../packages/lang/mod.js";
import { compileLykn as browserCompileLykn } from "../../packages/browser/compiler.js";

const MESSAGE = ":void is only supported in :returns";

function assertVoidRejected(compileSource, source) {
  const error = assertThrows(() => compileSource(source), Error);
  assertEquals(error.message, MESSAGE);
}

Deno.test("value-position :void annotations fail on public whole, fragment, and browser routes", () => {
  const source =
    '(bind foreign (obj :tag "foreign")) (bind :void value foreign)';
  assertVoidRejected(lykn, source);
  assertVoidRejected(browserCompileLykn, source);

  const form = read("(bind :void value foreign)")[0];
  assertThrows(() => compileExpr(expandExpr(form)), Error, MESSAGE);
});

Deno.test("public value annotation roles reject :void after their shapes parse", () => {
  const invalid = [
    "(bind :void value foreign)",
    "(bind first 1 :void second foreign)",
    "(func outer :args () :body (bind :void value foreign))",
    "(func outer :args () :body (let (:void value foreign) value))",
    "(type Result :constructors ((Some :void value) None))",
    "(func takes :args (:void value) :body value)",
    "(genfunc values :args () :yields :void :body (yield 1))",
    "(genfn () :yields :void (yield 1))",
    "(func takes-array :args ((array :void value)) :body value)",
    "(func nested :args ((object (alias :void inner (object :number value)))) :body value)",
    "(func nested-array :args ((array (object (alias :void inner (object :number value))))) :body value)",
    "(macro typed-sink (annotation) `(fn (,annotation value) value)) (bind sink (typed-sink :void))",
    "(func quote :args (:any value) :body value) (func inspect :args () :body (quote (fn (:void value) value)))",
  ];
  for (const source of invalid) {
    assertVoidRejected(lykn, source);
    assertVoidRejected(browserCompileLykn, source);
  }
});

Deno.test("public return void, :Void types, kernel void, properties, and ignored macro syntax remain valid", () => {
  const source = [
    "(type Void :constructors ((VoidValue :number value) Empty))",
    "(func accepts :args (:Void value) :body value)",
    "(func completes :args () :returns :void :body (return 42))",
    "(bind ignored (void 0))",
    "(bind property-data (obj :void 7))",
    "(macro ignored-void () `(fn (:void value) value))",
  ].join("\n");
  assertEquals(typeof lykn(source), "string");
  assertEquals(typeof browserCompileLykn(source), "string");
});

Deno.test("a shadowed bind call is not treated as a value declaration", () => {
  const source = `
    (func bind :args () :body 7)
    (bind result (bind :void value))
  `;
  assertEquals(typeof lykn(source), "string");
  assertEquals(typeof browserCompileLykn(source), "string");
});
